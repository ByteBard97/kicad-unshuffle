pub mod identity;
pub mod diff;
pub mod resolver;
pub mod driver;

use crate::sexpr::SExpr;

#[derive(Debug)]
pub struct MergeResult {
    pub merged: SExpr,
    pub conflicts: Vec<Conflict>,
    pub changes: Vec<ElementChange>,
    pub stats: MergeStats,
}

/// A single element's change status in the merge.
#[derive(Debug, Clone)]
pub struct ElementChange {
    pub identity: String,
    pub label: String,
    pub element_tag: String,
    pub change_type: ElementChangeType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ElementChangeType {
    Unchanged,
    ModifiedOurs,
    ModifiedTheirs,
    AddedOurs,
    AddedTheirs,
    DeletedOurs,
    DeletedTheirs,
    Conflict,
}

#[derive(Debug, Clone)]
pub struct Conflict {
    pub element_tag: String,
    pub label: String,
    pub identity: String,
    pub kind: ConflictKind,
    pub base: Option<SExpr>,
    pub ours: Option<SExpr>,
    pub theirs: Option<SExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConflictKind {
    BothModified,
    ModifyDelete,
}

#[derive(Debug, Default)]
pub struct MergeStats {
    pub elements_unchanged: usize,
    pub elements_added_ours: usize,
    pub elements_added_theirs: usize,
    pub elements_deleted_ours: usize,
    pub elements_deleted_theirs: usize,
    pub elements_modified_ours: usize,
    pub elements_modified_theirs: usize,
    pub elements_auto_merged: usize,
    pub conflicts: usize,
}
