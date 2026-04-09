/// KiCad schematic coordinate helpers.
///
/// KiCad schematics use:
/// - mm as the unit (since v6+)
/// - Y increases downward (screen coordinates)
/// - A4 paper: 297mm × 210mm
/// - Symbol rotation is degrees counterclockwise
/// - Default wire stroke width: 0.254mm (10 mils)
/// - Default junction radius: 0.508mm (20 mils)

/// Standard page sizes in mm
pub fn page_size(paper: &str) -> (f64, f64) {
    match paper {
        "A4" => (297.0, 210.0),
        "A3" => (420.0, 297.0),
        "A2" => (594.0, 420.0),
        "A1" => (841.0, 594.0),
        "A0" => (1189.0, 841.0),
        "A" | "USLetter" => (279.4, 215.9),
        "B" | "USLedger" => (431.8, 279.4),
        "C" => (558.8, 431.8),
        "D" => (863.6, 558.8),
        "E" => (1117.6, 863.6),
        _ => (297.0, 210.0), // default A4
    }
}

/// Default wire stroke width in mm
pub const WIRE_WIDTH: f64 = 0.254;

/// Default bus stroke width in mm
pub const BUS_WIDTH: f64 = 0.508;

/// Junction radius in mm
pub const JUNCTION_RADIUS: f64 = 0.508;

/// No-connect mark size in mm (half-width of the X)
pub const NO_CONNECT_SIZE: f64 = 0.508;

/// Default text size in mm
pub const DEFAULT_TEXT_SIZE: f64 = 1.27;

/// Default pin length in mm
pub const DEFAULT_PIN_LENGTH: f64 = 2.54;

/// Default stroke width for symbol graphics
pub const SYMBOL_STROKE_WIDTH: f64 = 0.254;

/// Build an SVG transform string for position + rotation
pub fn transform_string(x: f64, y: f64, angle: f64) -> String {
    if angle.abs() < 0.001 {
        format!("translate({:.4},{:.4})", x, y)
    } else {
        // KiCad rotation is CCW in degrees
        format!("translate({:.4},{:.4}) rotate({:.1})", x, y, -angle)
    }
}

/// Mirror transform for symbols
pub fn mirror_transform(x: f64, y: f64, angle: f64, mirror_x: bool, mirror_y: bool) -> String {
    let mut parts = vec![format!("translate({:.4},{:.4})", x, y)];
    if angle.abs() > 0.001 {
        parts.push(format!("rotate({:.1})", -angle));
    }
    if mirror_x {
        parts.push("scale(-1,1)".to_string());
    }
    if mirror_y {
        parts.push("scale(1,-1)".to_string());
    }
    parts.join(" ")
}
