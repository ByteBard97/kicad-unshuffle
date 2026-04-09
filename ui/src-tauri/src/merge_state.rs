use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::sexpr::writer::write_to_string;
use kicad_unshuffle_core::merge::resolver::three_way_merge;
use kicad_unshuffle_core::merge::MergeResult;
use kicad_unshuffle_core::sort::config::SortConfig;
use kicad_unshuffle_core::sort::engine::sort_tree;
use serde::Serialize;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
pub struct ConflictInfo {
    pub index: usize,
    pub element_tag: String,
    pub label: String,
    pub identity: String,
    pub kind: String,
    pub base_content: Option<String>,
    pub ours_content: Option<String>,
    pub theirs_content: Option<String>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ElementChangeInfo {
    pub identity: String,
    pub label: String,
    pub element_tag: String,
    pub change_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MergeSummary {
    pub base_file: String,
    pub ours_file: String,
    pub theirs_file: String,
    pub stats: StatsInfo,
    pub conflicts: Vec<ConflictInfo>,
    pub changes: Vec<ElementChangeInfo>,
    pub ours_full_content: String,
    pub theirs_full_content: String,
    pub diff_svg: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatsInfo {
    pub unchanged: usize,
    pub added_ours: usize,
    pub added_theirs: usize,
    pub deleted_ours: usize,
    pub deleted_theirs: usize,
    pub modified_ours: usize,
    pub modified_theirs: usize,
    pub auto_merged: usize,
    pub conflicts: usize,
}

pub struct MergeSession {
    pub result: MergeResult,
    pub resolutions: Vec<Option<String>>,
    pub ours_raw: String,
    pub theirs_raw: String,
    pub diff_svg: String,
    pub base_path: String,
    pub ours_path: String,
    pub theirs_path: String,
}

pub type MergeSessionState = Mutex<Option<MergeSession>>;

impl MergeSession {
    pub fn new(base_path: &str, ours_path: &str, theirs_path: &str) -> Result<Self, String> {
        let base_raw = std::fs::read_to_string(base_path).map_err(|e| e.to_string())?;
        let ours_raw = std::fs::read_to_string(ours_path).map_err(|e| e.to_string())?;
        let theirs_raw = std::fs::read_to_string(theirs_path).map_err(|e| e.to_string())?;

        let base = parse(&base_raw).map_err(|e| e.to_string())?;
        let ours = parse(&ours_raw).map_err(|e| e.to_string())?;
        let theirs = parse(&theirs_raw).map_err(|e| e.to_string())?;

        let result = three_way_merge(&base, &ours, &theirs);
        let num_conflicts = result.conflicts.len();

        let diff_svg = kicad_unshuffle_core::render::render_diff_overlay(&ours_raw, &theirs_raw)
            .unwrap_or_default();

        Ok(MergeSession {
            result,
            resolutions: vec![None; num_conflicts],
            ours_raw,
            theirs_raw,
            diff_svg,
            base_path: base_path.to_string(),
            ours_path: ours_path.to_string(),
            theirs_path: theirs_path.to_string(),
        })
    }

    /// Create a session from a pre-computed merge result (used by repo-merge).
    pub fn from_result(
        result: MergeResult,
        ours_raw: String,
        theirs_raw: String,
        diff_svg: String,
        file_path: String,
    ) -> Self {
        let num_conflicts = result.conflicts.len();
        MergeSession {
            result,
            resolutions: vec![None; num_conflicts],
            ours_raw,
            theirs_raw,
            diff_svg,
            base_path: String::new(),
            ours_path: file_path.clone(),
            theirs_path: file_path,
        }
    }

    pub fn summary(&self) -> MergeSummary {
        let conflicts: Vec<ConflictInfo> = self.result.conflicts.iter().enumerate().map(|(i, c)| {
            ConflictInfo {
                index: i,
                element_tag: c.element_tag.clone(),
                label: c.label.clone(),
                identity: c.identity.clone(),
                kind: format!("{:?}", c.kind),
                base_content: c.base.as_ref().map(|n| write_to_string(n)),
                ours_content: c.ours.as_ref().map(|n| write_to_string(n)),
                theirs_content: c.theirs.as_ref().map(|n| write_to_string(n)),
                resolution: self.resolutions[i].clone(),
            }
        }).collect();

        let s = &self.result.stats;
        MergeSummary {
            base_file: self.base_path.clone(),
            ours_file: self.ours_path.clone(),
            theirs_file: self.theirs_path.clone(),
            stats: StatsInfo {
                unchanged: s.elements_unchanged,
                added_ours: s.elements_added_ours,
                added_theirs: s.elements_added_theirs,
                deleted_ours: s.elements_deleted_ours,
                deleted_theirs: s.elements_deleted_theirs,
                modified_ours: s.elements_modified_ours,
                modified_theirs: s.elements_modified_theirs,
                auto_merged: s.elements_auto_merged,
                conflicts: s.conflicts,
            },
            conflicts,
            changes: self.result.changes.iter().map(|c| ElementChangeInfo {
                identity: c.identity.clone(),
                label: c.label.clone(),
                element_tag: c.element_tag.clone(),
                change_type: format!("{:?}", c.change_type),
            }).collect(),
            ours_full_content: self.ours_raw.clone(),
            theirs_full_content: self.theirs_raw.clone(),
            diff_svg: self.diff_svg.clone(),
        }
    }

    pub fn save_merged(&self, output_path: &str) -> Result<String, String> {
        let unresolved: Vec<usize> = self.resolutions.iter().enumerate()
            .filter(|(_, r)| r.is_none())
            .map(|(i, _)| i)
            .collect();
        if !unresolved.is_empty() {
            return Err(format!("{} conflicts still unresolved", unresolved.len()));
        }

        let config = SortConfig::default_all();
        let mut merged = self.result.merged.clone();
        sort_tree(&mut merged, &config);
        let content = write_to_string(&merged);

        std::fs::write(output_path, &content).map_err(|e| e.to_string())?;
        Ok(format!("Saved to {}", output_path))
    }
}
