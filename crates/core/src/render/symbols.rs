use svg::node::element::{Circle, Group, Line, Rectangle, Text as SvgText};
use svg::node::element::path::Data;
use svg::node::element::Path;
use crate::sexpr::SExpr;
use super::TintColor;
use super::coord::*;
use super::elements::get_f64;
use std::collections::HashMap;

/// Parse the lib_symbols section into a map of name → definition
pub fn parse_lib_symbols(lib_symbols_node: &SExpr) -> HashMap<String, &SExpr> {
    let mut map = HashMap::new();
    for child in lib_symbols_node.children().iter().skip(1) {
        if child.tag() == Some("symbol") {
            if let Some(name) = child.children().get(1).and_then(|c| c.atom_value()) {
                map.insert(name.to_string(), child);
            }
        }
    }
    map
}

/// Result of rendering a symbol — body in transform group + properties at absolute coords
pub struct RenderedSymbol {
    /// The symbol body (lib_symbol graphics) inside a transform group
    pub body: Group,
    /// Properties (Reference, Value, etc.) positioned in absolute schematic coordinates
    pub properties: Vec<Group>,
}

/// Render a placed symbol instance
pub fn render_symbol(
    node: &SExpr,
    lib_symbols: &HashMap<String, &SExpr>,
    tint: &TintColor,
) -> Option<RenderedSymbol> {
    // Get lib_id
    let lib_id = node.find_child("lib_id")?;
    let lib_name = lib_id.children().get(1)?.atom_value()?;

    // Get position
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);

    // Check for mirror
    let mirror = node.find_child("mirror");
    let mirror_x = mirror.map_or(false, |m| {
        m.children().iter().any(|c| c.atom_value() == Some("x"))
    });
    let mirror_y = mirror.map_or(false, |m| {
        m.children().iter().any(|c| c.atom_value() == Some("y"))
    });

    // Get unit number
    let unit_num = node.find_child("unit")
        .and_then(|u| get_f64(u, 1))
        .unwrap_or(1.0) as i32;

    let transform = mirror_transform(x, y, angle, mirror_x, mirror_y);
    let mut body = Group::new().set("transform", transform);

    // Look up the library definition and render its graphics
    // Try full name first (e.g., "Device:R"), then short name after colon (e.g., "R")
    // Power symbols sometimes use different naming like "power:GND"
    let lib_sym = lib_symbols.get(lib_name)
        .or_else(|| {
            let short = lib_name.rsplit(':').next().unwrap_or(lib_name);
            lib_symbols.get(short)
        });
    if let Some(lib_sym) = lib_sym {
        body = render_lib_symbol_graphics(body, lib_sym, lib_name, unit_num, tint);
    }

    // Collect properties separately — they use absolute coordinates
    let mut properties = Vec::new();
    for child in node.children() {
        if child.tag() == Some("property") {
            if let Some(prop_g) = render_property(child, tint) {
                properties.push(prop_g);
            }
        }
    }

    Some(RenderedSymbol { body, properties })
}

/// Render the graphics from a library symbol definition
fn render_lib_symbol_graphics(
    mut group: Group,
    lib_sym: &SExpr,
    lib_name: &str,
    unit_num: i32,
    tint: &TintColor,
) -> Group {
    // KiCad lib symbols have sub-symbols: "Device:R_0_1" (unit 0 = common),
    // "Device:R_1_1" (unit 1, style 1), etc.
    for child in lib_sym.children() {
        if child.tag() != Some("symbol") { continue; }

        let sub_name = match child.children().get(1).and_then(|c| c.atom_value()) {
            Some(n) => n,
            None => continue,
        };

        // Parse unit and style from name like "Device:R_1_1"
        let (unit, _style) = parse_unit_style(sub_name, lib_name);

        // Unit 0 = common to all units, render always
        // Otherwise only render matching unit
        if unit != 0 && unit != unit_num {
            continue;
        }

        // Render all graphic items in this sub-symbol
        for item in child.children() {
            match item.tag() {
                Some("rectangle") => {
                    if let Some(r) = render_rectangle(item, tint) {
                        group = group.add(r);
                    }
                }
                Some("polyline") => {
                    if let Some(p) = render_polyline(item, tint) {
                        group = group.add(p);
                    }
                }
                Some("circle") => {
                    if let Some(c) = render_circle(item, tint) {
                        group = group.add(c);
                    }
                }
                Some("arc") => {
                    if let Some(a) = render_arc(item, tint) {
                        group = group.add(a);
                    }
                }
                Some("pin") => {
                    if let Some(p) = render_pin(item, tint) {
                        group = group.add(p);
                    }
                }
                Some("text") => {
                    if let Some(t) = render_lib_text(item, tint) {
                        group = group.add(t);
                    }
                }
                _ => {}
            }
        }
    }
    group
}

