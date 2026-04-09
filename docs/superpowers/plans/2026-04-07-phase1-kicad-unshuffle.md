# kicad-unshuffle Phase 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust CLI that parses all KiCad S-expression files, sorts elements using configurable deterministic rules, and writes them back — making git diffs readable and merges tractable for team collaboration.

**Architecture:** Three-layer design: (1) a generic lossless S-expression parser, (2) a configurable sort engine that walks the tree and reorders children based on tag-specific rules, (3) a writer that serializes back to KiCad-compatible format. The `.kicad_pro` file is JSON (not S-expression) and gets its own key-sorting path.

**Tech Stack:** Rust, clap (CLI), serde + serde_json (for .kicad_pro), toml (config parsing)

---

## File Structure

```
kicad-unshuffle/
├── Cargo.toml
├── src/
│   ├── main.rs              # CLI entry point, argument parsing, file dispatch
│   ├── sexpr/
│   │   ├── mod.rs            # Module declaration
│   │   ├── parser.rs         # S-expression tokenizer and parser
│   │   └── writer.rs         # S-expression serializer (KiCad-compatible output)
│   ├── sort/
│   │   ├── mod.rs            # Module declaration
│   │   ├── engine.rs         # Tree walker that applies sort rules
│   │   ├── keys.rs           # Sort key extractors (coordinate, reference, name, etc.)
│   │   └── config.rs         # TOML config loading and default presets
│   └── json_sort.rs          # JSON key sorter for .kicad_pro files
├── config/
│   └── default.toml          # Default sort configuration
├── tests/
│   ├── fixtures/             # Small KiCad test files
│   │   ├── minimal.kicad_pcb
│   │   ├── minimal.kicad_sch
│   │   ├── minimal.kicad_sym
│   │   ├── minimal.kicad_mod
│   │   ├── minimal.kicad_pro
│   │   └── minimal.kicad_dru
│   ├── sexpr_parser_test.rs  # Parser unit tests
│   ├── sexpr_writer_test.rs  # Writer round-trip tests
│   ├── sort_keys_test.rs     # Sort key extraction tests
│   ├── sort_engine_test.rs   # Sort engine integration tests
│   └── integration_test.rs   # End-to-end: file in → normalized file out
└── docs/
    └── phase1-design.md
```

---

### Task 1: Set up Cargo project with dependencies

**Files:**
- Modify: `Cargo.toml`

- [ ] **Step 1: Configure Cargo.toml with dependencies**

```toml
[package]
name = "kicad-unshuffle"
version = "0.1.0"
edition = "2021"
description = "Canonical ordering for KiCad files — make diffs readable and merges possible"

[dependencies]
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
anyhow = "1"

[dev-dependencies]
tempfile = "3"
pretty_assertions = "1"
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: Compiles with no errors (just the default hello world main.rs)

- [ ] **Step 3: Commit**

```bash
git add Cargo.toml Cargo.lock src/main.rs
git commit -m "chore: initialize kicad-unshuffle with dependencies"
```

---

### Task 2: S-Expression Parser

**Files:**
- Create: `src/sexpr/mod.rs`
- Create: `src/sexpr/parser.rs`
- Create: `tests/fixtures/minimal.kicad_pcb`
- Create: `tests/sexpr_parser_test.rs`

The parser must handle KiCad's S-expression dialect:
- Unquoted atoms: `footprint`, `123.456`, `F.Cu`
- Quoted strings: `"Resistor SMD 0603"` with `\"` and `\\` escapes
- Nested lists: `(footprint "name" (at 10 20) (layer "F.Cu"))`
- KiCad uses tab indentation — parser ignores whitespace between tokens

- [ ] **Step 1: Create the SExpr data type and module**

Create `src/sexpr/mod.rs`:
```rust
pub mod parser;
pub mod writer;

/// A node in a KiCad S-expression tree.
/// Every KiCad file is a single top-level List node.
#[derive(Debug, Clone, PartialEq)]
pub enum SExpr {
    /// An atomic value: unquoted token or quoted string.
    /// `quoted` tracks whether it was originally quoted so the writer
    /// can reproduce it faithfully.
    Atom { value: String, quoted: bool },
    /// A parenthesized list of child nodes.
    /// In KiCad files, the first child is always an Atom acting as the "tag"
    /// (e.g., "footprint", "segment", "at").
    List(Vec<SExpr>),
}

impl SExpr {
    /// Get the tag (first atom) of a List node, or None for Atoms.
    pub fn tag(&self) -> Option<&str> {
        match self {
            SExpr::List(children) if !children.is_empty() => {
                match &children[0] {
                    SExpr::Atom { value, .. } => Some(value.as_str()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Returns true if this is an Atom node.
    pub fn is_atom(&self) -> bool {
        matches!(self, SExpr::Atom { .. })
    }

    /// Get the string value of an Atom, or None for Lists.
    pub fn atom_value(&self) -> Option<&str> {
        match self {
            SExpr::Atom { value, .. } => Some(value.as_str()),
            _ => None,
        }
    }

    /// Get children of a List, or empty slice for Atoms.
    pub fn children(&self) -> &[SExpr] {
        match self {
            SExpr::List(children) => children,
            _ => &[],
        }
    }

    /// Get mutable children of a List.
    pub fn children_mut(&mut self) -> Option<&mut Vec<SExpr>> {
        match self {
            SExpr::List(children) => Some(children),
            _ => None,
        }
    }

    /// Find the first child List with the given tag.
    pub fn find_child(&self, tag: &str) -> Option<&SExpr> {
        self.children().iter().find(|c| c.tag() == Some(tag))
    }
}
```

- [ ] **Step 2: Create the parser**

