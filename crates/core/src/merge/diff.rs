use crate::sexpr::SExpr;
use crate::merge::identity::extract_identity;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Change {
    Unchanged { identity: String, node: SExpr },
    Added { identity: String, node: SExpr },
    Deleted { identity: String, node: SExpr },
    Modified { identity: String, base_node: SExpr, modified_node: SExpr },
}

impl Change {
    pub fn identity(&self) -> &str {
        match self {
            Change::Unchanged { identity, .. }
            | Change::Added { identity, .. }
            | Change::Deleted { identity, .. }
            | Change::Modified { identity, .. } => identity,
        }
    }
}

pub fn diff_trees(base: &SExpr, modified: &SExpr) -> Vec<Change> {
    let base_children = base.children();
    let mod_children = modified.children();

    // Skip the tag (first child)
    let base_elems: Vec<&SExpr> = base_children.iter().skip(1).collect();
    let mod_elems: Vec<&SExpr> = mod_children.iter().skip(1).collect();

    // Index base elements by identity
    let mut base_by_id: HashMap<String, Vec<&SExpr>> = HashMap::new();
    let mut base_no_id: Vec<&SExpr> = Vec::new();
    for elem in &base_elems {
        if let Some(id) = extract_identity(elem) {
            base_by_id.entry(id).or_default().push(elem);
        } else {
            base_no_id.push(elem);
        }
    }

    // Index modified elements by identity
    let mut mod_by_id: HashMap<String, Vec<&SExpr>> = HashMap::new();
    let mut mod_no_id: Vec<&SExpr> = Vec::new();
    for elem in &mod_elems {
        if let Some(id) = extract_identity(elem) {
            mod_by_id.entry(id).or_default().push(elem);
        } else {
            mod_no_id.push(elem);
        }
    }

    let mut changes = Vec::new();

    // Compare identified elements
    let all_ids: Vec<String> = {
        let mut ids: Vec<String> = base_by_id.keys().chain(mod_by_id.keys()).cloned().collect();
        ids.sort();
        ids.dedup();
        ids
    };

    for id in &all_ids {
        let base_nodes = base_by_id.get(id);
        let mod_nodes = mod_by_id.get(id);

        match (base_nodes, mod_nodes) {
            (Some(bn), Some(mn)) => {
                let b = bn[0];
                let m = mn[0];
                if b == m {
                    changes.push(Change::Unchanged { identity: id.clone(), node: b.clone() });
                } else {
                    changes.push(Change::Modified { identity: id.clone(), base_node: b.clone(), modified_node: m.clone() });
                }
            }
            (Some(bn), None) => {
                changes.push(Change::Deleted { identity: id.clone(), node: bn[0].clone() });
            }
            (None, Some(mn)) => {
                changes.push(Change::Added { identity: id.clone(), node: mn[0].clone() });
            }
            (None, None) => unreachable!(),
        }
    }

    // Handle elements without identity — compare by structural equality
    for elem in &mod_no_id {
        let found_in_base = base_no_id.iter().any(|b| *b == *elem);
        if !found_in_base {
            changes.push(Change::Added {
                identity: format!("positional:{}", elem.tag().unwrap_or("?")),
                node: (*elem).clone(),
            });
        }
    }

    for elem in &base_no_id {
        let found_in_mod = mod_no_id.iter().any(|m| *m == *elem);
        if !found_in_mod {
            changes.push(Change::Deleted {
                identity: format!("positional:{}", elem.tag().unwrap_or("?")),
                node: (*elem).clone(),
            });
        }
    }

    changes
}
