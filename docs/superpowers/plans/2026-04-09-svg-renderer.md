# KiCad Schematic SVG Renderer — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust SVG renderer that converts KiCad schematic files (.kicad_sch) to SVG, with configurable tint color (red/cyan/normal) for diff overlay visualization.

**Architecture:** Parse the .kicad_sch S-expression, walk the tree, and emit SVG elements using the `svg` crate. The renderer handles: wires, junctions, labels, text, no_connects, and symbols (including library symbol definitions with pins, rectangles, circles, arcs, polylines). Symbols are rendered using their embedded lib_symbols definitions, positioned and rotated according to their `(at X Y angle)` placement.

**Tech Stack:** Rust, `svg` crate (v0.18, zero dependencies)

**Validation:** Compare output against kicad-cli reference SVGs by rasterizing both to PNG and doing pixel-level comparison.

---

## File Structure

```
crates/core/src/
├── render/
│   ├── mod.rs          # Module declaration, TintColor enum, public render_svg() function
│   ├── schematic.rs    # Walk schematic S-expression tree, dispatch to element renderers
│   ├── elements.rs     # Wire, junction, label, text, no_connect, bus renderers
│   ├── symbols.rs      # Symbol + lib_symbol renderer (pins, rectangles, circles, arcs, text)
│   └── coord.rs        # Coordinate system helpers, transform matrix, mm conversion
├── lib.rs              # Add pub mod render
crates/core/tests/
├── render_test.rs      # SVG output tests + pixel comparison against kicad-cli reference
test-fixtures/
├── reference-svgs/     # kicad-cli generated SVGs (already created)
│   ├── minimal.svg
│   ├── ours.svg
│   └── theirs.svg
```

---

### Task 1: Project setup and coordinate system

**Files:**
- Create: `crates/core/src/render/mod.rs`
- Create: `crates/core/src/render/coord.rs`
- Modify: `crates/core/src/lib.rs` — add `pub mod render`
- Modify: `crates/core/Cargo.toml` — add `svg = "0.18"`

The KiCad schematic coordinate system:
- Units are mm
- Y increases downward (screen coordinates)
- A4 page: 297mm × 210mm
- viewBox matches the page size
- Symbols have `(at X Y angle)` — angle is in degrees, counterclockwise

```rust
// render/mod.rs
pub mod coord;
pub mod schematic;
pub mod elements;
pub mod symbols;

/// Tint color for diff overlay rendering
#[derive(Debug, Clone, Copy)]
pub enum TintColor {
    Normal,              // Standard schematic colors (black on white)
    Red,                 // For "version A" in diff overlay
    Cyan,                // For "version B" in diff overlay
    Custom(u8, u8, u8),  // Arbitrary RGB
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
}

/// Render a .kicad_sch file to SVG
pub fn render_schematic_svg(content: &str, tint: TintColor) -> anyhow::Result<String> {
    let expr = crate::sexpr::parser::parse(content)?;
    schematic::render(&expr, tint)
}
```

- [ ] **Step 1:** Create module structure and TintColor enum
- [ ] **Step 2:** Add `svg = "0.18"` to Cargo.toml
- [ ] **Step 3:** Create coord.rs with helper functions for coordinate transforms
- [ ] **Step 4:** Verify it compiles
- [ ] **Step 5:** Commit

---

### Task 2: Wire and junction rendering

**Files:**
- Create: `crates/core/src/render/elements.rs`
- Create: `crates/core/src/render/schematic.rs`

Wires are the simplest element:
```
(wire (pts (xy 100.0 55.0) (xy 100.0 60.0)) (uuid "..."))
```
→ `<line x1="100" y1="55" x2="100" y2="60" stroke="red" stroke-width="0.254"/>`

Junctions:
```
(junction (at 50.0 40.0) (uuid "..."))
```
→ `<circle cx="50" cy="40" r="0.508" fill="red"/>`

- [ ] **Step 1:** Implement schematic.rs — parse page size from (paper "A4"), create SVG Document with viewBox
- [ ] **Step 2:** Implement wire renderer in elements.rs
- [ ] **Step 3:** Implement junction renderer
- [ ] **Step 4:** Add CLI subcommand: `kicad-unshuffle render-svg <file> --output <svg> [--tint red|cyan|normal]`
- [ ] **Step 5:** Test on minimal.kicad_sch — open output SVG in browser
- [ ] **Step 6:** Compare against kicad-cli reference visually
- [ ] **Step 7:** Commit

---

### Task 3: Labels, text, and no_connect rendering

**Files:**
- Modify: `crates/core/src/render/elements.rs`

Labels:
```
(label "TX2_GPIO8" (at 100.0 50.0 0) (effects (font (size 1.27 1.27))))
```
→ `<text x="100" y="50" font-size="1.27" fill="red">TX2_GPIO8</text>`

Global labels, hierarchical labels — same but with different visual shapes.