Create `src/sexpr/parser.rs`:
```rust
use super::SExpr;
use anyhow::{bail, Context, Result};

/// Parse a KiCad S-expression file from a string.
/// Returns the single top-level list node.
pub fn parse(input: &str) -> Result<SExpr> {
    let tokens = tokenize(input)?;
    let mut pos = 0;
    let result = parse_expr(&tokens, &mut pos)?;
    // Skip any trailing whitespace tokens
    while pos < tokens.len() {
        if let Token::Whitespace = tokens[pos] {
            pos += 1;
        } else {
            bail!("unexpected token after top-level expression at position {pos}");
        }
    }
    Ok(result)
}

#[derive(Debug, Clone)]
enum Token {
    Open,             // (
    Close,            // )
    Atom(String),     // unquoted token
    QuotedString(String), // "quoted string"
    Whitespace,       // spaces, tabs, newlines
}

/// Tokenize a KiCad S-expression file.
fn tokenize(input: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'(' => {
                tokens.push(Token::Open);
                i += 1;
            }
            b')' => {
                tokens.push(Token::Close);
                i += 1;
            }
            b'"' => {
                // Quoted string — scan to closing quote, handling escapes
                i += 1; // skip opening quote
                let mut s = String::new();
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' if i + 1 < bytes.len() => {
                            // Preserve escape sequence as-is
                            s.push(bytes[i] as char);
                            s.push(bytes[i + 1] as char);
                            i += 2;
                        }
                        b'"' => {
                            i += 1; // skip closing quote
                            break;
                        }
                        _ => {
                            // Handle UTF-8 properly
                            let remaining = &input[i..];
                            let ch = remaining.chars().next().unwrap();
                            s.push(ch);
                            i += ch.len_utf8();
                        }
                    }
                }
                tokens.push(Token::QuotedString(s));
            }
            b' ' | b'\t' | b'\n' | b'\r' => {
                // Collapse whitespace into a single token
                while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r') {
                    i += 1;
                }
                tokens.push(Token::Whitespace);
            }
            _ => {
                // Unquoted atom — everything until whitespace, (, ), or "
                let start = i;
                while i < bytes.len()
                    && !matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b'(' | b')' | b'"')
                {
                    i += 1;
                }
                tokens.push(Token::Atom(input[start..i].to_string()));
            }
        }
    }

    Ok(tokens)
}

/// Parse a single S-expression from the token stream.
fn parse_expr(tokens: &[Token], pos: &mut usize) -> Result<SExpr> {
    // Skip whitespace
    while *pos < tokens.len() {
        if let Token::Whitespace = tokens[*pos] {
            *pos += 1;
        } else {
            break;
        }
    }

    if *pos >= tokens.len() {
        bail!("unexpected end of input");
    }

    match &tokens[*pos] {
        Token::Open => {
            *pos += 1; // consume (
            let mut children = Vec::new();
            loop {
                // Skip whitespace
                while *pos < tokens.len() {
                    if let Token::Whitespace = tokens[*pos] {
                        *pos += 1;
                    } else {
                        break;
                    }
                }
                if *pos >= tokens.len() {
                    bail!("unexpected end of input — unclosed parenthesis");
                }
                if let Token::Close = tokens[*pos] {
                    *pos += 1; // consume )
                    break;
                }
                children.push(parse_expr(tokens, pos)?);
            }
            Ok(SExpr::List(children))
        }
        Token::Atom(s) => {
            let value = s.clone();
            *pos += 1;
            Ok(SExpr::Atom {
                value,
                quoted: false,
            })
        }
        Token::QuotedString(s) => {
            let value = s.clone();
            *pos += 1;
            Ok(SExpr::Atom {
                value,
                quoted: true,
            })
        }
        Token::Close => bail!("unexpected ')' at token position {pos}"),
        Token::Whitespace => unreachable!("whitespace should be skipped"),
    }
}
```

- [ ] **Step 3: Create a minimal test fixture**

Create `tests/fixtures/minimal.kicad_pcb`:
```
(kicad_pcb
	(version 20241229)
	(generator "pcbnew")
	(generator_version "9.0")
	(general
		(thickness 1.6)
		(legacy_teardrops no)
	)
	(paper "A4")
	(layers
		(0 "F.Cu" signal)
		(2 "B.Cu" signal)
	)
	(net 0 "")
	(net 1 "GND")
	(net 2 "VCC")
	(footprint "Package_0402:R_0402"
		(layer "F.Cu")
		(uuid "aaaa-1111")
		(at 50.0 30.0)
		(property "Reference" "R2"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
	)
	(footprint "Package_0402:R_0402"
		(layer "F.Cu")
		(uuid "bbbb-2222")
		(at 10.0 20.0)
		(property "Reference" "R1"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
	)
	(segment
		(start 50.0 30.0)
		(end 55.0 30.0)
		(width 0.2)
		(layer "F.Cu")
		(net 1)
		(uuid "cccc-3333")
	)
	(segment
		(start 10.0 20.0)
		(end 15.0 20.0)
		(width 0.2)
		(layer "B.Cu")
		(net 2)
		(uuid "dddd-4444")
	)
	(via
		(at 55.0 30.0)
		(size 0.6)
		(drill 0.3)
		(layers "F.Cu" "B.Cu")
		(net 1)
		(uuid "eeee-5555")
	)
)
```

- [ ] **Step 4: Write parser tests**

Create `tests/sexpr_parser_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::sexpr::SExpr;

#[test]
fn test_parse_simple_list() {
    let input = r#"(version 20241229)"#;
    let result = parse(input).unwrap();
    assert_eq!(result.tag(), Some("version"));
    assert_eq!(result.children().len(), 2);
}

#[test]
fn test_parse_quoted_string() {
    let input = r#"(footprint "Package_0402:R_0402")"#;
    let result = parse(input).unwrap();
    assert_eq!(result.tag(), Some("footprint"));
    match &result.children()[1] {
        SExpr::Atom { value, quoted } => {
            assert_eq!(value, "Package_0402:R_0402");
            assert!(*quoted);
        }
        _ => panic!("expected quoted atom"),
    }
}

#[test]
fn test_parse_nested() {
    let input = r#"(footprint "name" (at 10 20) (layer "F.Cu"))"#;
    let result = parse(input).unwrap();
    assert_eq!(result.tag(), Some("footprint"));
    assert_eq!(result.children().len(), 4); // tag, name, at, layer

    let at_node = result.find_child("at").unwrap();
    assert_eq!(at_node.children().len(), 3); // tag, x, y
}

#[test]
fn test_parse_minimal_pcb_fixture() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let result = parse(&input).unwrap();
    assert_eq!(result.tag(), Some("kicad_pcb"));

    // Should have: version, generator, generator_version, general, paper, layers,
    //              3 nets, 2 footprints, 2 segments, 1 via = 14 children + tag = 15
    // Actually tag is the first child, so the List has 15 items total
    let footprints: Vec<_> = result
        .children()
        .iter()
        .filter(|c| c.tag() == Some("footprint"))
        .collect();
    assert_eq!(footprints.len(), 2);

    let segments: Vec<_> = result
        .children()
        .iter()
        .filter(|c| c.tag() == Some("segment"))
        .collect();
    assert_eq!(segments.len(), 2);
}

#[test]
fn test_parse_escape_in_quoted_string() {
    let input = r#"(property "Value" "5\"x10\"")"#;
    let result = parse(input).unwrap();
    assert_eq!(result.children().len(), 3);
}
```

