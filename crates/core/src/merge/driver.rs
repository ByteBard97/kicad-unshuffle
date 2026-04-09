use crate::sexpr::parser::parse;
use crate::sexpr::writer::write_to_string;
use crate::merge::resolver::three_way_merge;
use crate::sort::config::SortConfig;
use crate::sort::engine::sort_tree;
use anyhow::{Context, Result};
use std::path::Path;

pub fn merge_files(base_path: &Path, ours_path: &Path, theirs_path: &Path) -> Result<(String, usize)> {
    let base_content = std::fs::read_to_string(base_path)
        .with_context(|| format!("reading base: {}", base_path.display()))?;
    let ours_content = std::fs::read_to_string(ours_path)
        .with_context(|| format!("reading ours: {}", ours_path.display()))?;
    let theirs_content = std::fs::read_to_string(theirs_path)
        .with_context(|| format!("reading theirs: {}", theirs_path.display()))?;

    let base = parse(&base_content).context("parsing base")?;
    let ours = parse(&ours_content).context("parsing ours")?;
    let theirs = parse(&theirs_content).context("parsing theirs")?;

    let result = three_way_merge(&base, &ours, &theirs);

    let config = SortConfig::default_all();
    let mut merged = result.merged;
    sort_tree(&mut merged, &config);

    let output = write_to_string(&merged);

    let s = &result.stats;
    eprintln!("kicad-unshuffle merge: {} unchanged, {} auto-merged, {} conflicts",
        s.elements_unchanged, s.elements_auto_merged, s.conflicts);

    if !result.conflicts.is_empty() {
        eprintln!("Conflicts:");
        for c in &result.conflicts {
            eprintln!("  - {} ({}): {:?}", c.label, c.identity, c.kind);
        }
    }

    Ok((output, result.conflicts.len()))
}

pub fn git_merge_driver(base_path: &Path, ours_path: &Path, theirs_path: &Path) -> Result<bool> {
    let (output, conflict_count) = merge_files(base_path, ours_path, theirs_path)?;
    std::fs::write(ours_path, &output)
        .with_context(|| format!("writing merged result to {}", ours_path.display()))?;
    Ok(conflict_count == 0)
}
