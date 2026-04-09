use std::path::{Path, PathBuf};
use crate::merge_state::{MergeSessionState, MergeSession, MergeSummary};
use kicad_unshuffle_core::repo::KicadRepo;
use serde::Serialize;
use tauri::State;

#[tauri::command]
pub async fn read_kicad_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {}: {}", path, e))
}

#[tauri::command]
pub async fn get_file_type(path: String) -> Result<String, String> {
    let ext = PathBuf::from(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_string();
    match ext.as_str() {
        "kicad_pcb" => Ok("board".to_string()),
        "kicad_sch" => Ok("schematic".to_string()),
        _ => Ok("unknown".to_string()),
    }
}

#[tauri::command]
pub async fn start_merge(
    state: State<'_, MergeSessionState>,
    base_path: String,
    ours_path: String,
    theirs_path: String,
) -> Result<MergeSummary, String> {
    let session = MergeSession::new(&base_path, &ours_path, &theirs_path)?;
    let summary = session.summary();
    *state.lock().unwrap() = Some(session);
    Ok(summary)
}

#[tauri::command]
pub async fn resolve_conflict(
    state: State<'_, MergeSessionState>,
    index: usize,
    resolution: String,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    let session = guard.as_mut().ok_or("No active merge session")?;
    if index >= session.resolutions.len() {
        return Err(format!("Invalid conflict index: {}", index));
    }
    session.resolutions[index] = Some(resolution);
    Ok(())
}

#[tauri::command]
pub async fn save_merge(
    state: State<'_, MergeSessionState>,
    output_path: String,
) -> Result<String, String> {
    let guard = state.lock().unwrap();
    let session = guard.as_ref().ok_or("No active merge session")?;
    session.save_merged(&output_path)
}

#[tauri::command]
pub async fn get_merge_summary(
    state: State<'_, MergeSessionState>,
) -> Result<MergeSummary, String> {
    let guard = state.lock().unwrap();
    let session = guard.as_ref().ok_or("No active merge session")?;
    Ok(session.summary())
}

// --- Repo-aware commands ---

#[derive(Debug, Clone, Serialize)]
pub struct RepoInfo {
    pub path: String,
    pub branches: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoFileInfo {
    pub path: String,
    pub change_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoPrepResult {
    pub base_oid: String,
    pub ours_rev: String,
    pub theirs_rev: String,
    pub files: Vec<RepoFileInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommitInfoJson {
    pub oid: String,
    pub short_oid: String,
    pub message: String,
    pub author: String,
    pub time: i64,
}

#[tauri::command]
pub async fn open_repo(repo_path: String) -> Result<RepoInfo, String> {
    let repo = KicadRepo::open(Path::new(&repo_path)).map_err(|e| e.to_string())?;
    let branches = repo.branches().map_err(|e| e.to_string())?;
    Ok(RepoInfo {
        path: repo_path,
        branches,
    })
}

#[tauri::command]
pub async fn list_commits(
    repo_path: String,
    branch: String,
    max_count: Option<usize>,
) -> Result<Vec<CommitInfoJson>, String> {
    let repo = KicadRepo::open(Path::new(&repo_path)).map_err(|e| e.to_string())?;
    let commits = repo.list_commits(&branch, max_count.unwrap_or(50)).map_err(|e| e.to_string())?;
    Ok(commits.iter().map(|c| CommitInfoJson {
        oid: c.oid.clone(),
        short_oid: c.short_oid.clone(),
        message: c.message.clone(),
        author: c.author.clone(),
        time: c.time,
    }).collect())
}

#[tauri::command]
pub async fn commit_files(
    repo_path: String,
    rev: String,
) -> Result<Vec<RepoFileInfo>, String> {
    let repo = KicadRepo::open(Path::new(&repo_path)).map_err(|e| e.to_string())?;
    let files = repo.commit_files(&rev).map_err(|e| e.to_string())?;
    Ok(files.iter().map(|f| RepoFileInfo {
        path: f.path.display().to_string(),
        change_type: format!("{:?}", f.change_type).to_lowercase(),
    }).collect())
}

#[tauri::command]
pub async fn list_changed_files(
    repo_path: String,
    ours: String,
    theirs: String,
) -> Result<RepoPrepResult, String> {
    let repo = KicadRepo::open(Path::new(&repo_path)).map_err(|e| e.to_string())?;
    let (inputs, summary) = repo.prepare_merge(&ours, &theirs).map_err(|e| e.to_string())?;

    let files: Vec<RepoFileInfo> = inputs.iter().map(|i| {
        let change_type = if i.base_content.is_none() {
            "added"
        } else if i.ours_content.is_none() || i.theirs_content.is_none() {
            "deleted"
        } else {
            "modified"
        };
        RepoFileInfo {
            path: i.path.display().to_string(),
            change_type: change_type.to_string(),
        }
    }).collect();

    Ok(RepoPrepResult {
        base_oid: summary.base_oid[..8].to_string(),
        ours_rev: summary.ours_rev,
        theirs_rev: summary.theirs_rev,
        files,
    })
}

#[tauri::command]
pub async fn start_repo_merge(
    state: State<'_, MergeSessionState>,
    repo_path: String,
    ours: String,
    theirs: String,
    file_path: String,
) -> Result<MergeSummary, String> {
    use kicad_unshuffle_core::sexpr::parser::parse;
    use kicad_unshuffle_core::sexpr::writer::write_to_string;
    use kicad_unshuffle_core::sort::config::SortConfig;
    use kicad_unshuffle_core::sort::engine::sort_tree;
    use kicad_unshuffle_core::merge::resolver::three_way_merge;

    let repo = KicadRepo::open(Path::new(&repo_path)).map_err(|e| e.to_string())?;
    let ours_oid = repo.resolve_rev(&ours).map_err(|e| e.to_string())?;
    let theirs_oid = repo.resolve_rev(&theirs).map_err(|e| e.to_string())?;
    let base_oid = repo.merge_base(ours_oid, theirs_oid).map_err(|e| e.to_string())?;

    let fp = std::path::Path::new(&file_path);
    eprintln!("[merge] file: {}", file_path);
    eprintln!("[merge] base: {}, ours: {}, theirs: {}", base_oid, ours_oid, theirs_oid);

    let base_raw = repo.read_file_at(base_oid, fp).map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{} not found at base", file_path))?;
    let ours_raw = repo.read_file_at(ours_oid, fp).map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{} not found at ours", file_path))?;
    let theirs_raw = repo.read_file_at(theirs_oid, fp).map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{} not found at theirs", file_path))?;

    eprintln!("[merge] base: {} bytes, ours: {} bytes, theirs: {} bytes",
        base_raw.len(), ours_raw.len(), theirs_raw.len());
    eprintln!("[merge] ours first 100 chars: {:?}", &ours_raw[..100.min(ours_raw.len())]);
    eprintln!("[merge] theirs first 100 chars: {:?}", &theirs_raw[..100.min(theirs_raw.len())]);

    // Parse and normalize before merging
    let config = SortConfig::default_all();

    let mut base = parse(&base_raw).map_err(|e| e.to_string())?;
    let mut ours_tree = parse(&ours_raw).map_err(|e| e.to_string())?;
    let mut theirs_tree = parse(&theirs_raw).map_err(|e| e.to_string())?;
    sort_tree(&mut base, &config);
    sort_tree(&mut ours_tree, &config);
    sort_tree(&mut theirs_tree, &config);

    let result = three_way_merge(&base, &ours_tree, &theirs_tree);
    let num_conflicts = result.conflicts.len();

    // Send the RAW file content to KiCanvas for rendering (not the sorted version)
    // KiCanvas needs the original formatting to parse correctly
    // Also generate diff overlay SVG
    let diff_svg = kicad_unshuffle_core::render::render_diff_overlay(&ours_raw, &theirs_raw)
        .unwrap_or_default();
    eprintln!("[merge] Generated diff SVG: {} bytes", diff_svg.len());

    let session = MergeSession::from_result(
        result,
        ours_raw,
        theirs_raw,
        diff_svg,
        file_path.clone(),
    );
    let summary = session.summary();
    *state.lock().unwrap() = Some(session);
    Ok(summary)
}
