use crate::sexpr::SExpr;

pub fn extract_identity(node: &SExpr) -> Option<String> {
    let tag = node.tag()?;

    // Try UUID first
    if let Some(uuid_node) = node.find_child("uuid") {
        if let Some(uuid_val) = uuid_node.children().get(1).and_then(|c| c.atom_value()) {
            return Some(format!("uuid:{}", uuid_val));
        }
    }

    // Semantic identity for elements without UUIDs
    match tag {
        "net" => {
            if let Some(num) = node.children().get(1).and_then(|c| c.atom_value()) {
                return Some(format!("net:{}", num));
            }
        }
        "version" | "generator" | "generator_version" | "general" | "paper"
        | "title_block" | "layers" | "setup" | "lib_symbols" | "sheet_instances"
        | "embedded_fonts" | "embedded_files" => {
            return Some(format!("singleton:{}", tag));
        }
        _ => {}
    }

    None
}

pub fn extract_label(node: &SExpr) -> String {
    let tag = node.tag().unwrap_or("unknown");

    // Try reference designator
    for child in node.children() {
        if child.tag() == Some("property") {
            let children = child.children();
            if children.len() >= 3 && children[1].atom_value() == Some("Reference") {
                if let Some(refdes) = children[2].atom_value() {
                    return format!("{} {}", tag, refdes);
                }
            }
        }
    }

    // Try name from second atom
    if let Some(name) = node.children().get(1).and_then(|c| c.atom_value()) {
        let display = if name.len() > 40 { format!("{}...", &name[..37]) } else { name.to_string() };
        return format!("{} {}", tag, display);
    }

    // UUID fallback
    if let Some(uuid_node) = node.find_child("uuid") {
        if let Some(uuid) = uuid_node.children().get(1).and_then(|c| c.atom_value()) {
            let short = if uuid.len() > 8 { &uuid[..8] } else { uuid };
            return format!("{} ({}...)", tag, short);
        }
    }

    tag.to_string()
}
