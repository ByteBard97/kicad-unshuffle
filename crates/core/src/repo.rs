//! Git repository operations for kicad-unshuffle.
//!
//! Opens a repo, finds branches, computes merge-bases, extracts KiCad file
//! contents at specific commits, and identifies which KiCad files differ
//! between two branches.

use anyhow::{Context, Result};
use git2::{Oid, Repository};
use std::path::{Path, PathBuf};

/// KiCad file extensions we care about.
const KICAD_EXTENSIONS: &[&str] = &[
    "kicad_pcb", "kicad_sch", "kicad_sym", "kicad_mod", "kicad_pro", "kicad_dru",
];

fn is_kicad_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| KICAD_EXTENSIONS.contains(&e))
        .unwrap_or(false)
}

/// A KiCad file that differs between two branches.
#[derive(Debug, Clone)]
pub struct ChangedFile {
    pub path: PathBuf,
    pub change_type: ChangeType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChangeType {
    Added,
    Deleted,
    Modified,
}

/// Three versions of a file for merging.
#[derive(Debug)]
pub struct MergeInputs {
    pub path: PathBuf,
    pub base_content: Option<String>,
    pub ours_content: Option<String>,
    pub theirs_content: Option<String>,
}

/// A handle to a git repo with KiCad-aware operations.
pub struct KicadRepo {
    repo: Repository,
}

impl KicadRepo {
    /// Open a git repository. Discovers the repo from the given path
    /// (walks up to find .git).
    pub fn open(path: &Path) -> Result<Self> {
        let repo = Repository::discover(path)
            .with_context(|| format!("no git repository found at {}", path.display()))?;
        Ok(KicadRepo { repo })
    }

    /// List all local branch names.
    pub fn branches(&self) -> Result<Vec<String>> {
        let mut names = Vec::new();
        let branches = self.repo.branches(Some(git2::BranchType::Local))?;
        for branch in branches {
            let (branch, _) = branch?;
            if let Some(name) = branch.name()? {
                names.push(name.to_string());
            }
        }
        names.sort();
        Ok(names)
    }

    /// Resolve a revision string (branch name, tag, SHA, HEAD, etc.) to an Oid.
    pub fn resolve_rev(&self, rev: &str) -> Result<Oid> {
        let obj = self.repo.revparse_single(rev)
            .with_context(|| format!("cannot resolve revision '{}'", rev))?;
        Ok(obj.id())
    }

    /// List recent commits on a branch (newest first).
    pub fn list_commits(&self, rev: &str, max_count: usize) -> Result<Vec<CommitInfo>> {
        let oid = self.resolve_rev(rev)?;
        let mut revwalk = self.repo.revwalk()?;
        revwalk.push(oid)?;
        revwalk.set_sorting(git2::Sort::TIME)?;

        let mut commits = Vec::new();
        for (i, oid_result) in revwalk.enumerate() {
            if i >= max_count { break; }
            let oid = oid_result?;
            let commit = self.repo.find_commit(oid)?;
            commits.push(CommitInfo {
                oid: format!("{}", oid),
                short_oid: format!("{}", &oid.to_string()[..8]),
                message: commit.summary().unwrap_or("").to_string(),
                author: commit.author().name().unwrap_or("").to_string(),
                time: commit.time().seconds(),
            });
        }
        Ok(commits)
    }