- [ ] **Step 5: Wire up lib.rs module structure**

Create `src/lib.rs`:
```rust
pub mod sexpr;
pub mod sort;
pub mod json_sort;
```

Create `src/sort/mod.rs` (placeholder):
```rust
pub mod engine;
pub mod keys;
pub mod config;
```

Create `src/sort/engine.rs` (placeholder):
```rust
// Sort engine — implemented in Task 4
```

Create `src/sort/keys.rs` (placeholder):
```rust
// Sort key extractors — implemented in Task 4
```

Create `src/sort/config.rs` (placeholder):
```rust
// Config loading — implemented in Task 5
```

Create `src/json_sort.rs` (placeholder):
```rust
// JSON key sorter — implemented in Task 6
```

- [ ] **Step 6: Run tests to verify they pass**

Run: `cargo test --test sexpr_parser_test`
Expected: All 5 tests pass

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat: S-expression parser with KiCad dialect support"
```

---

### Task 3: S-Expression Writer

**Files:**
- Create: `src/sexpr/writer.rs`
- Create: `tests/sexpr_writer_test.rs`

The writer must produce output that KiCad can open. KiCad uses:
- Tab indentation, one level per nesting depth
- Each list child on its own line (for top-level and major blocks)
- Short lists on a single line (e.g., `(at 10 20 90)`, `(size 0.6)`)
- Quoted strings for values containing spaces or special characters
- No trailing whitespace, single newline at end of file

The heuristic for inline vs. multi-line: a List is written inline if it contains no child Lists (only atoms). Otherwise it's multi-line with each child indented.

- [ ] **Step 1: Implement the writer**

Create `src/sexpr/writer.rs`:
```rust
use super::SExpr;
use std::io::Write;

/// Write an S-expression tree to a writer in KiCad format.
pub fn write(expr: &SExpr, out: &mut dyn Write) -> std::io::Result<()> {
    write_node(expr, out, 0)?;
    out.write_all(b"\n")?;
    Ok(())
}

/// Write to a String (convenience for tests).
pub fn write_to_string(expr: &SExpr) -> String {
    let mut buf = Vec::new();
    write(expr, &mut buf).unwrap();
    String::from_utf8(buf).unwrap()
}

fn write_node(expr: &SExpr, out: &mut dyn Write, indent: usize) -> std::io::Result<()> {
    match expr {
        SExpr::Atom { value, quoted } => {
            if *quoted || needs_quoting(value) {
                write!(out, "\"{}\"", escape_string(value))?;
            } else {
                write!(out, "{}", value)?;
            }
        }
        SExpr::List(children) => {
            if children.is_empty() {
                write!(out, "()")?;
            } else if is_inline_list(children) {
                // All-atom children: write on a single line
                write!(out, "(")?;
                for (i, child) in children.iter().enumerate() {
                    if i > 0 {
                        write!(out, " ")?;
                    }
                    write_node(child, out, indent + 1)?;
                }
                write!(out, ")")?;
            } else {
                // Has nested lists: multi-line with indentation
                write!(out, "(")?;
                // Write the tag (first child) on the same line as opening paren
                if let Some(first) = children.first() {
                    write_node(first, out, indent + 1)?;
                }
                // Remaining children on new lines, indented
                for child in children.iter().skip(1) {
                    writeln!(out)?;
                    write_indent(out, indent + 1)?;
                    write_node(child, out, indent + 1)?;
                }
                writeln!(out)?;
                write_indent(out, indent)?;
                write!(out, ")")?;
            }
        }
    }
    Ok(())
}

/// A list is "inline" if it contains only Atom children (no nested Lists).
fn is_inline_list(children: &[SExpr]) -> bool {
    children.iter().all(|c| c.is_atom())
}

fn write_indent(out: &mut dyn Write, level: usize) -> std::io::Result<()> {
    for _ in 0..level {
        out.write_all(b"\t")?;
    }
    Ok(())
}

/// Check if a string needs quoting (contains spaces, parens, quotes, or is empty).
fn needs_quoting(s: &str) -> bool {
    s.is_empty()
        || s.contains(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == '"')
}

/// Escape a string for output inside double quotes.
fn escape_string(s: &str) -> String {
    // The string may already contain escape sequences from parsing
    // (we preserved them as-is). Just return it.
    s.to_string()
}
```

- [ ] **Step 2: Write writer tests**

Create `tests/sexpr_writer_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::sexpr::writer::write_to_string;

#[test]
fn test_write_simple_list() {
    let expr = parse("(version 20241229)").unwrap();
    let output = write_to_string(&expr);
    assert_eq!(output, "(version 20241229)\n");
}

#[test]
fn test_write_quoted_string() {
    let expr = parse(r#"(footprint "Package_0402:R_0402")"#).unwrap();
    let output = write_to_string(&expr);
    assert_eq!(output, "(footprint \"Package_0402:R_0402\")\n");
}

#[test]
fn test_write_nested_multiline() {
    let expr = parse(r#"(footprint "name" (at 10 20) (layer "F.Cu"))"#).unwrap();
    let output = write_to_string(&expr);
    let expected = "(footprint \"name\"\n\t(at 10 20)\n\t(layer \"F.Cu\")\n)\n";
    assert_eq!(output, expected);
}

#[test]
fn test_roundtrip_minimal_pcb() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let expr = parse(&input).unwrap();
    let output = write_to_string(&expr);
    // Parse the output again and verify it's identical
    let expr2 = parse(&output).unwrap();
    assert_eq!(expr, expr2, "round-trip parse should produce identical tree");
}

#[test]
fn test_idempotent_write() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let expr = parse(&input).unwrap();
    let output1 = write_to_string(&expr);
    let expr2 = parse(&output1).unwrap();
    let output2 = write_to_string(&expr2);
    assert_eq!(output1, output2, "writer must be idempotent");
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test --test sexpr_writer_test`
Expected: All 5 tests pass

- [ ] **Step 4: Commit**

```bash
git add src/sexpr/writer.rs tests/sexpr_writer_test.rs
git commit -m "feat: S-expression writer with KiCad-compatible formatting"
```

---

### Task 4: Sort Key Extractors and Sort Engine

**Files:**
- Create: `src/sort/keys.rs`
- Create: `src/sort/engine.rs`
- Create: `tests/sort_keys_test.rs`
- Create: `tests/sort_engine_test.rs`

The sort engine walks the S-expression tree and reorders children of List nodes according to rules looked up by the list's tag. Sort key extractors pull comparable values from S-expression nodes.

- [ ] **Step 1: Implement sort key extractors**

Replace `src/sort/keys.rs` with:
```rust
use crate::sexpr::SExpr;
use std::cmp::Ordering;

/// A sort key extracted from an S-expression node.
/// Uses a vector of comparable segments so we can compose multi-level keys
/// (e.g., layer then X then Y).
#[derive(Debug, Clone, PartialEq)]
pub enum KeySegment {
    /// String comparison (case-insensitive)
    Str(String),
    /// Numeric comparison (f64 for coordinates, rounded to grid)
    Num(i64), // stored as nanometers or integer for exact comparison
    /// For alphanumeric reference designator sorting: ("R", 27)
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
                pa.to_lowercase()
                    .cmp(&pb.to_lowercase())
                    .then(na.cmp(nb))
            }
            // Cross-type: Str < Num < RefDes (arbitrary but stable)
            (KeySegment::Str(_), _) => Ordering::Less,
            (_, KeySegment::Str(_)) => Ordering::Greater,
            (KeySegment::Num(_), KeySegment::RefDes(..)) => Ordering::Less,
            (KeySegment::RefDes(..), KeySegment::Num(_)) => Ordering::Greater,
        }
    }
}

