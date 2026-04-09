use crate::sexpr::SExpr;
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq)]
pub enum KeySegment {
    Str(String),
    Num(i64),
    RefDes(String, u64),
}

impl Eq for KeySegment {}

impl PartialOrd for KeySegment {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for KeySegment {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (KeySegment::Str(a), KeySegment::Str(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
            (KeySegment::Num(a), KeySegment::Num(b)) => a.cmp(b),
            (KeySegment::RefDes(pa, na), KeySegment::RefDes(pb, nb)) => {
                pa.to_lowercase().cmp(&pb.to_lowercase()).then(na.cmp(nb))
            }
            (KeySegment::Str(_), _) => Ordering::Less,
            (_, KeySegment::Str(_)) => Ordering::Greater,
            (KeySegment::Num(_), KeySegment::RefDes(..)) => Ordering::Less,
            (KeySegment::RefDes(..), KeySegment::Num(_)) => Ordering::Greater,
        }
    }
}

pub type SortKey = Vec<KeySegment>;

fn coord_to_grid(s: &str, grid_nm: i64) -> i64 {
    let val: f64 = s.parse().unwrap_or(0.0);
    let nm = (val * 1_000_000.0).round() as i64;
    (nm / grid_nm) * grid_nm
}

pub fn extract_coordinate(node: &SExpr, grid_nm: i64) -> SortKey {
    for tag in &["at", "start"] {
        if let Some(at_node) = node.find_child(tag) {
            let children = at_node.children();
            if children.len() >= 3 {
                let x = children[1].atom_value().unwrap_or("0");
                let y = children[2].atom_value().unwrap_or("0");
                return vec![
                    KeySegment::Num(coord_to_grid(x, grid_nm)),
                    KeySegment::Num(coord_to_grid(y, grid_nm)),
                ];
            }
        }
    }
    vec![KeySegment::Num(i64::MAX), KeySegment::Num(i64::MAX)]
}

pub fn extract_reference(node: &SExpr) -> SortKey {
    for child in node.children() {
        if child.tag() == Some("property") {
            let children = child.children();
            if children.len() >= 3 {
                if children[1].atom_value() == Some("Reference") {
                    if let Some(refdes) = children[2].atom_value() {
                        return vec![parse_refdes(refdes)];
                    }
                }
            }
        }
    }
    vec![KeySegment::Str(String::new())]
}

fn parse_refdes(s: &str) -> KeySegment {
    let prefix_end = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
    let prefix = s[..prefix_end].to_string();
    let num: u64 = s[prefix_end..].parse().unwrap_or(0);
    KeySegment::RefDes(prefix, num)
}

pub fn extract_name(node: &SExpr) -> SortKey {
    if let Some(val) = node.children().get(1).and_then(|c| c.atom_value()) {
        vec![KeySegment::Str(val.to_string())]
    } else {
        vec![KeySegment::Str(String::new())]
    }
}

pub fn extract_numeric(node: &SExpr) -> SortKey {
    if let Some(val) = node.children().get(1).and_then(|c| c.atom_value()) {
        let n: i64 = val.parse().unwrap_or(0);
        vec![KeySegment::Num(n)]
    } else {
        vec![KeySegment::Num(0)]
    }
}

pub fn extract_layer_then_coordinate(node: &SExpr, grid_nm: i64) -> SortKey {
    let mut key = Vec::new();
    if let Some(layer_node) = node.find_child("layer") {
        if let Some(val) = layer_node.children().get(1).and_then(|c| c.atom_value()) {
            key.push(KeySegment::Str(val.to_string()));
        }
    } else {
        key.push(KeySegment::Str(String::new()));
    }
    key.extend(extract_coordinate(node, grid_nm));
    key
}

pub fn extract_raw(node: &SExpr) -> SortKey {
    let mut parts = Vec::new();
    for child in node.children().iter().take(5) {
        if let Some(val) = child.atom_value() {
            parts.push(KeySegment::Str(val.to_string()));
        }
    }
    if parts.is_empty() {
        parts.push(KeySegment::Str(String::new()));
    }
    parts
}