    /// List files changed in a specific commit (compared to its first parent).
    pub fn commit_files(&self, rev: &str) -> Result<Vec<ChangedFile>> {
        let oid = self.resolve_rev(rev)?;
        let commit = self.repo.find_commit(oid)?;
        let tree = commit.tree()?;

        let parent_tree = if commit.parent_count() > 0 {
            Some(commit.parent(0)?.tree()?)
        } else {
            None
        };

        let diff = self.repo.diff_tree_to_tree(
            parent_tree.as_ref(),
            Some(&tree),
            None,
        )?;

        let mut files = Vec::new();
        for delta in diff.deltas() {
            let path = delta.new_file().path()
                .or_else(|| delta.old_file().path());
            if let Some(path) = path {
                let change_type = match delta.status() {
                    git2::Delta::Added => ChangeType::Added,
                    git2::Delta::Deleted => ChangeType::Deleted,
                    _ => ChangeType::Modified,
                };
                files.push(ChangedFile {
                    path: path.to_path_buf(),
                    change_type,
                });
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    /// Find the merge-base (common ancestor) of two commits.
    pub fn merge_base(&self, ours: Oid, theirs: Oid) -> Result<Oid> {
        self.repo.merge_base(ours, theirs)
            .with_context(|| format!("no merge base found between {} and {}", ours, theirs))
    }

    /// Read a file's content at a specific commit.
    /// Returns None if the file doesn't exist at that commit.
    pub fn read_file_at(&self, commit_oid: Oid, path: &Path) -> Result<Option<String>> {
        let commit = self.repo.find_commit(commit_oid)
            .with_context(|| format!("commit {} not found", commit_oid))?;
        let tree = commit.tree()?;

        match tree.get_path(path) {
            Ok(entry) => {
                let obj = entry.to_object(&self.repo)?;
                let blob = obj.as_blob()
                    .with_context(|| format!("{} is not a file at {}", path.display(), commit_oid))?;
                let content = std::str::from_utf8(blob.content())
                    .with_context(|| format!("{} is not valid UTF-8", path.display()))?;
                Ok(Some(content.to_string()))
            }
            Err(_) => Ok(None), // file doesn't exist at this commit
        }
    }

    /// Find all KiCad files that differ between two commits.
    pub fn changed_kicad_files(&self, from: Oid, to: Oid) -> Result<Vec<ChangedFile>> {
        let from_commit = self.repo.find_commit(from)?;
        let to_commit = self.repo.find_commit(to)?;
        let from_tree = from_commit.tree()?;
        let to_tree = to_commit.tree()?;

        let diff = self.repo.diff_tree_to_tree(Some(&from_tree), Some(&to_tree), None)?;

        let mut files = Vec::new();
        for delta in diff.deltas() {
            let path = delta.new_file().path()
                .or_else(|| delta.old_file().path());

            if let Some(path) = path {
                if is_kicad_file(path) {
                    let change_type = match delta.status() {
                        git2::Delta::Added => ChangeType::Added,
                        git2::Delta::Deleted => ChangeType::Deleted,
                        _ => ChangeType::Modified,
                    };
                    files.push(ChangedFile {
                        path: path.to_path_buf(),
                        change_type,
                    });
                }
            }
        }

        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    /// Get the merge inputs for all KiCad files that differ between two branches.
    /// Computes merge-base automatically.
    /// Returns a list of MergeInputs, one per changed file.
    pub fn prepare_merge(
        &self,
        ours_rev: &str,
        theirs_rev: &str,
    ) -> Result<(Vec<MergeInputs>, MergePrepSummary)> {
        let ours_oid = self.resolve_rev(ours_rev)?;
        let theirs_oid = self.resolve_rev(theirs_rev)?;
        let base_oid = self.merge_base(ours_oid, theirs_oid)?;

        // Find files changed on each side
        let ours_changes = self.changed_kicad_files(base_oid, ours_oid)?;
        let theirs_changes = self.changed_kicad_files(base_oid, theirs_oid)?;

        // Collect all unique paths
        let mut all_paths: Vec<PathBuf> = Vec::new();
        for c in ours_changes.iter().chain(theirs_changes.iter()) {
            if !all_paths.contains(&c.path) {
                all_paths.push(c.path.clone());
            }
        }
        all_paths.sort();

        let mut inputs = Vec::new();
        for path in &all_paths {
            let base_content = self.read_file_at(base_oid, path)?;
            let ours_content = self.read_file_at(ours_oid, path)?;
            let theirs_content = self.read_file_at(theirs_oid, path)?;

            inputs.push(MergeInputs {
                path: path.clone(),
                base_content,
                ours_content,
                theirs_content,
            });
        }

        let summary = MergePrepSummary {
            base_rev: format!("{}", base_oid),
            ours_rev: ours_rev.to_string(),
            theirs_rev: theirs_rev.to_string(),
            ours_oid: format!("{}", ours_oid),
            theirs_oid: format!("{}", theirs_oid),
            base_oid: format!("{}", base_oid),
            files_changed: inputs.len(),
        };

        Ok((inputs, summary))
    }
}

/// Summary of a merge preparation.
#[derive(Debug, Clone)]
pub struct MergePrepSummary {
    pub base_rev: String,
    pub ours_rev: String,
    pub theirs_rev: String,
    pub ours_oid: String,
    pub theirs_oid: String,
    pub base_oid: String,
    pub files_changed: usize,
}

/// Info about a single commit.
#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub oid: String,
    pub short_oid: String,
    pub message: String,
    pub author: String,
    pub time: i64,
}
