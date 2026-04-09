pub mod coord;
pub mod schematic;
pub mod elements;
pub mod symbols;

/// Tint color for diff overlay rendering
#[derive(Debug, Clone, Copy)]
pub enum TintColor {
    /// Standard schematic colors (black strokes, white background)
    Normal,
    /// Red tint for "version A" in diff overlay
    Red,
    /// Cyan tint for "version B" in diff overlay
    Cyan,
    /// Arbitrary RGB color
    Custom(u8, u8, u8),
}

impl TintColor {
    pub fn stroke_color(&self) -> String {
        match self {
            TintColor::Normal => "#000000".to_string(),
            TintColor::Red => "#ff0000".to_string(),
            TintColor::Cyan => "#00ffff".to_string(),
            TintColor::Custom(r, g, b) => format!("#{:02x}{:02x}{:02x}", r, g, b),
        }
    }

    pub fn fill_color(&self) -> String {
        self.stroke_color()
    }

    pub fn bg_color(&self) -> String {
        match self {
            TintColor::Normal => "#ffffff".to_string(),
            _ => "#000000".to_string(), // Black background for overlay mode
        }
    }
}

/// Render a .kicad_sch file to SVG string.
pub fn render_schematic_svg(content: &str, tint: TintColor) -> anyhow::Result<String> {
    let expr = crate::sexpr::parser::parse(content)?;
    schematic::render(&expr, tint)
}

/// Render a red/cyan diff overlay of two schematic versions.
pub fn render_diff_overlay(content_a: &str, content_b: &str) -> anyhow::Result<String> {
    let expr_a = crate::sexpr::parser::parse(content_a)?;
    let expr_b = crate::sexpr::parser::parse(content_b)?;
    schematic::render_overlay(&expr_a, &expr_b)
}
