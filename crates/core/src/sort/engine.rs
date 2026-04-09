use crate::sexpr::SExpr;
use crate::sort::config::SortConfig;
use crate::sort::keys::*;

#[derive(Debug, Clone)]
pub enum SortRule {
    ByKey(KeyType),
    SectionOrder(Vec<String>),
    SectionThenKey(Vec<String>, KeyType),
}

#[derive(Debug, Clone)]
pub enum KeyType {
    Coordinate,
    Reference,
    Name,
    Numeric,
    LayerThenCoordinate,
    Raw,
}

pub fn sort_tree(expr: &mut SExpr, config: &SortConfig) {
    let tag = expr.tag().map(|s| s.to_string());

    if let Some(children) = expr.children_mut() {
        for child in children.iter_mut() {
            sort_tree(child, config);
        }
    }

    if let Some(tag) = &tag {
        if let Some(rule) = config.rules.get(tag.as_str()) {
            sort_children(expr, rule, config.grid_nm);
        }
    }
}

fn sort_children(expr: &mut SExpr, rule: &SortRule, grid_nm: i64) {
    let children = match expr.children_mut() {
        Some(c) => c,
        None => return,
    };
    if children.is_empty() {
        return;
    }

    let tag_node = children.remove(0);

    match rule {
        SortRule::ByKey(key_type) => {
            children.sort_by(|a, b| {
                let ka = extract_key(a, key_type, grid_nm);
                let kb = extract_key(b, key_type, grid_nm);
                ka.cmp(&kb)
            });
        }
        SortRule::SectionOrder(order) => {
            children.sort_by(|a, b| {
                section_position(a, order).cmp(&section_position(b, order))
            });
        }
        SortRule::SectionThenKey(order, key_type) => {
            children.sort_by(|a, b| {
                let pos_a = section_position(a, order);
                let pos_b = section_position(b, order);
                pos_a.cmp(&pos_b).then_with(|| {
                    let ka = extract_key(a, key_type, grid_nm);
                    let kb = extract_key(b, key_type, grid_nm);
                    ka.cmp(&kb)
                })
            });
        }
    }

    children.insert(0, tag_node);
}

fn section_position(node: &SExpr, order: &[String]) -> (usize, String) {
    let tag = node.tag().unwrap_or("");
    if let Some(pos) = order.iter().position(|s| s == tag) {
        (pos, String::new())
    } else {
        (order.len(), tag.to_string())
    }
}

fn extract_key(node: &SExpr, key_type: &KeyType, grid_nm: i64) -> SortKey {
    match key_type {
        KeyType::Coordinate => extract_coordinate(node, grid_nm),
        KeyType::Reference => extract_reference(node),
        KeyType::Name => extract_name(node),
        KeyType::Numeric => extract_numeric(node),
        KeyType::LayerThenCoordinate => extract_layer_then_coordinate(node, grid_nm),
        KeyType::Raw => extract_raw(node),
    }
}
