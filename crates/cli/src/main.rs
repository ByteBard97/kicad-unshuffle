use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

use kicad_unshuffle_core::json_sort;
use kicad_unshuffle_core::sexpr;
use kicad_unshuffle_core::sort::config::SortConfig;
use kicad_unshuffle_core::sort::engine::sort_tree;

#[derive(Parser)]
#[command(
    name = "kicad-unshuffle",
    about = "Canonical ordering for KiCad files — make diffs readable and merges possible"
)]
struct Cli {
    /// KiCad files to normalize
    files: Vec<PathBuf>,

    /// Sort configuration file (TOML). Uses built-in defaults if not specified.
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Output file (only valid with a single input file). Default: in-place.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Exit with error code 1 if any file would change (for CI).
    #[arg(long)]
    check: bool,

    /// Print what would change without modifying files.
    #[arg(long)]
    dry_run: bool,

    /// Read from stdin and write to stdout.
    #[arg(long)]
    stdin: bool,

    /// File type hint when using --stdin (e.g., "pcb", "sch", "pro").
    #[arg(long, default_value = "pcb")]
    stdin_type: String,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Three-way merge of KiCad files
    Merge {
        /// Base (common ancestor) file
        base: PathBuf,
        /// Ours (current branch) file
        ours: PathBuf,
        /// Theirs (incoming branch) file
        theirs: PathBuf,
        /// Output file (default: overwrite ours)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Git merge driver (called by git via .gitattributes)
    MergeDriver {
        /// Base file (%O)
        base: PathBuf,
        /// Ours file (%A)
        ours: PathBuf,
        /// Theirs file (%B)
        theirs: PathBuf,
    },
    /// Merge KiCad files between two git branches
    RepoMerge {
        /// Path to the git repository (default: current directory)
        #[arg(long, default_value = ".")]
        repo: PathBuf,
        /// Our branch (e.g., "main")
        ours: String,
        /// Their branch (e.g., "feature-branch")
        theirs: String,
        /// Output directory for merged files (default: <repo>/merged/)
        #[arg(short, long)]
        output_dir: Option<PathBuf>,
        /// Just show what would be merged, don't write files
        #[arg(long)]
        dry_run: bool,
    },
    /// Render a schematic to SVG
    RenderSvg {
        /// Input .kicad_sch file
        input: PathBuf,
        /// Output .svg file
        #[arg(short, long)]
        output: PathBuf,
        /// Tint color: normal, red, cyan
        #[arg(long, default_value = "normal")]
        tint: String,
    },
    /// Render a red/cyan diff overlay of two schematics
    DiffSvg {
        /// Version A .kicad_sch file
        a: PathBuf,
        /// Version B .kicad_sch file
        b: PathBuf,
        /// Output .svg file
        #[arg(short, long)]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Handle subcommands first
    if let Some(command) = cli.command {
        return match command {
            Commands::Merge { base, ours, theirs, output } => {
                let (content, conflicts) = kicad_unshuffle_core::merge::driver::merge_files(&base, &ours, &theirs)?;
                let dest = output.unwrap_or(ours);
                std::fs::write(&dest, &content)?;
                if conflicts > 0 {
                    eprintln!("{} conflicts remain", conflicts);
                    std::process::exit(1);
                }
                Ok(())
            }
            Commands::MergeDriver { base, ours, theirs } => {
                let clean = kicad_unshuffle_core::merge::driver::git_merge_driver(&base, &ours, &theirs)?;
                if !clean { std::process::exit(1); }
                Ok(())
            }
            Commands::RepoMerge { repo, ours, theirs, output_dir, dry_run } => {
                repo_merge(&repo, &ours, &theirs, output_dir.as_deref(), dry_run)
            }
            Commands::RenderSvg { input, output, tint } => {
                let content = std::fs::read_to_string(&input)
                    .with_context(|| format!("reading {}", input.display()))?;
                let tint_color = match tint.as_str() {
                    "red" => kicad_unshuffle_core::render::TintColor::Red,
                    "cyan" => kicad_unshuffle_core::render::TintColor::Cyan,
                    _ => kicad_unshuffle_core::render::TintColor::Normal,
                };
                let svg = kicad_unshuffle_core::render::render_schematic_svg(&content, tint_color)?;
                std::fs::write(&output, &svg)
                    .with_context(|| format!("writing {}", output.display()))?;
                eprintln!("Rendered {} → {} ({} bytes)", input.display(), output.display(), svg.len());
                Ok(())
            }
            Commands::DiffSvg { a, b, output } => {
                let content_a = std::fs::read_to_string(&a)
                    .with_context(|| format!("reading {}", a.display()))?;
                let content_b = std::fs::read_to_string(&b)
                    .with_context(|| format!("reading {}", b.display()))?;
                let svg = kicad_unshuffle_core::render::render_diff_overlay(&content_a, &content_b)?;
                std::fs::write(&output, &svg)
                    .with_context(|| format!("writing {}", output.display()))?;
                eprintln!("Diff overlay {} vs {} → {} ({} bytes)", a.display(), b.display(), output.display(), svg.len());
                Ok(())
            }
        };
    }

    let config = match &cli.config {
        Some(path) => SortConfig::load(path)
            .with_context(|| format!("failed to load config from {}", path.display()))?,
        None => SortConfig::default_all(),
    };

    if cli.stdin {
        return process_stdin(&cli, &config);
    }

    if cli.files.is_empty() {
        bail!("no input files specified");
    }

    if cli.output.is_some() && cli.files.len() > 1 {
        bail!("--output can only be used with a single input file");
    }

    let mut any_changed = false;

    for file_path in &cli.files {
        let changed = process_file(file_path, cli.output.as_deref(), &config, cli.dry_run)
            .with_context(|| format!("failed to process {}", file_path.display()))?;
        if changed {
            any_changed = true;
            if cli.dry_run || cli.check {
                eprintln!("would change: {}", file_path.display());
            } else {
                eprintln!("normalized: {}", file_path.display());
            }
        }
    }

    if cli.check && any_changed {
        bail!("files would be changed by normalization");
    }

    Ok(())
}

fn process_file(
    input_path: &Path,
    output_path: Option<&Path>,
    config: &SortConfig,
    dry_run: bool,
) -> Result<bool> {
    let content = std::fs::read_to_string(input_path)
        .with_context(|| format!("could not read {}", input_path.display()))?;

    let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("");

    let output = match ext {
        "kicad_pro" => json_sort::sort_json_file(&content)?,
        "kicad_pcb" | "kicad_sch" | "kicad_sym" | "kicad_mod" | "kicad_dru" => {
            let mut expr = sexpr::parser::parse(&content)
                .with_context(|| format!("failed to parse {}", input_path.display()))?;
            sort_tree(&mut expr, config);
            sexpr::writer::write_to_string(&expr)
        }
        _ => bail!(
            "unsupported file type: .{ext}. Expected .kicad_pcb, .kicad_sch, .kicad_sym, .kicad_mod, .kicad_pro, or .kicad_dru"
        ),
    };

    let changed = output != content;

    if !dry_run && changed {
        let dest = output_path.unwrap_or(input_path);
        std::fs::write(dest, &output)
            .with_context(|| format!("could not write {}", dest.display()))?;
    }

    Ok(changed)
}

fn process_stdin(cli: &Cli, config: &SortConfig) -> Result<()> {
    use std::io::Read;
    let mut content = String::new();
    std::io::stdin().read_to_string(&mut content)?;

    let output = match cli.stdin_type.as_str() {
        "pro" => json_sort::sort_json_file(&content)?,
        _ => {
            let mut expr = sexpr::parser::parse(&content).context("failed to parse stdin")?;
            sort_tree(&mut expr, config);
            sexpr::writer::write_to_string(&expr)
        }
    };

    print!("{output}");
    Ok(())
}

fn repo_merge(
    repo_path: &Path,
    ours_rev: &str,
    theirs_rev: &str,
    output_dir: Option<&Path>,
    dry_run: bool,
) -> Result<()> {
    use kicad_unshuffle_core::repo::KicadRepo;
    use kicad_unshuffle_core::merge::resolver::three_way_merge;

    let repo = KicadRepo::open(repo_path)
        .with_context(|| format!("failed to open repo at {}", repo_path.display()))?;

    let (inputs, summary) = repo.prepare_merge(ours_rev, theirs_rev)
        .context("failed to prepare merge")?;

    eprintln!("Merge: {} ({}) vs {} ({})",
        summary.ours_rev, &summary.ours_oid[..8],
        summary.theirs_rev, &summary.theirs_oid[..8]);
    eprintln!("Base: {}", &summary.base_oid[..8]);
    eprintln!("KiCad files changed: {}", summary.files_changed);
    eprintln!();

    if inputs.is_empty() {
        eprintln!("No KiCad files differ between branches.");
        return Ok(());
    }

    let config = SortConfig::default_all();
    let out_dir = output_dir.unwrap_or_else(|| Path::new("merged"));
    let mut total_conflicts = 0;

    for input in &inputs {
        let base_content = input.base_content.as_deref().unwrap_or("");
        let ours_content = input.ours_content.as_deref().unwrap_or("");
        let theirs_content = input.theirs_content.as_deref().unwrap_or("");

        // Skip if any version is empty (file was added/deleted — no three-way merge needed)
        if base_content.is_empty() || ours_content.is_empty() || theirs_content.is_empty() {
            eprintln!("  {} — skipped (file added or deleted on one side)", input.path.display());
            continue;
        }

        let base = sexpr::parser::parse(base_content)
            .with_context(|| format!("failed to parse base version of {}", input.path.display()))?;
        let ours = sexpr::parser::parse(ours_content)
            .with_context(|| format!("failed to parse ours version of {}", input.path.display()))?;
        let theirs = sexpr::parser::parse(theirs_content)
            .with_context(|| format!("failed to parse theirs version of {}", input.path.display()))?;

        // Normalize before merging
        let mut base_sorted = base.clone();
        let mut ours_sorted = ours.clone();
        let mut theirs_sorted = theirs.clone();
        sort_tree(&mut base_sorted, &config);
        sort_tree(&mut ours_sorted, &config);
        sort_tree(&mut theirs_sorted, &config);

        let result = three_way_merge(&base_sorted, &ours_sorted, &theirs_sorted);
        let s = &result.stats;
        let conflicts = result.conflicts.len();
        total_conflicts += conflicts;

        eprintln!("  {} — {} unchanged, {} auto-merged, {} conflicts",
            input.path.display(), s.elements_unchanged, s.elements_auto_merged, conflicts);

        if conflicts > 0 {
            for c in &result.conflicts {
                eprintln!("    conflict: {} ({:?})", c.label, c.kind);
            }
        }

        if !dry_run {
            let mut merged = result.merged;
            sort_tree(&mut merged, &config);
            let output = sexpr::writer::write_to_string(&merged);

            let dest = out_dir.join(&input.path);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&dest, &output)
                .with_context(|| format!("failed to write {}", dest.display()))?;
            eprintln!("    → {}", dest.display());
        }
    }

    eprintln!();
    if total_conflicts > 0 {
        eprintln!("{} total conflicts across all files", total_conflicts);
        std::process::exit(1);
    } else {
        eprintln!("All files merged cleanly.");
    }

    Ok(())
}
