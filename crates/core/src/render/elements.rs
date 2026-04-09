use svg::node::element::{Circle, Group, Line, Rectangle, Text as SvgText};
use crate::sexpr::SExpr;
use super::TintColor;
use super::coord::*;
use super::symbols::render_property;

/// Render a wire: (wire (pts (xy X1 Y1) (xy X2 Y2)) ...)
pub fn render_wire(node: &SExpr, tint: &TintColor) -> Option<svg::node::element::Line> {
    let pts = node.find_child("pts")?;
    let xy_nodes: Vec<&SExpr> = pts.children().iter()
        .filter(|c| c.tag() == Some("xy"))
        .collect();
    if xy_nodes.len() < 2 { return None; }

    let x1 = get_f64(&xy_nodes[0], 1)?;
    let y1 = get_f64(&xy_nodes[0], 2)?;
    let x2 = get_f64(&xy_nodes[1], 1)?;
    let y2 = get_f64(&xy_nodes[1], 2)?;

    Some(Line::new()
        .set("x1", x1).set("y1", y1)
        .set("x2", x2).set("y2", y2)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", WIRE_WIDTH)
        .set("stroke-linecap", "round"))
}

/// Render a bus: same as wire but thicker
pub fn render_bus(node: &SExpr, tint: &TintColor) -> Option<svg::node::element::Line> {
    let pts = node.find_child("pts")?;
    let xy_nodes: Vec<&SExpr> = pts.children().iter()
        .filter(|c| c.tag() == Some("xy"))
        .collect();
    if xy_nodes.len() < 2 { return None; }

    let x1 = get_f64(&xy_nodes[0], 1)?;
    let y1 = get_f64(&xy_nodes[0], 2)?;
    let x2 = get_f64(&xy_nodes[1], 1)?;
    let y2 = get_f64(&xy_nodes[1], 2)?;

    Some(Line::new()
        .set("x1", x1).set("y1", y1)
        .set("x2", x2).set("y2", y2)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", BUS_WIDTH)
        .set("stroke-linecap", "round"))
}

/// Render a junction: (junction (at X Y) ...)
pub fn render_junction(node: &SExpr, tint: &TintColor) -> Option<Circle> {
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;

    Some(Circle::new()
        .set("cx", x).set("cy", y)
        .set("r", JUNCTION_RADIUS)
        .set("fill", tint.fill_color()))
}

/// Render a no_connect: (no_connect (at X Y) ...)
pub fn render_no_connect(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let s = NO_CONNECT_SIZE;

    let g = Group::new()
        .set("transform", format!("translate({},{})", x, y))
        .add(Line::new()
            .set("x1", -s).set("y1", -s)
            .set("x2", s).set("y2", s)
            .set("stroke", tint.stroke_color())
            .set("stroke-width", WIRE_WIDTH))
        .add(Line::new()
            .set("x1", s).set("y1", -s)
            .set("x2", -s).set("y2", s)
            .set("stroke", tint.stroke_color())
            .set("stroke-width", WIRE_WIDTH));
    Some(g)
}

/// Render a label: (label "TEXT" (at X Y angle) (effects ...))
pub fn render_label(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let name = node.children().get(1)?.atom_value()?;
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);
    let font_size = get_font_size(node).unwrap_or(DEFAULT_TEXT_SIZE);
    let (text_anchor, baseline) = get_justify(node);
    let bold = is_bold(node);
    let italic = is_italic(node);

    let mut text = SvgText::new(name)
        .set("x", 0.0)
        .set("y", 0.0)
        .set("font-family", "monospace")
        .set("font-size", font_size)
        .set("fill", tint.fill_color())
        .set("text-anchor", text_anchor)
        .set("dominant-baseline", baseline);
    if bold { text = text.set("font-weight", "bold"); }
    if italic { text = text.set("font-style", "italic"); }

    let g = Group::new()
        .set("transform", transform_string(x, y, angle))
        .add(text);
    Some(g)
}

/// Render a global_label: same as label with a box shape
pub fn render_global_label(node: &SExpr, tint: &TintColor) -> Option<Group> {
    // For now, render the same as a regular label
    render_label(node, tint)
}

/// Render a hierarchical_label
pub fn render_hierarchical_label(node: &SExpr, tint: &TintColor) -> Option<Group> {
    render_label(node, tint)
}

/// Render a text annotation: (text "TEXT" (at X Y angle) (effects ...))
pub fn render_text(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let text_val = node.children().get(1)?.atom_value()?;
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);
    let font_size = get_font_size(node).unwrap_or(DEFAULT_TEXT_SIZE);
    let (text_anchor, baseline) = get_justify(node);
    let bold = is_bold(node);
    let italic = is_italic(node);

    let mut text = SvgText::new(text_val)
        .set("x", 0.0)
        .set("y", 0.0)
        .set("font-family", "monospace")
        .set("font-size", font_size)
        .set("fill", tint.fill_color())
        .set("text-anchor", text_anchor)
        .set("dominant-baseline", baseline);
    if bold { text = text.set("font-weight", "bold"); }
    if italic { text = text.set("font-style", "italic"); }

    let g = Group::new()
        .set("transform", transform_string(x, y, angle))
        .add(text);
    Some(g)
}