pub type SortKey = Vec<KeySegment>;

/// Round a floating-point coordinate to an integer grid (units: 10 nanometers).
/// 0.01mm grid = 10000 nm. This prevents float noise from flipping sort order.
fn coord_to_grid(s: &str, grid_nm: i64) -> i64 {
    let val: f64 = s.parse().unwrap_or(0.0);
    let nm = (val * 1_000_000.0).round() as i64; // mm to nm
    (nm / grid_nm) * grid_nm
}

/// Extract coordinate sort key from a node: find `(at X Y)` or `(start X Y)`.
pub fn extract_coordinate(node: &SExpr, grid_nm: i64) -> SortKey {
    // Try (at X Y) first, then (start X Y)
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
    // Fallback: sort to the end
    vec![KeySegment::Num(i64::MAX), KeySegment::Num(i64::MAX)]
}

/// Extract reference designator from a node's properties.
/// Looks for `(property "Reference" "R27" ...)`.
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
    // Fallback
    vec![KeySegment::Str(String::new())]
}

/// Parse a reference designator like "R27" into ("R", 27) for natural sorting.
fn parse_refdes(s: &str) -> KeySegment {
    let prefix_end = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
    let prefix = s[..prefix_end].to_string();
    let num: u64 = s[prefix_end..].parse().unwrap_or(0);
    KeySegment::RefDes(prefix, num)
}

/// Extract the second atom (name) from a list: `(net 1 "GND")` → "1".
pub fn extract_name(node: &SExpr) -> SortKey {
    if let Some(val) = node.children().get(1).and_then(|c| c.atom_value()) {
        vec![KeySegment::Str(val.to_string())]
    } else {
        vec![KeySegment::Str(String::new())]
    }
}

/// Extract numeric value from second atom: `(net 1 "GND")` → 1.
pub fn extract_numeric(node: &SExpr) -> SortKey {
    if let Some(val) = node.children().get(1).and_then(|c| c.atom_value()) {
        let n: i64 = val.parse().unwrap_or(0);
        vec![KeySegment::Num(n)]
    } else {
        vec![KeySegment::Num(0)]
    }
}

/// Extract layer then coordinate: for segments, vias, graphics.
pub fn extract_layer_then_coordinate(node: &SExpr, grid_nm: i64) -> SortKey {
    let mut key = Vec::new();
    // Layer
    if let Some(layer_node) = node.find_child("layer") {
        if let Some(val) = layer_node.children().get(1).and_then(|c| c.atom_value()) {
            key.push(KeySegment::Str(val.to_string()));
        }
    } else {
        key.push(KeySegment::Str(String::new()));
    }
    // Coordinate
    key.extend(extract_coordinate(node, grid_nm));
    key
}

