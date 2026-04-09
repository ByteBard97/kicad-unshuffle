# SVG Rendering Polish — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Improve the Rust SVG schematic renderer to handle all remaining element types and fix visual accuracy, using KiCanvas source as the reference implementation.

**Architecture:** Each fix targets a specific file in `crates/core/src/render/`. The S-expression data model is already parsed by our existing parser. We just need to extract the right fields and emit the correct SVG elements.

**Validation:** After each change, run `cargo run -p kicad-unshuffle -- render-svg test-fixtures/scenario1-led-schematic/ours.kicad_sch -o /tmp/test.svg` and compare against the kicad-cli reference at `test-fixtures/reference-svgs/ours.svg` by rasterizing both to PNG.

---

### Task 1: Bus entry rendering

**Files:** Modify `crates/core/src/render/elements.rs`, `crates/core/src/render/schematic.rs`

**KiCanvas reference:** `src/viewers/schematic/painter.ts` lines 141-157

A bus entry is a diagonal line:
```
(bus_entry (at 100 50) (size 2.54 2.54) (uuid "..."))
```

The line goes from `(at.x, at.y)` to `(at.x + size.x, at.y + size.y)`.

- [ ] **Step 1:** Add `render_bus_entry()` to elements.rs:
```rust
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
```

- [ ] **Step 2:** Add `Some("bus_entry")` case to both `render()` and `render_to_group()` in schematic.rs
- [ ] **Step 3:** Test: verify bus entries appear in the SVG output
- [ ] **Step 4:** Commit

---

### Task 2: Hierarchical sheet rendering

**Files:** Modify `crates/core/src/render/elements.rs`, `crates/core/src/render/schematic.rs`

**KiCanvas reference:** `src/viewers/schematic/painter.ts` lines 517-597

A hierarchical sheet is a labeled rectangle:
```
(sheet (at 180 50) (size 30 20)
  (property "Sheetname" "Power System" (at 180 49) ...)
  (property "Sheetfile" "Power_System.kicad_sch" (at 180 71) ...)
  (pin "VCC" input (at 180 55 180) ...)
)
```

- [ ] **Step 1:** Add `render_sheet()` to elements.rs:
```rust
pub fn render_sheet(node: &SExpr, tint: &TintColor) -> Option<Group> {
    let at = node.find_child("at")?;
    let x = get_f64(at, 1)?;
    let y = get_f64(at, 2)?;
    let size = node.find_child("size")?;
    let w = get_f64(size, 1)?;
    let h = get_f64(size, 2)?;

    let mut group = Group::new();

    // Background fill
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

    Some(group)
}
```

- [ ] **Step 2:** Add `Some("sheet")` case to schematic.rs
- [ ] **Step 3:** Also render sheet pins as hierarchical labels at their positions
  - KiCanvas flips the rotation (0↔180, 90↔270) and swaps input/output shapes for sheet pins
- [ ] **Step 4:** Test on a schematic with hierarchical sheets (e.g., the main Astro-DB_rev5.kicad_sch)
- [ ] **Step 5:** Commit

---

### Task 3: Power symbol rendering fix

**Files:** Modify `crates/core/src/render/symbols.rs`

**KiCanvas reference:** `src/viewers/schematic/painters/symbol.ts` line 90

Power symbols are rendered exactly like regular symbols — the visual (GND bar, VCC arrow) comes from the lib_symbol definition. The issue is likely:

1. The lib_symbol name lookup might fail for power symbols (they sometimes have different naming conventions like "power:GND")
2. The polylines in the lib_symbol might have zero stroke width (meaning "use default")
3. Fill types might not be handled correctly

- [ ] **Step 1:** Debug: render a simple schematic with GND and VCC, check console output for which lib_symbols are found/missing
- [ ] **Step 2:** Fix lib_symbol lookup — try both the full lib_id and just the symbol name after the colon
```rust
// Try "power:GND" first, then just "GND"
let lib_sym = lib_symbols.get(lib_name)
    .or_else(|| {
        let short = lib_name.rsplit(':').next().unwrap_or(lib_name);
        lib_symbols.get(short)
    });
```
- [ ] **Step 3:** Fix zero stroke width handling — if stroke width is 0 or missing, use SYMBOL_STROKE_WIDTH default
- [ ] **Step 4:** Test: compare GND/VCC rendering against kicad-cli reference
- [ ] **Step 5:** Commit

---

### Task 4: Text alignment and sizing

**Files:** Modify `crates/core/src/render/elements.rs`, `crates/core/src/render/symbols.rs`

**KiCanvas reference:** Uses Newstroke vector font with precise glyph metrics. We approximate with SVG text attributes.

KiCad text has these attributes in `(effects ...)`:
```
(effects (font (size 1.27 1.27) (thickness 0.254) (bold) (italic))
  (justify left bottom))
```

- [ ] **Step 1:** Parse justify from effects:
```rust
fn get_justify(node: &SExpr) -> (String, String) {
    // Returns (horizontal, vertical): "start"/"middle"/"end", "auto"/"hanging"/"middle"
    let effects = node.find_child("effects");
    let justify = effects.and_then(|e| e.find_child("justify"));
    // KiCad: left/center/right, top/bottom
    // SVG: text-anchor start/middle/end, dominant-baseline auto/hanging/middle
    let h = justify.and_then(|j| j.children().get(1).and_then(|c| c.atom_value()));
    let v = justify.and_then(|j| j.children().get(2).and_then(|c| c.atom_value()));
    let text_anchor = match h {
        Some("left") => "start",
        Some("right") => "end",
        _ => "middle",
    };
    let baseline = match v {
        Some("top") => "hanging",
        Some("bottom") => "auto",
        _ => "middle",
    };
    (text_anchor.to_string(), baseline.to_string())
}
```

- [ ] **Step 2:** Apply justify to all text rendering (labels, properties, annotations)
- [ ] **Step 3:** Parse bold/italic from font effects, set `font-weight: bold` / `font-style: italic`
- [ ] **Step 4:** Use font size height (second value in `(size W H)`) for `font-size`, not width
- [ ] **Step 5:** Test: compare text positions against kicad-cli reference
- [ ] **Step 6:** Commit

---

### Task 5: Drawing sheet border/title block

**Files:** Modify `crates/core/src/render/schematic.rs`

**Low priority** — doesn't affect diff visualization, but makes the output look more complete.

The title block data is in the S-expression:
```
(title_block
  (title "LED Drivers")
  (date "2025-12-02")
  (rev "5.1")
  (company "Ceres Imaging")
)
```

- [ ] **Step 1:** Render page border: rectangle from (10, 10) to (width-10, height-10) with thin stroke
  - This matches KiCad's default 10mm margin
- [ ] **Step 2:** Render title block: rectangle in bottom-right corner with text fields
  - Parse title, date, rev, company from title_block
  - Position in the standard KiCad title block location
- [ ] **Step 3:** Test
- [ ] **Step 4:** Commit