/// Parse unit and style numbers from sub-symbol name
/// "Device:R_1_1" with parent "Device:R" → unit=1, style=1
fn parse_unit_style(sub_name: &str, parent_name: &str) -> (i32, i32) {
    let suffix = sub_name.strip_prefix(parent_name).unwrap_or(sub_name);
    let parts: Vec<&str> = suffix.trim_start_matches('_').split('_').collect();
    let unit = parts.first().and_then(|s| s.parse().ok()).unwrap_or(0);
    let style = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    (unit, style)
}

/// Render a rectangle from lib_symbol
fn render_rectangle(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let start = node.find_child("start")?;
    let end = node.find_child("end")?;
    let x1 = get_f64(start, 1)?;
    let y1 = get_f64(start, 2)?;
    let x2 = get_f64(end, 1)?;
    let y2 = get_f64(end, 2)?;

    let x = x1.min(x2);
    let y = y1.min(y2);
    let w = (x2 - x1).abs();
    let h = (y2 - y1).abs();

    let stroke_width = get_stroke_width(node).unwrap_or(SYMBOL_STROKE_WIDTH);
    let has_fill = has_background_fill(node);

    let mut rect = Rectangle::new()
        .set("x", x).set("y", y)
        .set("width", w).set("height", h)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", stroke_width);

    if has_fill {
        // In overlay mode, use a slightly transparent fill
        match tint {
            TintColor::Normal => { rect = rect.set("fill", "#ffffee"); }
            _ => { rect = rect.set("fill", "none"); }
        }
    } else {
        rect = rect.set("fill", "none");
    }

    Some(Group::new().add(rect))
}

/// Render a polyline from lib_symbol
fn render_polyline(node: &SExpr, tint: &TintColor) -> Option<svg::node::element::Polyline> {
    let pts = node.find_child("pts")?;
    let xy_nodes: Vec<&SExpr> = pts.children().iter()
        .filter(|c| c.tag() == Some("xy"))
        .collect();

    let points: Vec<String> = xy_nodes.iter()
        .filter_map(|xy| {
            let x = get_f64(xy, 1)?;
            let y = get_f64(xy, 2)?;
            Some(format!("{:.4},{:.4}", x, y))
        })
        .collect();

    if points.is_empty() { return None; }

    let stroke_width = get_stroke_width(node).unwrap_or(SYMBOL_STROKE_WIDTH);

    Some(svg::node::element::Polyline::new()
        .set("points", points.join(" "))
        .set("stroke", tint.stroke_color())
        .set("stroke-width", stroke_width)
        .set("fill", "none")
        .set("stroke-linecap", "round")
        .set("stroke-linejoin", "round"))
}

/// Render a circle from lib_symbol
fn render_circle(node: &SExpr, tint: &TintColor) -> Option<Circle> {
    let center = node.find_child("center")?;
    let cx = get_f64(center, 1)?;
    let cy = get_f64(center, 2)?;
    let radius_node = node.find_child("radius")?;
    let r = get_f64(radius_node, 1)?;

    let stroke_width = get_stroke_width(node).unwrap_or(SYMBOL_STROKE_WIDTH);

    Some(Circle::new()
        .set("cx", cx).set("cy", cy).set("r", r)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", stroke_width)
        .set("fill", "none"))
}

/// Render an arc from lib_symbol
fn render_arc(node: &SExpr, tint: &TintColor) -> Option<Path> {
    let start = node.find_child("start")?;
    let mid = node.find_child("mid")?;
    let end = node.find_child("end")?;

    let sx = get_f64(start, 1)?;
    let sy = get_f64(start, 2)?;
    let mx = get_f64(mid, 1)?;
    let my = get_f64(mid, 2)?;
    let ex = get_f64(end, 1)?;
    let ey = get_f64(end, 2)?;

    // Calculate arc from three points (start, mid, end)
    // Use the mid point to determine the arc direction
    let (cx, cy, r) = circle_from_three_points(sx, sy, mx, my, ex, ey)?;

    // Determine sweep direction using cross product
    let cross = (mx - sx) * (ey - sy) - (my - sy) * (ex - sx);
    let sweep = if cross > 0.0 { 0 } else { 1 };
    let large_arc = 0; // Assume small arc for now

    let stroke_width = get_stroke_width(node).unwrap_or(SYMBOL_STROKE_WIDTH);

    let data = Data::new()
        .move_to((sx, sy))
        .elliptical_arc_to((r, r, 0, large_arc, sweep, ex, ey));

    Some(Path::new()
        .set("d", data)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", stroke_width)
        .set("fill", "none")
        .set("stroke-linecap", "round"))
}