/// Fallback: raw text representation for stable but arbitrary ordering.
pub fn extract_raw(node: &SExpr) -> SortKey {
    // Use the first few atoms as a rough sort key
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
```

- [ ] **Step 2: Write sort key tests**

Create `tests/sort_keys_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::sort::keys::*;

#[test]
fn test_extract_coordinate_from_at() {
    let node = parse(r#"(footprint "R" (at 50.0 30.0))"#).unwrap();
    let key = extract_coordinate(&node, 10000);
    assert_eq!(
        key,
        vec![KeySegment::Num(50_000_000), KeySegment::Num(30_000_000)]
    );
}

#[test]
fn test_extract_coordinate_from_start() {
    let node = parse(r#"(segment (start 10.5 20.3) (end 15.0 20.3))"#).unwrap();
    let key = extract_coordinate(&node, 10000);
    assert_eq!(
        key,
        vec![KeySegment::Num(10_500_000), KeySegment::Num(20_300_000)]
    );
}

#[test]
fn test_extract_coordinate_grid_rounding() {
    // 10.0004mm should round to 10.000mm on a 10000nm (0.01mm) grid
    let node = parse(r#"(footprint "R" (at 10.00004 20.0))"#).unwrap();
    let key = extract_coordinate(&node, 10000);
    assert_eq!(
        key,
        vec![KeySegment::Num(10_000_000), KeySegment::Num(20_000_000)]
    );
}

#[test]
fn test_extract_reference() {
    let node = parse(r#"(symbol (property "Reference" "R27" (at 0 0)))"#).unwrap();
    let key = extract_reference(&node);
    assert_eq!(key, vec![KeySegment::RefDes("R".to_string(), 27)]);
}

#[test]
fn test_refdes_natural_sort_order() {
    let r2 = KeySegment::RefDes("R".to_string(), 2);
    let r10 = KeySegment::RefDes("R".to_string(), 10);
    let c1 = KeySegment::RefDes("C".to_string(), 1);
    assert!(c1 < r2);
    assert!(r2 < r10);
}

#[test]
fn test_extract_numeric() {
    let node = parse(r#"(net 42 "VCC")"#).unwrap();
    let key = extract_numeric(&node);
    assert_eq!(key, vec![KeySegment::Num(42)]);
}

#[test]
fn test_extract_layer_then_coordinate() {
    let node =
        parse(r#"(segment (start 10.0 20.0) (end 15.0 20.0) (layer "F.Cu"))"#).unwrap();
    let key = extract_layer_then_coordinate(&node, 10000);
    assert_eq!(
        key,
        vec![
            KeySegment::Str("F.Cu".to_string()),
            KeySegment::Num(10_000_000),
            KeySegment::Num(20_000_000),
        ]
    );
}
```

- [ ] **Step 3: Run key extractor tests**

Run: `cargo test --test sort_keys_test`
Expected: All 7 tests pass

- [ ] **Step 4: Implement the sort engine**

Replace `src/sort/engine.rs` with:
```rust
use crate::sexpr::SExpr;
use crate::sort::config::SortConfig;
use crate::sort::keys::*;

/// Sort an S-expression tree in place according to the given configuration.
/// Recursively walks the tree, sorting children of each List node
/// according to rules looked up by the list's tag.
pub fn sort_tree(expr: &mut SExpr, config: &SortConfig) {
    let tag = expr.tag().map(|s| s.to_string());

    // First, recurse into all children
    if let Some(children) = expr.children_mut() {
        for child in children.iter_mut() {
            sort_tree(child, config);
        }
    }

    // Then sort this node's children if we have a rule for it
    if let Some(tag) = &tag {
        if let Some(rule) = config.rules.get(tag.as_str()) {
            sort_children(expr, rule, config.grid_nm);
        }
    }
}

/// Sort the children of a List node according to a sort rule.
fn sort_children(expr: &mut SExpr, rule: &SortRule, grid_nm: i64) {
    let children = match expr.children_mut() {
        Some(c) => c,
        None => return,
    };

    if children.is_empty() {
        return;
    }

    // Separate the tag (first child) from sortable children
    // Also separate "header" children that should maintain fixed positions
    // (version, generator, general, setup, layers, etc.)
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
            // Sort by position in the section_order list.
            // Items not in the list go to the end, sorted by tag name.
            children.sort_by(|a, b| {
                let pos_a = section_position(a, order);
                let pos_b = section_position(b, order);
                pos_a.cmp(&pos_b)
            });
        }
        SortRule::SectionThenKey(order, key_type) => {
            // Sort by section order first, then within each section by key.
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

/// Get the position of a node in the section order, or a high number for unlisted tags.
fn section_position(node: &SExpr, order: &[String]) -> (usize, String) {
    let tag = node.tag().unwrap_or("");
    if let Some(pos) = order.iter().position(|s| s == tag) {
        (pos, String::new())
    } else {
        // Unlisted items go after all listed items, sorted by tag name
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

/// How to sort children of a particular tag.
#[derive(Debug, Clone)]
pub enum SortRule {
    /// Sort all children by a single key type.
    ByKey(KeyType),
    /// Sort children by their tag's position in a fixed section ordering.
    SectionOrder(Vec<String>),
    /// Sort by section order, then within same-tag sections by key.
    SectionThenKey(Vec<String>, KeyType),
}

/// What key to extract from a node for sorting.
#[derive(Debug, Clone)]
pub enum KeyType {
    Coordinate,
    Reference,
    Name,
    Numeric,
    LayerThenCoordinate,
    Raw,
}
```

- [ ] **Step 5: Write sort engine tests**

Create `tests/sort_engine_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::sexpr::writer::write_to_string;
use kicad_unshuffle::sort::config::SortConfig;
use kicad_unshuffle::sort::engine::sort_tree;

#[test]
fn test_sort_footprints_by_coordinate() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let mut expr = parse(&input).unwrap();
    let config = SortConfig::default_pcb();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);

    // R1 at (10, 20) should come before R2 at (50, 30) when sorted by coordinate
    let r1_pos = output.find("\"R1\"").unwrap();
    let r2_pos = output.find("\"R2\"").unwrap();
    assert!(
        r1_pos < r2_pos,
        "R1 (at 10,20) should appear before R2 (at 50,30) in coordinate sort"
    );
}

#[test]
fn test_sort_segments_by_layer_then_coordinate() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let mut expr = parse(&input).unwrap();
    let config = SortConfig::default_pcb();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);

    // B.Cu segment (start 10,20) should come before F.Cu segment (start 50,30)
    // because "B.Cu" < "F.Cu" alphabetically
    let bcu_pos = output.find("\"B.Cu\"\n\t\t(net 2)").unwrap();
    let fcu_pos = output.find("\"F.Cu\"\n\t\t(net 1)").unwrap();
    assert!(
        bcu_pos < fcu_pos,
        "B.Cu segment should appear before F.Cu segment"
    );
}

#[test]
fn test_sort_nets_by_number() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let mut expr = parse(&input).unwrap();
    let config = SortConfig::default_pcb();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);

    let net0_pos = output.find("(net 0 \"\")").unwrap();
    let net1_pos = output.find("(net 1 \"GND\")").unwrap();
    let net2_pos = output.find("(net 2 \"VCC\")").unwrap();
    assert!(net0_pos < net1_pos);
    assert!(net1_pos < net2_pos);
}

#[test]
fn test_sort_is_idempotent() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let config = SortConfig::default_pcb();

    let mut expr1 = parse(&input).unwrap();
    sort_tree(&mut expr1, &config);
    let output1 = write_to_string(&expr1);

    let mut expr2 = parse(&output1).unwrap();
    sort_tree(&mut expr2, &config);
    let output2 = write_to_string(&expr2);

    assert_eq!(output1, output2, "sorting must be idempotent");
}

#[test]
fn test_section_order_preserved() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let mut expr = parse(&input).unwrap();
    let config = SortConfig::default_pcb();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);

    // version should come before layers, which should come before footprints
    let version_pos = output.find("(version").unwrap();
    let layers_pos = output.find("(layers").unwrap();
    let footprint_pos = output.find("(footprint").unwrap();
    let segment_pos = output.find("(segment").unwrap();
    assert!(version_pos < layers_pos);
    assert!(layers_pos < footprint_pos);
    assert!(footprint_pos < segment_pos);
}
```

- [ ] **Step 6: Run sort engine tests**

Run: `cargo test --test sort_engine_test`
Expected: All 5 tests pass

- [ ] **Step 7: Commit**

```bash
git add src/sort/ tests/sort_keys_test.rs tests/sort_engine_test.rs
git commit -m "feat: sort engine with configurable key extractors"
```

---

### Task 5: Sort Configuration (TOML + Default Presets)

**Files:**
- Replace: `src/sort/config.rs`
- Create: `config/default.toml`
- Create: `tests/fixtures/minimal.kicad_sch`
- Create: `tests/fixtures/minimal.kicad_sym`
- Create: `tests/fixtures/minimal.kicad_mod`
- Create: `tests/fixtures/minimal.kicad_dru`

- [ ] **Step 1: Implement config loading with hardcoded defaults**

Replace `src/sort/config.rs` with:
```rust
use crate::sort::engine::{KeyType, SortRule};
use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

/// Complete sort configuration for kicad-unshuffle.
pub struct SortConfig {
    /// Map from S-expression tag name to the rule for sorting its children.
    pub rules: HashMap<String, SortRule>,
    /// Coordinate grid for rounding, in nanometers. Default: 10000 (= 0.01mm).
    pub grid_nm: i64,
}

impl SortConfig {
    /// Load config from a TOML file, falling back to defaults for unspecified rules.
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let table: toml::Value = content.parse()?;

        let mut config = Self::default_all();

        // Override grid if specified
        if let Some(grid) = table.get("grid_mm").and_then(|v| v.as_float()) {
            config.grid_nm = (grid * 1_000_000.0).round() as i64;
        }

        // Override individual rules from [sort_rules.<tag>] sections
        if let Some(rules_table) = table.get("sort_rules").and_then(|v| v.as_table()) {
            for (tag, rule_val) in rules_table {
                if let Some(rule) = parse_rule(rule_val) {
                    config.rules.insert(tag.clone(), rule);
                }
            }
        }

        Ok(config)
    }

    /// Default configuration covering all KiCad file types.
    pub fn default_all() -> Self {
        let mut rules = HashMap::new();

        // === PCB top-level ===
        let pcb_section_order: Vec<String> = [
            "version", "generator", "generator_version", "general", "paper",
            "title_block", "layers", "setup", "property", "net",
            "footprint", "gr_line", "gr_arc", "gr_circle", "gr_rect",
            "gr_poly", "gr_text", "gr_text_box", "dimension",
            "segment", "arc", "via", "zone", "group", "generated",
            "embedded_fonts", "embedded_files",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        rules.insert(
            "kicad_pcb".to_string(),
            SortRule::SectionThenKey(pcb_section_order, KeyType::Coordinate),
        );

        // === PCB elements ===
        rules.insert("footprint".to_string(), SortRule::ByKey(KeyType::Raw));
        // Note: footprints at the top level are sorted by coordinate via kicad_pcb rule.
        // This rule sorts children WITHIN a footprint block (properties, pads, etc.)

        // === Schematic top-level ===
        let sch_section_order: Vec<String> = [
            "version", "generator", "generator_version", "uuid", "paper",
            "title_block", "lib_symbols", "symbol", "wire", "bus",
            "bus_entry", "label", "global_label", "hierarchical_label",
            "netclass_flag", "no_connect", "junction", "text", "text_box",
            "table", "sheet", "sheet_instances", "group",
            "embedded_fonts", "embedded_files",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        rules.insert(
            "kicad_sch".to_string(),
            SortRule::SectionThenKey(sch_section_order, KeyType::Raw),
        );

        // Schematic symbols by reference designator
        // (This is the key used when multiple "symbol" nodes are at the same section position)
        // We need a custom approach: symbol children are sorted by reference at the
        // kicad_sch level via SectionThenKey with Reference for the "symbol" tag entries.
        // For within-symbol sorting, use Raw.
        rules.insert("symbol".to_string(), SortRule::ByKey(KeyType::Raw));

        // === Symbol library ===
        let sym_lib_section_order: Vec<String> = [
            "version", "generator", "generator_version", "symbol",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        rules.insert(
            "kicad_symbol_lib".to_string(),
            SortRule::SectionThenKey(sym_lib_section_order, KeyType::Name),
        );

        // === Footprint file (standalone .kicad_mod) ===
        // Children within a footprint: sort pads, graphics, etc.
        // Use raw sorting for now — pad by number, graphics by position
        rules.insert("pad".to_string(), SortRule::ByKey(KeyType::Raw));

        SortConfig {
            rules,
            grid_nm: 10_000, // 0.01mm
        }
    }

    /// Convenience: PCB-specific defaults (for tests).
    pub fn default_pcb() -> Self {
        Self::default_all()
    }
}

/// Parse a sort rule from a TOML value.
fn parse_rule(val: &toml::Value) -> Option<SortRule> {
    let table = val.as_table()?;

    if let Some(key_str) = table.get("key").and_then(|v| v.as_str()) {
        let key_type = parse_key_type(key_str)?;

        if let Some(order_arr) = table.get("section_order").and_then(|v| v.as_array()) {
            let order: Vec<String> = order_arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            Some(SortRule::SectionThenKey(order, key_type))
        } else {
            Some(SortRule::ByKey(key_type))
        }
    } else if let Some(order_arr) = table.get("section_order").and_then(|v| v.as_array()) {
        let order: Vec<String> = order_arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        Some(SortRule::SectionOrder(order))
    } else {
        None
    }
}

fn parse_key_type(s: &str) -> Option<KeyType> {
    match s {
        "coordinate" => Some(KeyType::Coordinate),
        "reference" => Some(KeyType::Reference),
        "name" => Some(KeyType::Name),
        "numeric" => Some(KeyType::Numeric),
        "layer_then_coordinate" => Some(KeyType::LayerThenCoordinate),
        "raw" => Some(KeyType::Raw),
        _ => None,
    }
}
```

- [ ] **Step 2: Create default config TOML**

Create `config/default.toml`:
```toml
# kicad-unshuffle default sort configuration
# Optimized for merge-friendly diffs in team collaboration

# Coordinate rounding grid in mm. Prevents float noise from flipping sort order.
# 0.01mm is fine-grained enough for most boards.
grid_mm = 0.01

# Override any built-in sort rule by adding a section here.
# Available key types: coordinate, reference, name, numeric, layer_then_coordinate, raw
#
# Example: sort footprints by reference designator instead of coordinate:
# [sort_rules.footprint]
# key = "reference"
```

- [ ] **Step 3: Create minimal test fixtures for other file types**

Create `tests/fixtures/minimal.kicad_sch`:
```
(kicad_sch
	(version 20250114)
	(generator "eeschema")
	(generator_version "9.0")
	(uuid "bc366f81-f12c-49f6-997f-6b731746030a")
	(paper "A4")
	(lib_symbols
	)
	(symbol
		(lib_id "Device:R")
		(at 100.0 50.0 0)
		(uuid "1111-aaaa")
		(property "Reference" "R2"
			(at 100.0 48.0 0)
		)
		(property "Value" "10K"
			(at 100.0 52.0 0)
		)
	)
	(symbol
		(lib_id "Device:R")
		(at 50.0 30.0 0)
		(uuid "2222-bbbb")
		(property "Reference" "R1"
			(at 50.0 28.0 0)
		)
		(property "Value" "4.7K"
			(at 50.0 32.0 0)
		)
	)
	(wire
		(pts
			(xy 100.0 55.0)
			(xy 100.0 60.0)
		)
		(uuid "3333-cccc")
	)
	(wire
		(pts
			(xy 50.0 35.0)
			(xy 50.0 40.0)
		)
		(uuid "4444-dddd")
	)
	(junction
		(at 50.0 40.0)
		(uuid "5555-eeee")
	)
	(sheet_instances
		(path "/"
			(page "1")
		)
	)
)
```

Create `tests/fixtures/minimal.kicad_sym`:
```
(kicad_symbol_lib
	(version 20241209)
	(generator "kicad_symbol_editor")
	(generator_version "9.0")
	(symbol "ZZZ_Resistor"
		(property "Reference" "R"
			(at 0 0 0)
		)
	)
	(symbol "AAA_Capacitor"
		(property "Reference" "C"
			(at 0 0 0)
		)
	)
)
```

Create `tests/fixtures/minimal.kicad_mod`:
```
(footprint "R_0402"
	(version 20241229)
	(generator "pcbnew")
	(generator_version "9.0")
	(layer "F.Cu")
	(property "Reference" "REF**"
		(at 0 -1.05 0)
		(layer "F.SilkS")
	)
	(property "Value" "R_0402"
		(at 0 1.05 0)
		(layer "F.Fab")
	)
	(pad "2" smd roundrect
		(at 0.48 0)
		(size 0.56 0.62)
		(layers "F.Cu" "F.Paste" "F.Mask")
		(roundrect_rratio 0.25)
	)
	(pad "1" smd roundrect
		(at -0.48 0)
		(size 0.56 0.62)
		(layers "F.Cu" "F.Paste" "F.Mask")
		(roundrect_rratio 0.25)
	)
)
```

Create `tests/fixtures/minimal.kicad_pro`:
```json
{
  "board": {
    "design_settings": {
      "defaults": {
        "board_outline_line_width": 0.05
      }
    },
    "3dviewports": []
  },
  "meta": {
    "filename": "test.kicad_pro",
    "version": 2
  },
  "libraries": {
    "pinned_footprint_libs": [],
    "pinned_symbol_libs": []
  }
}
```

Create `tests/fixtures/minimal.kicad_dru`:
```
(version 1)

(rule "Clearance"
	(condition "A.Type == 'Track' && B.Type == 'Track'")
	(constraint clearance (min 0.2mm))
)

(rule "Via Size"
	(condition "A.Type == 'Via'")
	(constraint hole_size (min 0.3mm))
)
```

- [ ] **Step 4: Run all tests to verify config works**

Run: `cargo test`
Expected: All tests pass

- [ ] **Step 5: Commit**

```bash
git add src/sort/config.rs config/ tests/fixtures/
git commit -m "feat: TOML-based sort configuration with default presets"
```

---

### Task 6: JSON Sorter for .kicad_pro Files

**Files:**
- Replace: `src/json_sort.rs`

- [ ] **Step 1: Implement recursive JSON key sorting**

Replace `src/json_sort.rs` with:
```rust
use anyhow::Result;
use serde_json::Value;

/// Sort all object keys in a JSON value recursively.
/// Arrays preserve their order; only object keys are sorted.
pub fn sort_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted = serde_json::Map::new();
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for key in keys {
                sorted.insert(key.clone(), sort_json(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_json).collect()),
        other => other.clone(),
    }
}

/// Read a JSON file, sort all keys, and return the sorted JSON string.
pub fn sort_json_file(content: &str) -> Result<String> {
    let value: Value = serde_json::from_str(content)?;
    let sorted = sort_json(&value);
    let output = serde_json::to_string_pretty(&sorted)?;
    Ok(format!("{}\n", output))
}
```

- [ ] **Step 2: Run all tests to verify nothing broke**

Run: `cargo test`
Expected: All tests pass

- [ ] **Step 3: Commit**

```bash
git add src/json_sort.rs
git commit -m "feat: recursive JSON key sorter for .kicad_pro files"
```

---

### Task 7: CLI Entry Point

**Files:**
- Replace: `src/main.rs`

- [ ] **Step 1: Implement the CLI**

Replace `src/main.rs` with:
```rust
use anyhow::{bail, Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

use kicad_unshuffle::json_sort;
use kicad_unshuffle::sexpr;
use kicad_unshuffle::sort::config::SortConfig;
use kicad_unshuffle::sort::engine::sort_tree;

#[derive(Parser)]
#[command(
    name = "kicad-unshuffle",
    about = "Canonical ordering for KiCad files — make diffs readable and merges possible"
)]
struct Cli {
    /// KiCad files to normalize
    #[arg(required_unless_present = "stdin")]
    files: Vec<PathBuf>,

    /// Sort configuration file (TOML). Uses built-in defaults if not specified.
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Output file (only valid with a single input file). Default: in-place.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Exit with error code 1 if any file would change (for CI).
    #[arg(long)]
    check: bool,

    /// Print what would change without modifying files.
    #[arg(long)]
    dry_run: bool,

    /// Read from stdin and write to stdout.
    #[arg(long)]
    stdin: bool,

    /// File type hint when using --stdin (e.g., "pcb", "sch", "pro").
    #[arg(long, default_value = "pcb")]
    stdin_type: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let config = match &cli.config {
        Some(path) => SortConfig::load(path)
            .with_context(|| format!("failed to load config from {}", path.display()))?,
        None => SortConfig::default_all(),
    };

    if cli.stdin {
        return process_stdin(&cli, &config);
    }

    if cli.files.is_empty() {
        bail!("no input files specified");
    }

    if cli.output.is_some() && cli.files.len() > 1 {
        bail!("--output can only be used with a single input file");
    }

    let mut any_changed = false;

    for file_path in &cli.files {
        let changed = process_file(file_path, cli.output.as_deref(), &config, cli.dry_run)
            .with_context(|| format!("failed to process {}", file_path.display()))?;
        if changed {
            any_changed = true;
            if cli.dry_run || cli.check {
                eprintln!("would change: {}", file_path.display());
            } else {
                eprintln!("normalized: {}", file_path.display());
            }
        }
    }

    if cli.check && any_changed {
        bail!("files would be changed by normalization");
    }

    Ok(())
}

fn process_file(
    input_path: &Path,
    output_path: Option<&Path>,
    config: &SortConfig,
    dry_run: bool,
) -> Result<bool> {
    let content = std::fs::read_to_string(input_path)
        .with_context(|| format!("could not read {}", input_path.display()))?;

    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    let output = match ext {
        "kicad_pro" => json_sort::sort_json_file(&content)?,
        "kicad_pcb" | "kicad_sch" | "kicad_sym" | "kicad_mod" | "kicad_dru" => {
            let mut expr = sexpr::parser::parse(&content)
                .with_context(|| format!("failed to parse {}", input_path.display()))?;
            sort_tree(&mut expr, config);
            sexpr::writer::write_to_string(&expr)
        }
        _ => bail!(
            "unsupported file type: .{ext}. Expected .kicad_pcb, .kicad_sch, .kicad_sym, .kicad_mod, .kicad_pro, or .kicad_dru"
        ),
    };

    let changed = output != content;

    if !dry_run && changed {
        let dest = output_path.unwrap_or(input_path);
        std::fs::write(dest, &output)
            .with_context(|| format!("could not write {}", dest.display()))?;
    }

    Ok(changed)
}

fn process_stdin(cli: &Cli, config: &SortConfig) -> Result<()> {
    use std::io::Read;
    let mut content = String::new();
    std::io::stdin().read_to_string(&mut content)?;

    let output = match cli.stdin_type.as_str() {
        "pro" => json_sort::sort_json_file(&content)?,
        _ => {
            let mut expr = sexpr::parser::parse(&content)
                .context("failed to parse stdin")?;
            sort_tree(&mut expr, config);
            sexpr::writer::write_to_string(&expr)
        }
    };

    print!("{output}");
    Ok(())
}
```

- [ ] **Step 2: Verify it compiles and runs**

Run: `cargo build && cargo run -- --help`
Expected: Shows help text with all options

- [ ] **Step 3: Test on fixture files**

Run:
```bash
cargo run -- --dry-run tests/fixtures/minimal.kicad_pcb
cargo run -- --dry-run tests/fixtures/minimal.kicad_sch
cargo run -- --dry-run tests/fixtures/minimal.kicad_sym
cargo run -- --dry-run tests/fixtures/minimal.kicad_pro
```
Expected: Each reports "would change" (since fixtures aren't pre-sorted)

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: CLI entry point with file dispatch and --check/--dry-run modes"
```

---

### Task 8: Integration Tests on Real Files

**Files:**
- Create: `tests/integration_test.rs`

- [ ] **Step 1: Write integration tests**

Create `tests/integration_test.rs`:
```rust
use std::process::Command;

fn cargo_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kicad-unshuffle"))
}

#[test]
fn test_normalize_pcb_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_pcb");
    std::fs::copy("tests/fixtures/minimal.kicad_pcb", &dest).unwrap();

    // First run: normalize
    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first_output = std::fs::read_to_string(&dest).unwrap();

    // Second run: should produce identical output
    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second_output = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first_output, second_output, "normalization must be idempotent");
}

#[test]
fn test_normalize_sch_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_sch");
    std::fs::copy("tests/fixtures/minimal.kicad_sch", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_normalize_pro_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_pro");
    std::fs::copy("tests/fixtures/minimal.kicad_pro", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_check_mode_returns_error_on_unsorted() {
    let status = cargo_bin()
        .arg("--check")
        .arg("tests/fixtures/minimal.kicad_pcb")
        .status()
        .unwrap();
    assert!(!status.success(), "--check should fail on unsorted file");
}

#[test]
fn test_check_mode_returns_success_on_sorted() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_pcb");
    std::fs::copy("tests/fixtures/minimal.kicad_pcb", &dest).unwrap();

    // Normalize first
    cargo_bin().arg(&dest).status().unwrap();

    // Check should pass
    let status = cargo_bin().arg("--check").arg(&dest).status().unwrap();
    assert!(status.success(), "--check should pass on sorted file");
}

#[test]
fn test_stdin_stdout_mode() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kicad-unshuffle"))
        .arg("--stdin")
        .arg("--stdin-type")
        .arg("pcb")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
            child.wait_with_output()
        })
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("kicad_pcb"));
}
```

- [ ] **Step 2: Run integration tests**

Run: `cargo test --test integration_test`
Expected: All 6 tests pass

- [ ] **Step 3: Commit**

```bash
git add tests/integration_test.rs
git commit -m "test: integration tests for CLI normalize, check, and stdin modes"
```

---

### Task 9: Test on Real KiCad Files

This is the validation step — run against the actual Astro-DB project files.

**Files:** No new files

- [ ] **Step 1: Build release binary**

Run: `cargo build --release`
Expected: Compiles successfully

- [ ] **Step 2: Test on the real 32MB PCB**

Run:
```bash
cp /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3/Astro-DB_rev5/Astro-DB_rev5.kicad_pcb /tmp/test-unshuffle.kicad_pcb
time cargo run --release -- /tmp/test-unshuffle.kicad_pcb
```
Expected: Completes without error. Note the time.

- [ ] **Step 3: Verify idempotency on real file**

Run:
```bash
cp /tmp/test-unshuffle.kicad_pcb /tmp/test-first-pass.kicad_pcb
cargo run --release -- /tmp/test-unshuffle.kicad_pcb
diff /tmp/test-first-pass.kicad_pcb /tmp/test-unshuffle.kicad_pcb
```
Expected: `diff` produces no output (files are identical)

- [ ] **Step 4: Test on schematic files**

Run:
```bash
for f in /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3/Astro-DB_rev5/*.kicad_sch; do
    cp "$f" /tmp/test-sch-"$(basename "$f")"
    cargo run --release -- /tmp/test-sch-"$(basename "$f")" && echo "OK: $(basename "$f")" || echo "FAIL: $(basename "$f")"
done
```
Expected: All files normalize without error

- [ ] **Step 5: Test on symbol and footprint libraries**

Run:
```bash
cp /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3/Astro-DB_rev5/astro-db-rev5.1.kicad_sym /tmp/test-lib.kicad_sym
cargo run --release -- /tmp/test-lib.kicad_sym && echo "OK" || echo "FAIL"

cp /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3/Astro-DB_rev5/libraries/footprints/astro-db.pretty/0402.kicad_mod /tmp/test-fp.kicad_mod
cargo run --release -- /tmp/test-fp.kicad_mod && echo "OK" || echo "FAIL"
```
Expected: Both normalize without error

- [ ] **Step 6: Test on .kicad_pro (JSON)**

Run:
```bash
cp /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3/Astro-DB_rev5/Astro-DB_rev5.kicad_pro /tmp/test-pro.kicad_pro
cargo run --release -- /tmp/test-pro.kicad_pro && echo "OK" || echo "FAIL"
```
Expected: Normalizes without error

- [ ] **Step 7: Commit any fixes needed**

If any real files exposed parser bugs, fix them and commit:
```bash
git add -A
git commit -m "fix: parser/writer fixes discovered during real-file testing"
```
