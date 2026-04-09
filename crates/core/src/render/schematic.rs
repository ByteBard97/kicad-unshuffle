use svg::Document;
use svg::node::element::Group;
use crate::sexpr::SExpr;
use super::TintColor;
use super::coord::*;
use super::elements;
use super::symbols;

/// Render a parsed schematic S-expression to an SVG string.
pub fn render(expr: &SExpr, tint: TintColor) -> anyhow::Result<String> {
    // Get page size
    let paper = expr.find_child("paper")
        .and_then(|p| p.children().get(1))
        .and_then(|c| c.atom_value())
        .unwrap_or("A4");
    let (width, height) = page_size(paper);

    let mut doc = Document::new()
        .set("xmlns", "http://www.w3.org/2000/svg")
        .set("viewBox", format!("0 0 {:.4} {:.4}", width, height))
        .set("width", format!("{:.4}mm", width))
        .set("height", format!("{:.4}mm", height));

    // Set background
    match tint {
        TintColor::Normal => {
            doc = doc.set("style", "background:#ffffff");
        }
        _ => {
            doc = doc.set("style", "background:#000000");
        }
    }

    // Parse lib_symbols for symbol rendering
    let lib_symbols = expr.find_child("lib_symbols")
        .map(|ls| symbols::parse_lib_symbols(ls))
        .unwrap_or_default();

    // Iterate all top-level children and render each element
    for child in expr.children().iter().skip(1) {
        match child.tag() {
            Some("wire") => {
                if let Some(elem) = elements::render_wire(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("bus") => {
                if let Some(elem) = elements::render_bus(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("junction") => {
                if let Some(elem) = elements::render_junction(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("no_connect") => {
                if let Some(elem) = elements::render_no_connect(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("label") => {
                if let Some(elem) = elements::render_label(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("global_label") => {
                if let Some(elem) = elements::render_global_label(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("hierarchical_label") => {
                if let Some(elem) = elements::render_hierarchical_label(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("text") => {
                if let Some(elem) = elements::render_text(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("bus_entry") => {
                if let Some(elem) = elements::render_bus_entry(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("sheet") => {
                if let Some(elem) = elements::render_sheet(child, &tint) {
                    doc = doc.add(elem);
                }
            }
            Some("symbol") => {
                if let Some(rendered) = symbols::render_symbol(child, &lib_symbols, &tint) {
                    doc = doc.add(rendered.body);
                    for prop in rendered.properties {
                        doc = doc.add(prop);
                    }
                }
            }
            _ => {
                // Skip: version, generator, uuid, paper, title_block, lib_symbols,
                // sheet_instances, embedded_fonts, etc.
            }
        }
    }

    Ok(doc.to_string())
}

/// Render a red/cyan overlay of two schematic versions.
pub fn render_overlay(expr_a: &SExpr, expr_b: &SExpr) -> anyhow::Result<String> {
    // Get page size from version A
    let paper = expr_a.find_child("paper")
        .and_then(|p| p.children().get(1))
        .and_then(|c| c.atom_value())
        .unwrap_or("A4");
    let (width, height) = page_size(paper);

    // Render each version to SVG groups
    let svg_a = render_to_group(expr_a, TintColor::Red)?;
    let svg_b = render_to_group(expr_b, TintColor::Cyan)?;

    let group_a = Group::new()
        .set("id", "version-a")
        .add(svg_a);

    let group_b = Group::new()
        .set("id", "version-b")
        .set("style", "mix-blend-mode:screen")
        .add(svg_b);

    let doc = Document::new()
        .set("xmlns", "http://www.w3.org/2000/svg")
        .set("viewBox", format!("0 0 {:.4} {:.4}", width, height))
        .set("width", format!("{:.4}mm", width))
        .set("height", format!("{:.4}mm", height))
        .set("style", "background:#000000")
        .add(group_a)
        .add(group_b);

    Ok(doc.to_string())
}

/// Render a schematic to an SVG Group (for compositing).
fn render_to_group(expr: &SExpr, tint: TintColor) -> anyhow::Result<Group> {
    let lib_symbols = expr.find_child("lib_symbols")
        .map(|ls| symbols::parse_lib_symbols(ls))
        .unwrap_or_default();

    let mut group = Group::new();

    for child in expr.children().iter().skip(1) {
        match child.tag() {
            Some("wire") => {
                if let Some(elem) = elements::render_wire(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("bus") => {
                if let Some(elem) = elements::render_bus(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("junction") => {
                if let Some(elem) = elements::render_junction(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("no_connect") => {
                if let Some(elem) = elements::render_no_connect(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("label") => {
                if let Some(elem) = elements::render_label(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("global_label") => {
                if let Some(elem) = elements::render_global_label(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("hierarchical_label") => {
                if let Some(elem) = elements::render_hierarchical_label(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("text") => {
                if let Some(elem) = elements::render_text(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("bus_entry") => {
                if let Some(elem) = elements::render_bus_entry(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("sheet") => {
                if let Some(elem) = elements::render_sheet(child, &tint) {
                    group = group.add(elem);
                }
            }
            Some("symbol") => {
                if let Some(rendered) = symbols::render_symbol(child, &lib_symbols, &tint) {
                    group = group.add(rendered.body);
                    for prop in rendered.properties {
                        group = group.add(prop);
                    }
                }
            }
            _ => {}
        }
    }

    Ok(group)
}
