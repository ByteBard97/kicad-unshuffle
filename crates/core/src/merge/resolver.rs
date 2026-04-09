use crate::sexpr::SExpr;
use crate::merge::{Conflict, ConflictKind, ElementChange, ElementChangeType, MergeResult, MergeStats};
use crate::merge::diff::{diff_trees, Change};
use crate::merge::identity::extract_label;
use std::collections::HashMap;

pub fn three_way_merge(base: &SExpr, ours: &SExpr, theirs: &SExpr) -> MergeResult {
    let diff_ours = diff_trees(base, ours);
    let diff_theirs = diff_trees(base, theirs);

    let ours_by_id: HashMap<String, &Change> = diff_ours.iter()
        .map(|c| (c.identity().to_string(), c)).collect();
    let theirs_by_id: HashMap<String, &Change> = diff_theirs.iter()
        .map(|c| (c.identity().to_string(), c)).collect();

    let mut all_ids: Vec<String> = ours_by_id.keys()
        .chain(theirs_by_id.keys()).cloned().collect();
    all_ids.sort();
    all_ids.dedup();

    let mut merged_children: Vec<SExpr> = Vec::new();
    let mut conflicts: Vec<Conflict> = Vec::new();
    let mut changes: Vec<ElementChange> = Vec::new();
    let mut stats = MergeStats::default();

    // Keep the tag from ours
    if let Some(tag) = ours.children().first() {
        merged_children.push(tag.clone());
    }

    for id in &all_ids {
        let our_change = ours_by_id.get(id);
        let their_change = theirs_by_id.get(id);

        match (our_change, their_change) {
            // Both unchanged
            (Some(Change::Unchanged { node, .. }), Some(Change::Unchanged { .. })) => {
                merged_children.push(node.clone());
                stats.elements_unchanged += 1;
            }

            // Only we modified
            (Some(Change::Modified { modified_node, .. }), Some(Change::Unchanged { .. }))
            | (Some(Change::Modified { modified_node, .. }), None) => {
                merged_children.push(modified_node.clone());
                stats.elements_modified_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only they modified
            (Some(Change::Unchanged { .. }), Some(Change::Modified { modified_node, .. }))
            | (None, Some(Change::Modified { modified_node, .. })) => {
                merged_children.push(modified_node.clone());
                stats.elements_modified_theirs += 1;
                stats.elements_auto_merged += 1;
            }

            // Only we added
            (Some(Change::Added { node, .. }), None) => {
                merged_children.push(node.clone());
                stats.elements_added_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only they added
            (None, Some(Change::Added { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_added_theirs += 1;
                stats.elements_auto_merged += 1;
            }

            // Both added same element
            (Some(Change::Added { node, .. }), Some(Change::Added { .. })) => {
                merged_children.push(node.clone());
                stats.elements_added_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only we deleted
            (Some(Change::Deleted { .. }), Some(Change::Unchanged { .. }))
            | (Some(Change::Deleted { .. }), None) => {
                stats.elements_deleted_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only they deleted
            (Some(Change::Unchanged { .. }), Some(Change::Deleted { .. }))
            | (None, Some(Change::Deleted { .. })) => {
                stats.elements_deleted_theirs += 1;
                stats.elements_auto_merged += 1;
            }

            // Both deleted
            (Some(Change::Deleted { .. }), Some(Change::Deleted { .. })) => {
                stats.elements_deleted_ours += 1;
            }

            // CONFLICT: both modified differently
            (Some(Change::Modified { base_node, modified_node: our_node, .. }),
             Some(Change::Modified { modified_node: their_node, .. })) => {
                if our_node == their_node {
                    merged_children.push(our_node.clone());
                    stats.elements_auto_merged += 1;
                } else {
                    merged_children.push(our_node.clone());
                    let label = extract_label(our_node);
                    conflicts.push(Conflict {
                        element_tag: our_node.tag().unwrap_or("unknown").to_string(),
                        label,
                        identity: id.clone(),
                        kind: ConflictKind::BothModified,
                        base: Some(base_node.clone()),
                        ours: Some(our_node.clone()),
                        theirs: Some(their_node.clone()),
                    });
                    stats.conflicts += 1;
                }
            }

            // CONFLICT: we modified, they deleted
            (Some(Change::Modified { base_node, modified_node, .. }),
             Some(Change::Deleted { .. })) => {
                let label = extract_label(modified_node);
                merged_children.push(modified_node.clone());
                conflicts.push(Conflict {
                    element_tag: modified_node.tag().unwrap_or("unknown").to_string(),
                    label,
                    identity: id.clone(),
                    kind: ConflictKind::ModifyDelete,
                    base: Some(base_node.clone()),
                    ours: Some(modified_node.clone()),
                    theirs: None,
                });
                stats.conflicts += 1;
            }

            // CONFLICT: they modified, we deleted
            (Some(Change::Deleted { node: base_node, .. }),
             Some(Change::Modified { modified_node, .. })) => {
                let label = extract_label(modified_node);
                merged_children.push(modified_node.clone());
                conflicts.push(Conflict {
                    element_tag: modified_node.tag().unwrap_or("unknown").to_string(),
                    label,
                    identity: id.clone(),
                    kind: ConflictKind::ModifyDelete,
                    base: Some(base_node.clone()),
                    ours: None,
                    theirs: Some(modified_node.clone()),
                });
                stats.conflicts += 1;
            }

            // Unchanged only on one side (element in base but only tracked in one diff)
            (Some(Change::Unchanged { node, .. }), None)
            | (None, Some(Change::Unchanged { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_unchanged += 1;
            }

            // Edge cases: added+deleted, added+unchanged, etc. — keep the element
            (Some(Change::Added { node, .. }), Some(Change::Deleted { .. }))
            | (Some(Change::Deleted { .. }), Some(Change::Added { node, .. }))
            | (Some(Change::Added { node, .. }), Some(Change::Unchanged { .. }))
            | (Some(Change::Added { node, .. }), Some(Change::Modified { .. }))
            | (Some(Change::Unchanged { .. }), Some(Change::Added { node, .. }))
            | (Some(Change::Modified { .. }), Some(Change::Added { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_auto_merged += 1;
            }

            (None, None) => unreachable!(),
        }
    }

    // Build the element-level change list from both diffs
    let conflict_ids: std::collections::HashSet<String> = conflicts.iter()
        .map(|c| c.identity.clone()).collect();

    for id in &all_ids {
        let our_change = ours_by_id.get(id);
        let their_change = theirs_by_id.get(id);

        // Determine element info from whichever side has it
        let node = match (our_change, their_change) {
            (Some(Change::Unchanged { node, .. }), _) => Some(node),
            (_, Some(Change::Unchanged { node, .. })) => Some(node),
            (Some(Change::Modified { modified_node, .. }), _) => Some(modified_node),
            (_, Some(Change::Modified { modified_node, .. })) => Some(modified_node),
            (Some(Change::Added { node, .. }), _) => Some(node),
            (_, Some(Change::Added { node, .. })) => Some(node),
            (Some(Change::Deleted { node, .. }), _) => Some(node),
            (_, Some(Change::Deleted { node, .. })) => Some(node),
            _ => None,
        };

        if let Some(node) = node {
            let label = extract_label(node);
            let tag = node.tag().unwrap_or("unknown").to_string();

            let change_type = if conflict_ids.contains(id) {
                ElementChangeType::Conflict
            } else {
                match (our_change, their_change) {
                    (Some(Change::Unchanged { .. }), Some(Change::Unchanged { .. })) => ElementChangeType::Unchanged,
                    (Some(Change::Unchanged { .. }), None) | (None, Some(Change::Unchanged { .. })) => ElementChangeType::Unchanged,
                    (Some(Change::Modified { .. }), Some(Change::Unchanged { .. })) | (Some(Change::Modified { .. }), None) => ElementChangeType::ModifiedOurs,
                    (Some(Change::Unchanged { .. }), Some(Change::Modified { .. })) | (None, Some(Change::Modified { .. })) => ElementChangeType::ModifiedTheirs,
                    (Some(Change::Added { .. }), None) => ElementChangeType::AddedOurs,
                    (None, Some(Change::Added { .. })) => ElementChangeType::AddedTheirs,
                    (Some(Change::Deleted { .. }), _) => ElementChangeType::DeletedOurs,
                    (_, Some(Change::Deleted { .. })) => ElementChangeType::DeletedTheirs,
                    _ => ElementChangeType::Unchanged,
                }
            };

            // Skip unchanged elements from the list — only show things that changed
            if change_type != ElementChangeType::Unchanged {
                changes.push(ElementChange {
                    identity: id.clone(),
                    label,
                    element_tag: tag,
                    change_type,
                });
            }
        }
    }

    let merged = SExpr::List(merged_children);
    MergeResult { merged, conflicts, changes, stats }
}