No_connect:
```
(no_connect (at 120.0 80.0) (uuid "..."))
```
→ `<g transform="translate(120,80)"><line x1="-1" y1="-1" x2="1" y2="1" stroke="red"/><line x1="1" y1="-1" x2="-1" y2="1" stroke="red"/></g>`

- [ ] **Step 1:** Implement label renderer (with rotation support)
- [ ] **Step 2:** Implement global_label and hierarchical_label
- [ ] **Step 3:** Implement text renderer
- [ ] **Step 4:** Implement no_connect (X mark)
- [ ] **Step 5:** Test on LED_Drivers.kicad_sch
- [ ] **Step 6:** Commit

---

### Task 4: Symbol rendering (the hard part)

**Files:**
- Create: `crates/core/src/render/symbols.rs`

Symbols are the most complex element. Each placed symbol references a library definition:

```
(symbol                              ← placed instance
  (lib_id "Device:R")
  (at 100.0 50.0 90)                ← position + rotation
  (uuid "...")
  (property "Reference" "R50" ...)
  (property "Value" "68" ...)
)
```

The library definition (in `lib_symbols` section) contains the visual:
```
(lib_symbols
  (symbol "Device:R"
    (symbol "Device:R_1_1"          ← unit 1, style 1
      (rectangle (start -1.016 -2.54) (end 1.016 2.54)
        (stroke (width 0.254))
        (fill (type background)))
      (pin passive line (at 0 3.81 270) (length 1.27) (name "~") (number "1"))
      (pin passive line (at 0 -3.81 90) (length 1.27) (name "~") (number "2"))
    )
  )
)
```

Rendering a symbol:
1. Look up the lib_symbol definition
2. Apply the symbol's position and rotation as a `<g transform="translate(X,Y) rotate(angle)">`
3. Draw all the lib_symbol's graphic items: rectangles, polylines, circles, arcs
4. Draw pins (line + optional pin name/number text)
5. Draw properties (Reference, Value) at their specified positions

- [ ] **Step 1:** Parse lib_symbols section — extract symbol definitions
- [ ] **Step 2:** Implement rectangle renderer
- [ ] **Step 3:** Implement polyline renderer  
- [ ] **Step 4:** Implement circle renderer
- [ ] **Step 5:** Implement arc renderer (SVG arc path commands)
- [ ] **Step 6:** Implement pin renderer (line + text)
- [ ] **Step 7:** Implement symbol instance renderer (lookup lib_symbol, apply transform, draw)
- [ ] **Step 8:** Implement property text renderer (Reference "R50", Value "68")
- [ ] **Step 9:** Test on LED_Drivers.kicad_sch — compare with kicad-cli reference
- [ ] **Step 10:** Commit

---

### Task 5: Diff overlay composition

**Files:**
- Modify: `crates/core/src/render/mod.rs`

Combine two tinted SVGs into one overlay:

```rust
pub fn render_diff_overlay(
    content_a: &str,
    content_b: &str,
) -> anyhow::Result<String> {
    let svg_a = render_schematic_svg(content_a, TintColor::Red)?;
    let svg_b = render_schematic_svg(content_b, TintColor::Cyan)?;
    
    // Extract inner SVG content (strip outer <svg> tags)
    // Combine into one SVG:
    // <svg viewBox="...">
    //   <g id="version-a">...A content...</g>
    //   <g id="version-b" style="mix-blend-mode:screen">...B content...</g>
    // </svg>
}
```

- [ ] **Step 1:** Implement render_diff_overlay()
- [ ] **Step 2:** Add CLI: `kicad-unshuffle diff-svg <ours.kicad_sch> <theirs.kicad_sch> --output diff.svg`
- [ ] **Step 3:** Test on LED_Drivers ours vs theirs
- [ ] **Step 4:** Verify: identical elements appear white, changes appear red/cyan
- [ ] **Step 5:** Commit

---

### Task 6: Wire into Tauri app

**Files:**
- Modify: `ui/src-tauri/src/commands.rs` — add render_diff_svg command
- Modify: `ui/src/components/OverlayView.vue` — display SVG string as inline SVG

- [ ] **Step 1:** Add Tauri command `render_diff_svg(repo_path, ours_rev, theirs_rev, file_path) -> String`
- [ ] **Step 2:** Update OverlayView to request SVG from backend and display inline
- [ ] **Step 3:** Add pan/zoom via CSS transform on the SVG container (or svg-pan-zoom library)
- [ ] **Step 4:** Test end-to-end in the app
- [ ] **Step 5:** Commit

---

### Task 7: Automated pixel comparison tests

**Files:**
- Create: `crates/core/tests/render_test.rs`

Use `resvg` to rasterize both our SVG and kicad-cli's SVG to PNG, then compare pixels.

- [ ] **Step 1:** Add `resvg` and `tiny-skia` to dev-dependencies
- [ ] **Step 2:** Write test that renders minimal.kicad_sch to SVG, rasterizes, compares against reference
- [ ] **Step 3:** Write test for LED_Drivers.kicad_sch
- [ ] **Step 4:** Establish acceptable pixel difference threshold
- [ ] **Step 5:** Commit