/// Calculate circle center and radius from three points
fn circle_from_three_points(
    x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64,
) -> Option<(f64, f64, f64)> {
    let ax = x1 - x2;
    let ay = y1 - y2;
    let bx = x1 - x3;
    let by = y1 - y3;
    let d = 2.0 * (ax * by - ay * bx);
    if d.abs() < 1e-10 { return None; }
    let ux = (by * (ax * ax + ay * ay) - ay * (bx * bx + by * by)) / d;
    let uy = (ax * (bx * bx + by * by) - bx * (ax * ax + ay * ay)) / d;
    let cx = x1 - ux;
    let cy = y1 - uy;
    let r = ((x1 - cx).powi(2) + (y1 - cy).powi(2)).sqrt();
    Some((cx, cy, r))
}

/// Render a pin from lib_symbol
fn render_pin(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);

    let length_node = node.find_child("length")?;
    let length = get_f64(length_node, 1)?;

    // Pin extends from (at) in the direction of angle
    // angle 0 = right, 90 = up, 180 = left, 270 = down
    let rad = angle.to_radians();
    let ex = x + length * rad.cos();
    let ey = y - length * rad.sin(); // Y is inverted in screen coords

    let mut group = Group::new();

    // Pin line
    group = group.add(Line::new()
        .set("x1", x).set("y1", y)
        .set("x2", ex).set("y2", ey)
        .set("stroke", tint.stroke_color())
        .set("stroke-width", SYMBOL_STROKE_WIDTH * 0.5));

    // Pin number and name (optional, often hidden)
    // Skip for now — they add visual noise in diff mode

    Some(group)
}

/// Render text inside a lib_symbol
fn render_lib_text(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let text_val = node.children().get(1)?.atom_value()?;
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);

    let font_size = node.find_child("effects")
        .and_then(|e| e.find_child("font"))
        .and_then(|f| f.find_child("size"))
        .and_then(|s| get_f64(s, 1))
        .unwrap_or(DEFAULT_TEXT_SIZE);

    let text = SvgText::new(text_val)
        .set("x", 0.0)
        .set("y", font_size * 0.35)
        .set("font-family", "monospace")
        .set("font-size", font_size)
        .set("fill", tint.fill_color())
        .set("text-anchor", "middle");

    Some(Group::new()
        .set("transform", transform_string(x, y, angle))
        .add(text))
}

/// Render a property (Reference "R50", Value "68", etc.)
pub fn render_property(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let children = node.children();
    if children.len() < 3 { return None; }

    let _prop_name = children[1].atom_value()?;
    let prop_value = children[2].atom_value()?;

    // Check if hidden
    for child in children.iter() {
        if child.tag() == Some("hide") || child.atom_value() == Some("hide") {
            return None;
        }
    }
    if node.find_child("hide").is_some() {
        return None;
    }
    // Check (effects ... (hide yes))
    if let Some(effects) = node.find_child("effects") {
        for c in effects.children() {
            if c.tag() == Some("hide") || c.atom_value() == Some("hide") {
                return None;
            }
        }
    }

    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let angle = get_f64(at, 3).unwrap_or(0.0);

    let font_size = node.find_child("effects")
        .and_then(|e| e.find_child("font"))
        .and_then(|f| f.find_child("size"))
        .and_then(|s| get_f64(s, 1))
        .unwrap_or(DEFAULT_TEXT_SIZE);

    // Properties are positioned in absolute coordinates, not relative to symbol
    // But we're inside the symbol's group, so we need to undo the parent transform
    // For now, render in parent coords (will refine later)
    let text = SvgText::new(prop_value)
        .set("x", 0.0)
        .set("y", font_size * 0.35)
        .set("font-family", "monospace")
        .set("font-size", font_size)
        .set("fill", tint.fill_color())
        .set("text-anchor", "middle");

    Some(Group::new()
        .set("transform", transform_string(x, y, angle))
        .add(text))
}

// --- Helpers ---

fn get_stroke_width(node: &SExpr) -> Option<f64> {
    let stroke = node.find_child("stroke")?;
    let width = stroke.find_child("width")?;
    let w = get_f64(width, 1)?;
    if w < 0.001 { return None; } // 0 means default
    Some(w)
}

fn has_background_fill(node: &SExpr) -> bool {
    if let Some(fill) = node.find_child("fill") {
        if let Some(ft) = fill.find_child("type") {
            if let Some(val) = ft.children().get(1).and_then(|c| c.atom_value()) {
                return val == "background";
            }
        }
    }
    false
}