/// Render a bus_entry: (bus_entry (at X Y) (size DX DY) ...)
/// A diagonal line from (at) to (at + size)
pub fn render_bus_entry(node: &SExpr, tint: &TintColor) -> Option<Line> {
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let size = node.find_child("size")?;
    let dx = get_f64(size, 1)?;
    let dy = get_f64(size, 2)?;

    Some(Line::new()
        .set("x1", x).set("y1", y)
        .set("x2", x + dx).set("y2", y + dy)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", WIRE_WIDTH)
        .set("stroke-linecap", "round"))
}

/// Render a hierarchical sheet: (sheet (at X Y) (size W H) (property ...) (pin ...))
/// A rectangle with properties and pins
pub fn render_sheet(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let size = node.find_child("size")?;
    let w = get_f64(size, 1)?;
    let h = get_f64(size, 2)?;

    let mut group = Group::new();

    // Sheet rectangle
    group = group.add(Rectangle::new()
        .set("x", x).set("y", y)
        .set("width", w).set("height", h)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", SYMBOL_STROKE_WIDTH)
        .set("fill", "none"));

    // Properties (sheet name, sheet file)
    for child in node.children() {
        if child.tag() == Some("property") {
            if let Some(prop) = render_property(child, tint) {
                group = group.add(prop);
            }
        }
    }

    // Sheet pins — render as small labels at the pin positions
    for child in node.children() {
        if child.tag() == Some("pin") {
            if let Some(pin_g) = render_sheet_pin(child, tint) {
                group = group.add(pin_g);
            }
        }
    }

    Some(group)
}

/// Render a sheet pin: (pin "name" input/output (at X Y angle) (effects ...))
fn render_sheet_pin(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let name = node.children().get(1)?.atom_value()?;
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);
    let font_size = get_font_size(node).unwrap_or(DEFAULT_TEXT_SIZE);

    // Small flag marker at pin location
    let marker_size = 1.0;
    let mut group = Group::new();

    // Pin marker triangle
    group = group.add(Line::new()
        .set("x1", x - marker_size).set("y1", y)
        .set("x2", x + marker_size).set("y2", y)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", WIRE_WIDTH));

    // Pin name text
    let text = SvgText::new(name)
        .set("x", x)
        .set("y", y - font_size * 0.5)
        .set("font-family", "monospace")
        .set("font-size", font_size * 0.8)
        .set("fill", tint.fill_color())
        .set("text-anchor", "middle");
    group = group.add(text);

    Some(group)
}

// --- Helpers ---

/// Get a float value from the nth child of an S-expression
pub fn get_f64(node: &SExpr, index: usize) -> Option<f64> {
    node.children().get(index)?.atom_value()?.parse::<f64>().ok()
}

/// Extract font size from (effects (font (size W H)))
fn get_font_size(node: &SExpr) -> Option<f64> {
    let effects = node.find_child("effects")?;
    let font = effects.find_child("font")?;
    let size = font.find_child("size")?;
    get_f64(size, 1) // height
}

/// Extract text justify from (effects (justify left/center/right top/bottom))
/// Returns (text-anchor, dominant-baseline) SVG attributes
pub fn get_justify(node: &SExpr) -> (String, String) {
    let effects = match node.find_child("effects") {
        Some(e) => e,
        None => return ("middle".to_string(), "central".to_string()),
    };
    let justify = match effects.find_child("justify") {
        Some(j) => j,
        None => return ("middle".to_string(), "central".to_string()),
    };

    let children: Vec<&str> = justify.children().iter()
        .skip(1)
        .filter_map(|c| c.atom_value())
        .collect();

    let text_anchor = if children.contains(&"left") {
        "start"
    } else if children.contains(&"right") {
        "end"
    } else {
        "middle"
    };

    let baseline = if children.contains(&"top") {
        "hanging"
    } else if children.contains(&"bottom") {
        "auto"
    } else {
        "central"
    };

    (text_anchor.to_string(), baseline.to_string())
}

/// Check if font has bold attribute
pub fn is_bold(node: &SExpr) -> bool {
    node.find_child("effects")
        .and_then(|e| e.find_child("font"))
        .map_or(false, |f| {
            f.children().iter().any(|c| c.atom_value() == Some("bold"))
        })
}

/// Check if font has italic attribute
pub fn is_italic(node: &SExpr) -> bool {
    node.find_child("effects")
        .and_then(|e| e.find_child("font"))
        .map_or(false, |f| {
            f.children().iter().any(|c| c.atom_value() == Some("italic"))
        })
}
