# kicad-unshuffle Phase 1 Design

## Problem

KiCad uses non-deterministic comparators (pointer-address fallback) when serializing
`.kicad_pcb`, `.kicad_sch`, `.kicad_sym`, `.kicad_mod`, `.kicad_pro`, and `.kicad_dru` files.
This causes element order to shuffle on every save, making git diffs unreadable and merges
nearly impossible for teams collaborating on hardware designs.

## Solution

A Rust CLI tool that parses KiCad S-expression files into a generic tree, sorts elements
using configurable deterministic rules, and writes them back with perfect round-trip fidelity.
The sorting strategy is configurable so users can experiment with different orderings to find
what produces the best diffs and most merge-friendly file layout.

## Architecture

### Layer 1: S-Expression Parser

A generic, lossless S-expression parser that handles KiCad's dialect:
- Atoms: unquoted strings, quoted strings (with escape sequences), numbers
- Lists: parenthesized groups where the first atom is the "tag" (e.g., `footprint`, `segment`)
- Preserves all whitespace-insignificant content but normalizes formatting on output
- Must handle KiCad's 32MB+ PCB files efficiently

The parser produces a tree of `SExpr` nodes:
```
enum SExpr {
    Atom(String),
    List(Vec<SExpr>),
}
```

### Layer 2: Sort Engine

The sort engine walks the tree and reorders children of each `List` node according to
rules keyed on the list's tag (first atom).

Sort rules are defined in a configuration file (TOML) that maps tag names to sort strategies:

```toml
[sort_rules.kicad_pcb]
# Top-level PCB: sort children by element type order, then by type-specific keys
section_order = ["version", "generator", "general", "paper", "layers", "setup",
                 "net", "footprint", "gr_line", "gr_arc", "gr_circle", "gr_rect",
                 "gr_text", "segment", "arc", "via", "zone", "group", "generated"]

[sort_rules.footprint]
# Footprints within PCB: sort by coordinate (merge-friendly)
key = "coordinate"
# Alternative: key = "reference" for refdes-based sorting

[sort_rules.segment]
key = "layer_then_coordinate"

[sort_rules.symbol]
# Schematic symbols: sort by reference designator
key = "reference"

[sort_rules.wire]
key = "coordinate"
```

Built-in sort key extractors:
- **coordinate**: Extract `(at X Y)` or `(start X Y)`, round to configurable grid (default 0.01mm), sort X then Y
- **reference**: Extract reference designator from properties, alphanumeric sort (R1 < R2 < R10)
- **layer_then_coordinate**: Sort by layer name, then by coordinate within layer
- **name**: Sort by the second atom in the list (e.g., net name, sheet name)
- **numeric**: Sort by a numeric field (e.g., net number)
- **raw**: Sort by the raw text representation (fallback for unknown types)

### Layer 3: Writer

Serializes the sorted tree back to KiCad S-expression format:
- Deterministic formatting (consistent indentation, line breaks)
- Must produce output that KiCad opens without error
- Idempotent: running twice produces byte-identical output

### CLI Interface

```
kicad-unshuffle [OPTIONS] <FILE>...

Arguments:
  <FILE>...  KiCad files to normalize (.kicad_pcb, .kicad_sch, etc.)

Options:
  -c, --config <PATH>    Sort configuration file (TOML)
  -o, --output <PATH>    Output file (default: in-place)
  --check                Exit with error if file would change (for CI)
  --dry-run              Print what would change without modifying
  --stdin --stdout       Read from stdin, write to stdout (for git filter-repo)
```

## Configurable Sort Strategies (Presets)

The tool ships with built-in presets:

### `merge-friendly` (default for PCB)
Optimized for team collaboration. Sorts by coordinates so geographically separated
work produces non-overlapping diffs. Two engineers working on different board regions
can merge cleanly.

### `readable` (default for schematics)
Sorts symbols by reference designator, wires/labels by coordinate. Optimized for
human-readable diffs where you can see "C47 was modified" at a glance.

### `kicad-native`
Replicates KiCad's intended sort order (type → layer → UUID) but replaces the
non-deterministic pointer fallback with a deterministic tiebreaker (content hash).
Closest to what KiCad would produce if the bug were fixed.

## File Type Coverage

| File Type | Extension | Sort Strategy |
|-----------|-----------|---------------|
| PCB layout | `.kicad_pcb` | merge-friendly (coordinate) |
| Schematic | `.kicad_sch` | readable (refdes) |
| Symbol library | `.kicad_sym` | name-based |
| Footprint library | `.kicad_mod` | name-based |
| Project file | `.kicad_pro` | section order |
| Design rules | `.kicad_dru` | section order |

## Validation Plan

1. Run on the kicad-astro-daughterboard5.1-geoff3 repo's current files
2. Verify KiCad opens all output files without error
3. Verify idempotency (second run = byte-identical)
4. Replay the repo's commit history into a fresh repo with normalization before each commit
5. Compare diff quality and repo size between original and normalized histories
6. Create synthetic branch divergence and test merge behavior

## Non-Goals (Phase 1)

- Git hook integration (Phase 1.5)
- Code generator from KiCad C++ source (Phase 2)
- Typed parser with full schema awareness (Phase 2)
- Semantic merge driver (Phase 3)
- Visual diff tooling (out of scope — existing tools handle this)
