# Plan A: Three-Way Merge Engine — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build an S-expression-aware three-way merge engine that can auto-resolve non-conflicting changes to KiCad files and produce structured conflict reports for the rest — usable as both a library and a git merge driver.

**Architecture:** Parse base/ours/theirs into S-expression trees, match elements across versions by UUID (KiCad's primary identifier), classify each element as unchanged/added/deleted/modified-ours/modified-theirs/conflict, auto-resolve non-conflicts, serialize the merged tree. The merge engine is a pure Rust library with no UI dependency — it's consumed by the CLI and later by the Tauri app.

**Tech Stack:** Rust (existing kicad-unshuffle crate), clap (CLI extension)

---

## File Structure

```
src/
├── merge/
│   ├── mod.rs          # Module declaration + MergeResult type
│   ├── identity.rs     # Extract stable identity (UUID, reference) from S-expression nodes
│   ├── diff.rs         # Two-way tree diff: base→ours, base→theirs
│   ├── resolver.rs     # Three-way merge logic: combine two diffs, detect conflicts
│   └── driver.rs       # Git merge driver entry point (reads %O %A %B, writes merged)
├── main.rs             # Extended CLI with `merge` subcommand
└── lib.rs              # Add `pub mod merge`
tests/
├── fixtures/
│   ├── merge_base.kicad_pcb     # Base version for merge tests
│   ├── merge_ours.kicad_pcb     # "Ours" — footprint moved + trace added
│   ├── merge_theirs.kicad_pcb   # "Theirs" — different footprint modified + trace added
│   ├── merge_conflict.kicad_pcb # "Theirs" — same footprint modified differently
│   ├── merge_base.kicad_sch     # Base schematic
│   ├── merge_ours.kicad_sch     # Ours — symbol value changed
│   └── merge_theirs.kicad_sch   # Theirs — different symbol added
├── merge_identity_test.rs
├── merge_diff_test.rs
├── merge_resolver_test.rs
└── merge_driver_test.rs
```

---

### Task 1: Element Identity Extraction

**Files:**
- Create: `src/merge/mod.rs`
- Create: `src/merge/identity.rs`
- Modify: `src/lib.rs`
- Create: `tests/merge_identity_test.rs`

KiCad assigns UUIDs to most elements. For a three-way merge, we need to match "the same element" across base, ours, and theirs. UUID is the primary key. For elements without UUIDs (like `net` declarations), we fall back to semantic identity (net number, layer name, etc.).

- [ ] **Step 1: Create the merge module with core types**

Create `src/merge/mod.rs`:
```rust
pub mod identity;
pub mod diff;
pub mod resolver;
pub mod driver;

use crate::sexpr::SExpr;

/// The result of a three-way merge.
#[derive(Debug)]
pub struct MergeResult {
    /// The merged S-expression tree (conflicts resolved where possible).
    pub merged: SExpr,
    /// List of conflicts that require human resolution.
    pub conflicts: Vec<Conflict>,
    /// Summary statistics.
    pub stats: MergeStats,
}

/// A single merge conflict — two branches modified the same element differently.
#[derive(Debug, Clone)]
pub struct Conflict {
    /// What kind of element this is (footprint, symbol, segment, zone, etc.)
    pub element_tag: String,
    /// Human-readable label (e.g., "footprint R27", "net GND", "zone F.Cu")
    pub label: String,
    /// The element's identity key (typically UUID).
    pub identity: String,
    /// What kind of conflict this is.
    pub kind: ConflictKind,
    /// The base version of the element (if it existed).
    pub base: Option<SExpr>,
    /// Our version of the element.
    pub ours: Option<SExpr>,
    /// Their version of the element.
    pub theirs: Option<SExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConflictKind {
    /// Both branches modified the same element differently.
    BothModified,
    /// We modified it, they deleted it (or vice versa).
    ModifyDelete,
}

#[derive(Debug, Default)]
pub struct MergeStats {
    pub elements_unchanged: usize,
    pub elements_added_ours: usize,
    pub elements_added_theirs: usize,
    pub elements_deleted_ours: usize,
    pub elements_deleted_theirs: usize,
    pub elements_modified_ours: usize,
    pub elements_modified_theirs: usize,
    pub elements_auto_merged: usize,
    pub conflicts: usize,
}
```

Add to `src/lib.rs`:
```rust
pub mod merge;
```

- [ ] **Step 2: Implement identity extraction**

Create `src/merge/identity.rs`:
```rust
use crate::sexpr::SExpr;

/// Extract a stable identity key from an S-expression node.
/// Returns None for nodes that don't have a meaningful identity
/// (header metadata like version, generator, etc.).
///
/// Identity priority:
/// 1. UUID — most KiCad elements have (uuid "...") as a child
/// 2. Semantic key — for elements without UUIDs (net number, layer name, etc.)
pub fn extract_identity(node: &SExpr) -> Option<String> {
    let tag = node.tag()?;

    // First, try UUID
    if let Some(uuid_node) = node.find_child("uuid") {
        if let Some(uuid_val) = uuid_node.children().get(1).and_then(|c| c.atom_value()) {
            return Some(format!("uuid:{}", uuid_val));
        }
    }

    // Semantic identity for elements that don't have UUIDs
    match tag {
        "net" => {
            // (net 42 "VCC") — identify by net number
            if let Some(num) = node.children().get(1).and_then(|c| c.atom_value()) {
                return Some(format!("net:{}", num));
            }
        }
        "version" | "generator" | "generator_version" | "general" | "paper"
        | "title_block" | "layers" | "setup" | "lib_symbols" | "sheet_instances"
        | "embedded_fonts" | "embedded_files" => {
            // Singleton sections — only one per file, identify by tag
            return Some(format!("singleton:{}", tag));
        }
        _ => {}
    }

    None
}

/// Extract a human-readable label for an element (for conflict reporting).
pub fn extract_label(node: &SExpr) -> String {
    let tag = node.tag().unwrap_or("unknown");

    // Try to get reference designator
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

    // Try to get name from second atom (for nets, layers, etc.)
    if let Some(name) = node.children().get(1).and_then(|c| c.atom_value()) {
        // Truncate long names
        let display = if name.len() > 40 {
            format!("{}...", &name[..37])
        } else {
            name.to_string()
        };
        return format!("{} {}", tag, display);
    }

    // Try UUID as last resort
    if let Some(uuid_node) = node.find_child("uuid") {
        if let Some(uuid) = uuid_node.children().get(1).and_then(|c| c.atom_value()) {
            let short = if uuid.len() > 8 { &uuid[..8] } else { uuid };
            return format!("{} ({}...)", tag, short);
        }
    }

    tag.to_string()
}
```

- [ ] **Step 3: Create test fixtures for merge tests**

Create `tests/fixtures/merge_base.kicad_pcb`:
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
		(uuid "fp-r1-uuid")
		(at 10.0 20.0)
		(property "Reference" "R1"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "10K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(footprint "Package_0402:R_0402"
		(layer "F.Cu")
		(uuid "fp-r2-uuid")
		(at 50.0 30.0)
		(property "Reference" "R2"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "4.7K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(segment
		(start 10.0 20.0)
		(end 15.0 20.0)
		(width 0.2)
		(layer "F.Cu")
		(net 1)
		(uuid "seg-1-uuid")
	)
	(segment
		(start 50.0 30.0)
		(end 55.0 30.0)
		(width 0.2)
		(layer "F.Cu")
		(net 2)
		(uuid "seg-2-uuid")
	)
)
```

Create `tests/fixtures/merge_ours.kicad_pcb` — R1 moved, new segment added:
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
		(uuid "fp-r1-uuid")
		(at 12.0 22.0)
		(property "Reference" "R1"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "10K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(footprint "Package_0402:R_0402"
		(layer "F.Cu")
		(uuid "fp-r2-uuid")
		(at 50.0 30.0)
		(property "Reference" "R2"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "4.7K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(segment
		(start 10.0 20.0)
		(end 15.0 20.0)
		(width 0.2)
		(layer "F.Cu")
		(net 1)
		(uuid "seg-1-uuid")
	)
	(segment
		(start 50.0 30.0)
		(end 55.0 30.0)
		(width 0.2)
		(layer "F.Cu")
		(net 2)
		(uuid "seg-2-uuid")
	)
	(segment
		(start 12.0 22.0)
		(end 17.0 22.0)
		(width 0.2)
		(layer "F.Cu")
		(net 1)
		(uuid "seg-3-ours-uuid")
	)
)
```

Create `tests/fixtures/merge_theirs.kicad_pcb` — R2 value changed, new via added:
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
		(uuid "fp-r1-uuid")
		(at 10.0 20.0)
		(property "Reference" "R1"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "10K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(footprint "Package_0402:R_0402"
		(layer "F.Cu")
		(uuid "fp-r2-uuid")
		(at 50.0 30.0)
		(property "Reference" "R2"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "22K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(segment
		(start 10.0 20.0)
		(end 15.0 20.0)
		(width 0.2)
		(layer "F.Cu")
		(net 1)
		(uuid "seg-1-uuid")
	)
	(segment
		(start 50.0 30.0)
		(end 55.0 30.0)
		(width 0.2)
		(layer "F.Cu")
		(net 2)
		(uuid "seg-2-uuid")
	)
	(via
		(at 55.0 30.0)
		(size 0.6)
		(drill 0.3)
		(layers "F.Cu" "B.Cu")
		(net 2)
		(uuid "via-1-theirs-uuid")
	)
)
```

Create `tests/fixtures/merge_conflict.kicad_pcb` — R2 value changed DIFFERENTLY (conflict):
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
		(uuid "fp-r1-uuid")
		(at 10.0 20.0)
		(property "Reference" "R1"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "10K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(footprint "Package_0402:R_0402"
		(layer "F.Cu")
		(uuid "fp-r2-uuid")
		(at 50.0 30.0)
		(property "Reference" "R2"
			(at 0 -1 0)
			(layer "F.SilkS")
		)
		(property "Value" "100K"
			(at 0 1 0)
			(layer "F.Fab")
		)
	)
	(segment
		(start 10.0 20.0)
		(end 15.0 20.0)
		(width 0.2)
		(layer "F.Cu")
		(net 1)
		(uuid "seg-1-uuid")
	)
	(segment
		(start 50.0 30.0)
		(end 55.0 30.0)
		(width 0.2)
		(layer "F.Cu")
		(net 2)
		(uuid "seg-2-uuid")
	)
)
```

- [ ] **Step 4: Write identity extraction tests**

Create `tests/merge_identity_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::merge::identity::{extract_identity, extract_label};

#[test]
fn test_extract_uuid_identity() {
    let node = parse(r#"(footprint "R_0402" (uuid "abc-123") (at 10 20))"#).unwrap();
    assert_eq!(extract_identity(&node), Some("uuid:abc-123".to_string()));
}

#[test]
fn test_extract_net_identity() {
    let node = parse(r#"(net 42 "VCC")"#).unwrap();
    assert_eq!(extract_identity(&node), Some("net:42".to_string()));
}

#[test]
fn test_extract_singleton_identity() {
    let node = parse(r#"(version 20241229)"#).unwrap();
    assert_eq!(extract_identity(&node), Some("singleton:version".to_string()));
}

#[test]
fn test_extract_no_identity() {
    // A bare atom has no identity
    let node = parse(r#"(unknown_tag)"#).unwrap();
    assert_eq!(extract_identity(&node), None);
}

#[test]
fn test_extract_label_with_reference() {
    let node = parse(r#"(footprint "R_0402" (property "Reference" "R27" (at 0 0)))"#).unwrap();
    assert_eq!(extract_label(&node), "footprint R27");
}

#[test]
fn test_extract_label_net() {
    let node = parse(r#"(net 42 "VCC")"#).unwrap();
    assert_eq!(extract_label(&node), "net 42");
}

#[test]
fn test_extract_label_with_uuid_fallback() {
    let node = parse(r#"(segment (start 10 20) (uuid "abcdef12-3456"))"#).unwrap();
    assert_eq!(extract_label(&node), "segment (abcdef12...)");
}
```

- [ ] **Step 5: Run tests**

Run: `cargo test --test merge_identity_test`
Expected: All 7 tests pass

- [ ] **Step 6: Commit**

```bash
git add src/merge/ src/lib.rs tests/merge_identity_test.rs tests/fixtures/merge_*.kicad_pcb
git commit -m "feat: merge module with identity extraction and merge test fixtures"
```

---

### Task 2: Two-Way Tree Diff

**Files:**
- Create: `src/merge/diff.rs`
- Create: `tests/merge_diff_test.rs`

The diff algorithm compares two trees (base vs. modified) and produces a list of changes. It works at the top-level children of the root node — matching elements by identity and comparing their full subtrees.

- [ ] **Step 1: Implement two-way diff**

Create `src/merge/diff.rs`:
```rust
use crate::sexpr::SExpr;
use crate::merge::identity::extract_identity;
use std::collections::HashMap;

/// A change detected between two versions of a tree.
#[derive(Debug, Clone)]
pub enum Change {
    /// Element exists in both versions, unchanged.
    Unchanged { identity: String, node: SExpr },
    /// Element was added (exists in modified, not in base).
    Added { identity: String, node: SExpr },
    /// Element was deleted (exists in base, not in modified).
    Deleted { identity: String, node: SExpr },
    /// Element exists in both but was modified.
    Modified {
        identity: String,
        base_node: SExpr,
        modified_node: SExpr,
    },
}

impl Change {
    pub fn identity(&self) -> &str {
        match self {
            Change::Unchanged { identity, .. }
            | Change::Added { identity, .. }
            | Change::Deleted { identity, .. }
            | Change::Modified { identity, .. } => identity,
        }
    }
}

/// Diff the top-level children of two S-expression trees.
/// Both `base` and `modified` should be the root List node of a KiCad file.
///
/// Elements are matched by identity (UUID or semantic key).
/// Elements without identities (bare atoms, unknown tags) are compared positionally.
pub fn diff_trees(base: &SExpr, modified: &SExpr) -> Vec<Change> {
    let base_children = base.children();
    let mod_children = modified.children();

    // Skip the tag (first child) — we only diff the content children
    let base_elems: Vec<&SExpr> = base_children.iter().skip(1).collect();
    let mod_elems: Vec<&SExpr> = mod_children.iter().skip(1).collect();

    // Index base elements by identity
    let mut base_by_id: HashMap<String, Vec<&SExpr>> = HashMap::new();
    let mut base_no_id: Vec<&SExpr> = Vec::new();
    for elem in &base_elems {
        if let Some(id) = extract_identity(elem) {
            base_by_id.entry(id).or_default().push(elem);
        } else {
            base_no_id.push(elem);
        }
    }

    // Index modified elements by identity
    let mut mod_by_id: HashMap<String, Vec<&SExpr>> = HashMap::new();
    let mut mod_no_id: Vec<&SExpr> = Vec::new();
    for elem in &mod_elems {
        if let Some(id) = extract_identity(elem) {
            mod_by_id.entry(id).or_default().push(elem);
        } else {
            mod_no_id.push(elem);
        }
    }

    let mut changes = Vec::new();

    // Compare identified elements
    let all_ids: Vec<String> = {
        let mut ids: Vec<String> = base_by_id.keys().chain(mod_by_id.keys()).cloned().collect();
        ids.sort();
        ids.dedup();
        ids
    };

    for id in &all_ids {
        let base_nodes = base_by_id.get(id);
        let mod_nodes = mod_by_id.get(id);

        match (base_nodes, mod_nodes) {
            (Some(bn), Some(mn)) => {
                // Element exists in both — compare first instance
                let b = bn[0];
                let m = mn[0];
                if b == m {
                    changes.push(Change::Unchanged {
                        identity: id.clone(),
                        node: b.clone(),
                    });
                } else {
                    changes.push(Change::Modified {
                        identity: id.clone(),
                        base_node: b.clone(),
                        modified_node: m.clone(),
                    });
                }
            }
            (Some(bn), None) => {
                changes.push(Change::Deleted {
                    identity: id.clone(),
                    node: bn[0].clone(),
                });
            }
            (None, Some(mn)) => {
                changes.push(Change::Added {
                    identity: id.clone(),
                    node: mn[0].clone(),
                });
            }
            (None, None) => unreachable!(),
        }
    }

    // Handle elements without identity — treat as positional
    // These are typically not important for merging (bare tags, etc.)
    // For now, take the modified version's unidentified elements
    for elem in &mod_no_id {
        let found_in_base = base_no_id.iter().any(|b| *b == *elem);
        if !found_in_base {
            changes.push(Change::Added {
                identity: format!("positional:{}", elem.tag().unwrap_or("?")),
                node: (*elem).clone(),
            });
        }
    }

    changes
}
```

- [ ] **Step 2: Write diff tests**

Create `tests/merge_diff_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::merge::diff::{diff_trees, Change};

#[test]
fn test_diff_no_changes() {
    let base = std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap();
    let base_tree = parse(&base).unwrap();
    let changes = diff_trees(&base_tree, &base_tree);

    let modified_count = changes.iter().filter(|c| !matches!(c, Change::Unchanged { .. })).count();
    assert_eq!(modified_count, 0, "diffing identical trees should produce no changes");
}

#[test]
fn test_diff_detects_moved_footprint() {
    let base = std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap();
    let ours = std::fs::read_to_string("tests/fixtures/merge_ours.kicad_pcb").unwrap();
    let base_tree = parse(&base).unwrap();
    let ours_tree = parse(&ours).unwrap();

    let changes = diff_trees(&base_tree, &ours_tree);

    // R1 (fp-r1-uuid) was moved
    let r1_change = changes.iter().find(|c| c.identity() == "uuid:fp-r1-uuid").unwrap();
    assert!(matches!(r1_change, Change::Modified { .. }), "R1 should be modified (moved)");

    // R2 (fp-r2-uuid) unchanged
    let r2_change = changes.iter().find(|c| c.identity() == "uuid:fp-r2-uuid").unwrap();
    assert!(matches!(r2_change, Change::Unchanged { .. }), "R2 should be unchanged");
}

#[test]
fn test_diff_detects_added_segment() {
    let base = std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap();
    let ours = std::fs::read_to_string("tests/fixtures/merge_ours.kicad_pcb").unwrap();
    let base_tree = parse(&base).unwrap();
    let ours_tree = parse(&ours).unwrap();

    let changes = diff_trees(&base_tree, &ours_tree);

    let added: Vec<_> = changes.iter().filter(|c| matches!(c, Change::Added { .. })).collect();
    assert!(
        added.iter().any(|c| c.identity() == "uuid:seg-3-ours-uuid"),
        "new segment should be detected as added"
    );
}

#[test]
fn test_diff_detects_modified_value() {
    let base = std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap();
    let theirs = std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap();
    let base_tree = parse(&base).unwrap();
    let theirs_tree = parse(&theirs).unwrap();

    let changes = diff_trees(&base_tree, &theirs_tree);

    // R2 value changed from 4.7K to 22K
    let r2 = changes.iter().find(|c| c.identity() == "uuid:fp-r2-uuid").unwrap();
    assert!(matches!(r2, Change::Modified { .. }));

    // Via added
    let added: Vec<_> = changes.iter().filter(|c| matches!(c, Change::Added { .. })).collect();
    assert!(added.iter().any(|c| c.identity() == "uuid:via-1-theirs-uuid"));
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test --test merge_diff_test`
Expected: All 4 tests pass

- [ ] **Step 4: Commit**

```bash
git add src/merge/diff.rs tests/merge_diff_test.rs
git commit -m "feat: two-way S-expression tree diff with UUID-based element matching"
```

---

### Task 3: Three-Way Merge Resolver

**Files:**
- Create: `src/merge/resolver.rs`
- Create: `tests/merge_resolver_test.rs`

The resolver takes two diffs (base→ours, base→theirs) and produces a merged tree. It auto-resolves non-conflicting changes and flags conflicts.

- [ ] **Step 1: Implement the resolver**

Create `src/merge/resolver.rs`:
```rust
use crate::sexpr::SExpr;
use crate::merge::{Conflict, ConflictKind, MergeResult, MergeStats};
use crate::merge::diff::{diff_trees, Change};
use crate::merge::identity::{extract_identity, extract_label};
use std::collections::HashMap;

/// Perform a three-way merge of KiCad S-expression files.
///
/// `base` is the common ancestor, `ours` is our version, `theirs` is their version.
/// Returns a MergeResult with the merged tree, any unresolved conflicts, and statistics.
pub fn three_way_merge(base: &SExpr, ours: &SExpr, theirs: &SExpr) -> MergeResult {
    let diff_ours = diff_trees(base, ours);
    let diff_theirs = diff_trees(base, theirs);

    // Index both diffs by identity
    let ours_by_id: HashMap<String, &Change> = diff_ours.iter()
        .map(|c| (c.identity().to_string(), c))
        .collect();
    let theirs_by_id: HashMap<String, &Change> = diff_theirs.iter()
        .map(|c| (c.identity().to_string(), c))
        .collect();

    // Collect all identities
    let mut all_ids: Vec<String> = ours_by_id.keys()
        .chain(theirs_by_id.keys())
        .cloned()
        .collect();
    all_ids.sort();
    all_ids.dedup();

    let mut merged_children: Vec<SExpr> = Vec::new();
    let mut conflicts: Vec<Conflict> = Vec::new();
    let mut stats = MergeStats::default();

    // Keep the tag from ours (should be the same in all three)
    if let Some(tag) = ours.children().first() {
        merged_children.push(tag.clone());
    }

    for id in &all_ids {
        let our_change = ours_by_id.get(id);
        let their_change = theirs_by_id.get(id);

        match (our_change, their_change) {
            // Both unchanged — keep as-is
            (Some(Change::Unchanged { node, .. }), Some(Change::Unchanged { .. })) => {
                merged_children.push(node.clone());
                stats.elements_unchanged += 1;
            }

            // Only we changed (they unchanged or not present) — take ours
            (Some(Change::Modified { modified_node, .. }), Some(Change::Unchanged { .. }))
            | (Some(Change::Modified { modified_node, .. }), None) => {
                merged_children.push(modified_node.clone());
                stats.elements_modified_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only they changed (we unchanged or not present) — take theirs
            (Some(Change::Unchanged { .. }), Some(Change::Modified { modified_node, .. }))
            | (None, Some(Change::Modified { modified_node, .. })) => {
                merged_children.push(modified_node.clone());
                stats.elements_modified_theirs += 1;
                stats.elements_auto_merged += 1;
            }

            // Only we added — take ours
            (Some(Change::Added { node, .. }), None) => {
                merged_children.push(node.clone());
                stats.elements_added_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only they added — take theirs
            (None, Some(Change::Added { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_added_theirs += 1;
                stats.elements_auto_merged += 1;
            }

            // Both added the same element — take ours (arbitrary but deterministic)
            (Some(Change::Added { node, .. }), Some(Change::Added { .. })) => {
                merged_children.push(node.clone());
                stats.elements_added_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only we deleted — omit
            (Some(Change::Deleted { .. }), Some(Change::Unchanged { .. }))
            | (Some(Change::Deleted { .. }), None) => {
                stats.elements_deleted_ours += 1;
                stats.elements_auto_merged += 1;
            }

            // Only they deleted — omit
            (Some(Change::Unchanged { .. }), Some(Change::Deleted { .. }))
            | (None, Some(Change::Deleted { .. })) => {
                stats.elements_deleted_theirs += 1;
                stats.elements_auto_merged += 1;
            }

            // Both deleted — omit
            (Some(Change::Deleted { .. }), Some(Change::Deleted { .. })) => {
                stats.elements_deleted_ours += 1;
            }

            // CONFLICT: both modified differently
            (Some(Change::Modified { base_node, modified_node: our_node, .. }),
             Some(Change::Modified { modified_node: their_node, .. })) => {
                if our_node == their_node {
                    // Both made the same change — no conflict
                    merged_children.push(our_node.clone());
                    stats.elements_auto_merged += 1;
                } else {
                    // Real conflict — take ours for now, record conflict
                    merged_children.push(our_node.clone());
                    let label = extract_label(our_node);
                    conflicts.push(Conflict {
                        element_tag: our_node.tag().unwrap_or("unknown").to_string(),
                        label,
                        identity: id.clone(),
                        kind: ConflictKind::BothModified,
                        base: Some(base_node.clone()),
                        ours: Some(our_node.clone()),
                        theirs: Some(their_node.clone()),
                    });
                    stats.conflicts += 1;
                }
            }

            // CONFLICT: we modified, they deleted (or vice versa)
            (Some(Change::Modified { base_node, modified_node, .. }),
             Some(Change::Deleted { .. })) => {
                let label = extract_label(modified_node);
                merged_children.push(modified_node.clone());
                conflicts.push(Conflict {
                    element_tag: modified_node.tag().unwrap_or("unknown").to_string(),
                    label,
                    identity: id.clone(),
                    kind: ConflictKind::ModifyDelete,
                    base: Some(base_node.clone()),
                    ours: Some(modified_node.clone()),
                    theirs: None,
                });
                stats.conflicts += 1;
            }

            (Some(Change::Deleted { node: base_node, .. }),
             Some(Change::Modified { modified_node, .. })) => {
                let label = extract_label(modified_node);
                merged_children.push(modified_node.clone());
                conflicts.push(Conflict {
                    element_tag: modified_node.tag().unwrap_or("unknown").to_string(),
                    label,
                    identity: id.clone(),
                    kind: ConflictKind::ModifyDelete,
                    base: Some(base_node.clone()),
                    ours: None,
                    theirs: Some(modified_node.clone()),
                });
                stats.conflicts += 1;
            }

            // Unchanged only on one side, not seen on other — keep it
            (Some(Change::Unchanged { node, .. }), None)
            | (None, Some(Change::Unchanged { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_unchanged += 1;
            }

            // Added on one side, deleted on other — shouldn't happen (added means not in base)
            (Some(Change::Added { node, .. }), Some(Change::Deleted { .. }))
            | (Some(Change::Deleted { .. }), Some(Change::Added { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_auto_merged += 1;
            }

            (Some(Change::Added { node, .. }), Some(Change::Unchanged { .. }))
            | (Some(Change::Added { node, .. }), Some(Change::Modified { .. })) => {
                merged_children.push(node.clone());
                stats.elements_added_ours += 1;
            }

            (Some(Change::Unchanged { .. }), Some(Change::Added { node, .. }))
            | (Some(Change::Modified { .. }), Some(Change::Added { node, .. })) => {
                merged_children.push(node.clone());
                stats.elements_added_theirs += 1;
            }

            (None, None) => unreachable!(),
        }
    }

    let merged = SExpr::List(merged_children);

    MergeResult {
        merged,
        conflicts,
        stats,
    }
}
```

- [ ] **Step 2: Write resolver tests**

Create `tests/merge_resolver_test.rs`:
```rust
use kicad_unshuffle::sexpr::parser::parse;
use kicad_unshuffle::merge::resolver::three_way_merge;

#[test]
fn test_merge_no_conflict_different_changes() {
    // Ours: moved R1 + added segment. Theirs: changed R2 value + added via.
    // These don't overlap — should auto-merge cleanly.
    let base = parse(&std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap()).unwrap();
    let ours = parse(&std::fs::read_to_string("tests/fixtures/merge_ours.kicad_pcb").unwrap()).unwrap();
    let theirs = parse(&std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap()).unwrap();

    let result = three_way_merge(&base, &ours, &theirs);

    assert_eq!(result.conflicts.len(), 0, "should have no conflicts: {:?}", result.conflicts);
    assert!(result.stats.elements_auto_merged > 0, "should have auto-merged some elements");

    // Merged should contain R1 at new position (from ours)
    let merged_str = kicad_unshuffle::sexpr::writer::write_to_string(&result.merged);
    assert!(merged_str.contains("12.0 22.0"), "merged should have R1 at ours position");
    // Merged should contain R2 with new value (from theirs)
    assert!(merged_str.contains("\"22K\""), "merged should have R2 with theirs value");
    // Merged should contain new segment from ours
    assert!(merged_str.contains("seg-3-ours-uuid"), "merged should have ours' new segment");
    // Merged should contain new via from theirs
    assert!(merged_str.contains("via-1-theirs-uuid"), "merged should have theirs' new via");
}

#[test]
fn test_merge_detects_conflict() {
    // Ours: moved R1, R2 unchanged. Conflict file: R2 changed to 100K.
    // Base R2 = 4.7K. We need to make "ours" also change R2 to trigger a conflict.
    // Use merge_theirs (R2=22K) as ours, merge_conflict (R2=100K) as theirs.
    let base = parse(&std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap()).unwrap();
    let ours = parse(&std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap()).unwrap();
    let theirs = parse(&std::fs::read_to_string("tests/fixtures/merge_conflict.kicad_pcb").unwrap()).unwrap();

    let result = three_way_merge(&base, &ours, &theirs);

    assert_eq!(result.conflicts.len(), 1, "should have exactly one conflict");
    let conflict = &result.conflicts[0];
    assert_eq!(conflict.identity, "uuid:fp-r2-uuid");
    assert_eq!(conflict.element_tag, "footprint");
    assert!(conflict.label.contains("R2"));
}

#[test]
fn test_merge_identical_changes_no_conflict() {
    // Both branches make the same change — should not be a conflict.
    let base = parse(&std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap()).unwrap();
    let theirs = parse(&std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap()).unwrap();

    // Merge theirs with itself — both sides made identical changes
    let result = three_way_merge(&base, &theirs, &theirs);

    assert_eq!(result.conflicts.len(), 0, "identical changes should not conflict");
}

#[test]
fn test_merge_stats_populated() {
    let base = parse(&std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap()).unwrap();
    let ours = parse(&std::fs::read_to_string("tests/fixtures/merge_ours.kicad_pcb").unwrap()).unwrap();
    let theirs = parse(&std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap()).unwrap();

    let result = three_way_merge(&base, &ours, &theirs);
    let s = &result.stats;

    assert!(s.elements_unchanged > 0, "should have unchanged elements");
    assert!(s.elements_modified_ours > 0, "ours modified R1");
    assert!(s.elements_modified_theirs > 0, "theirs modified R2");
    assert!(s.elements_added_ours > 0, "ours added a segment");
    assert!(s.elements_added_theirs > 0, "theirs added a via");
    assert_eq!(s.conflicts, 0);
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test --test merge_resolver_test`
Expected: All 4 tests pass

- [ ] **Step 4: Commit**

```bash
git add src/merge/resolver.rs tests/merge_resolver_test.rs
git commit -m "feat: three-way merge resolver with auto-resolution and conflict detection"
```

---

### Task 4: Git Merge Driver and CLI Subcommand

**Files:**
- Create: `src/merge/driver.rs`
- Modify: `src/main.rs`
- Create: `tests/merge_driver_test.rs`

The merge driver is invoked by git when it encounters a conflict in a KiCad file. It reads the three versions, runs the merge, writes the result, and exits 0 (clean) or 1 (conflicts remain).

- [ ] **Step 1: Implement the merge driver**

Create `src/merge/driver.rs`:
```rust
use crate::sexpr::parser::parse;
use crate::sexpr::writer::write_to_string;
use crate::merge::resolver::three_way_merge;
use crate::sort::config::SortConfig;
use crate::sort::engine::sort_tree;
use anyhow::{Context, Result};
use std::path::Path;

/// Run a three-way merge on KiCad files.
/// Returns (merged_content, conflicts_count).
pub fn merge_files(
    base_path: &Path,
    ours_path: &Path,
    theirs_path: &Path,
) -> Result<(String, usize)> {
    let base_content = std::fs::read_to_string(base_path)
        .with_context(|| format!("reading base: {}", base_path.display()))?;
    let ours_content = std::fs::read_to_string(ours_path)
        .with_context(|| format!("reading ours: {}", ours_path.display()))?;
    let theirs_content = std::fs::read_to_string(theirs_path)
        .with_context(|| format!("reading theirs: {}", theirs_path.display()))?;

    let base = parse(&base_content).context("parsing base")?;
    let ours = parse(&ours_content).context("parsing ours")?;
    let theirs = parse(&theirs_content).context("parsing theirs")?;

    let result = three_way_merge(&base, &ours, &theirs);

    // Normalize the merged result
    let config = SortConfig::default_all();
    let mut merged = result.merged;
    sort_tree(&mut merged, &config);

    let output = write_to_string(&merged);

    // Print summary to stderr
    let s = &result.stats;
    eprintln!("kicad-unshuffle merge: {} unchanged, {} auto-merged, {} conflicts",
        s.elements_unchanged, s.elements_auto_merged, s.conflicts);

    if !result.conflicts.is_empty() {
        eprintln!("Conflicts:");
        for c in &result.conflicts {
            eprintln!("  - {} ({}): {:?}", c.label, c.identity, c.kind);
        }
    }

    Ok((output, result.conflicts.len()))
}

/// Git merge driver entry point.
/// Called by git with: kicad-unshuffle merge-driver %O %A %B
/// Writes merged result to %A (ours), exits 0 if clean, 1 if conflicts.
pub fn git_merge_driver(
    base_path: &Path,
    ours_path: &Path,
    theirs_path: &Path,
) -> Result<bool> {
    let (output, conflict_count) = merge_files(base_path, ours_path, theirs_path)?;

    // Git merge driver convention: write result to %A (ours)
    std::fs::write(ours_path, &output)
        .with_context(|| format!("writing merged result to {}", ours_path.display()))?;

    Ok(conflict_count == 0)
}
```

- [ ] **Step 2: Add merge subcommand to CLI**

Modify `src/main.rs` — add a `merge` subcommand to the existing CLI. Add these to the existing `Cli` struct and `main` function:

Add to the `Cli` enum (convert from struct to enum with subcommands):

The simplest approach is to add `merge` as a separate mode. Add this to the existing `main.rs` — the `merge` subcommand:

```rust
// Add to the existing Cli struct's derives and add subcommands:
#[derive(Parser)]
#[command(
    name = "kicad-unshuffle",
    about = "Canonical ordering for KiCad files — make diffs readable and merges possible"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    // ... existing fields stay as-is for the default normalize behavior ...
}

#[derive(Subcommand)]
enum Commands {
    /// Three-way merge of KiCad files
    Merge {
        /// Base (common ancestor) file
        base: PathBuf,
        /// Ours (current branch) file
        ours: PathBuf,
        /// Theirs (incoming branch) file
        theirs: PathBuf,
        /// Output file (default: overwrite ours)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Git merge driver (called by git)
    MergeDriver {
        /// Base file (%O)
        base: PathBuf,
        /// Ours file (%A)
        ours: PathBuf,
        /// Theirs file (%B)
        theirs: PathBuf,
    },
}
```

Add to `main()`:
```rust
if let Some(command) = cli.command {
    return match command {
        Commands::Merge { base, ours, theirs, output } => {
            let (content, conflicts) = merge::driver::merge_files(&base, &ours, &theirs)?;
            let dest = output.unwrap_or(ours);
            std::fs::write(&dest, &content)?;
            if conflicts > 0 {
                eprintln!("{} conflicts remain — resolve manually or use merge GUI", conflicts);
                std::process::exit(1);
            }
            Ok(())
        }
        Commands::MergeDriver { base, ours, theirs } => {
            let clean = merge::driver::git_merge_driver(&base, &ours, &theirs)?;
            if !clean {
                std::process::exit(1);
            }
            Ok(())
        }
    };
}
// ... existing normalize behavior continues below ...
```

- [ ] **Step 3: Write driver integration test**

Create `tests/merge_driver_test.rs`:
```rust
use std::process::Command;

fn cargo_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kicad-unshuffle"))
}

#[test]
fn test_merge_subcommand_clean() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("base.kicad_pcb");
    let ours = dir.path().join("ours.kicad_pcb");
    let theirs = dir.path().join("theirs.kicad_pcb");
    let output = dir.path().join("merged.kicad_pcb");

    std::fs::copy("tests/fixtures/merge_base.kicad_pcb", &base).unwrap();
    std::fs::copy("tests/fixtures/merge_ours.kicad_pcb", &ours).unwrap();
    std::fs::copy("tests/fixtures/merge_theirs.kicad_pcb", &theirs).unwrap();

    let status = cargo_bin()
        .arg("merge")
        .arg(&base)
        .arg(&ours)
        .arg(&theirs)
        .arg("--output")
        .arg(&output)
        .status()
        .unwrap();

    assert!(status.success(), "clean merge should exit 0");
    let merged = std::fs::read_to_string(&output).unwrap();
    assert!(merged.contains("12.0 22.0"), "R1 should be at ours position");
    assert!(merged.contains("\"22K\""), "R2 should have theirs value");
    assert!(merged.contains("seg-3-ours-uuid"), "ours segment present");
    assert!(merged.contains("via-1-theirs-uuid"), "theirs via present");
}

#[test]
fn test_merge_subcommand_with_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("base.kicad_pcb");
    let ours = dir.path().join("ours.kicad_pcb");
    let theirs = dir.path().join("theirs.kicad_pcb");
    let output = dir.path().join("merged.kicad_pcb");

    std::fs::copy("tests/fixtures/merge_base.kicad_pcb", &base).unwrap();
    // Both change R2 differently
    std::fs::copy("tests/fixtures/merge_theirs.kicad_pcb", &ours).unwrap();
    std::fs::copy("tests/fixtures/merge_conflict.kicad_pcb", &theirs).unwrap();

    let status = cargo_bin()
        .arg("merge")
        .arg(&base)
        .arg(&ours)
        .arg(&theirs)
        .arg("--output")
        .arg(&output)
        .status()
        .unwrap();

    assert!(!status.success(), "conflicting merge should exit 1");
    // Output file should still be written (with ours version for conflicts)
    assert!(output.exists(), "merged file should still be written");
}

#[test]
fn test_merge_driver_subcommand() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("base.kicad_pcb");
    let ours = dir.path().join("ours.kicad_pcb");
    let theirs = dir.path().join("theirs.kicad_pcb");

    std::fs::copy("tests/fixtures/merge_base.kicad_pcb", &base).unwrap();
    std::fs::copy("tests/fixtures/merge_ours.kicad_pcb", &ours).unwrap();
    std::fs::copy("tests/fixtures/merge_theirs.kicad_pcb", &theirs).unwrap();

    let status = cargo_bin()
        .arg("merge-driver")
        .arg(&base)
        .arg(&ours)
        .arg(&theirs)
        .status()
        .unwrap();

    assert!(status.success(), "clean merge driver should exit 0");
    // Ours file should be overwritten with merged result
    let result = std::fs::read_to_string(&ours).unwrap();
    assert!(result.contains("via-1-theirs-uuid"), "ours file should contain merged content");
}
```

- [ ] **Step 4: Run all tests**

Run: `cargo test`
Expected: All tests pass (existing + new merge tests)

- [ ] **Step 5: Commit**

```bash
git add src/merge/driver.rs src/main.rs tests/merge_driver_test.rs
git commit -m "feat: merge CLI subcommand and git merge driver"
```

---

### Task 5: Test on Real KiCad Files

**Files:** No new files

- [ ] **Step 1: Build release binary**

Run: `cargo build --release`

- [ ] **Step 2: Test merge on the actual Astro-DB repo divergence**

Run:
```bash
# Extract the base, ours, and theirs PCBs from the real repo
cd /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3
git show 82bfde9:Astro-DB_rev5/Astro-DB_rev5.kicad_pcb > /tmp/merge-real-base.kicad_pcb
git show 521fff3:Astro-DB_rev5/Astro-DB_rev5.kicad_pcb > /tmp/merge-real-ours.kicad_pcb
git show 9c0c357:Astro-DB_rev5/Astro-DB_rev5.kicad_pcb > /tmp/merge-real-theirs.kicad_pcb

# Run the merge
time kicad-unshuffle merge \
  /tmp/merge-real-base.kicad_pcb \
  /tmp/merge-real-ours.kicad_pcb \
  /tmp/merge-real-theirs.kicad_pcb \
  --output /tmp/merge-real-result.kicad_pcb
```

Expected: Completes in a few seconds. Reports auto-merged count and any conflicts.

- [ ] **Step 3: Verify merged file opens in KiCad**

Run:
```bash
kicad-cli pcb export svg --output /tmp/merge-result-test.svg --layers "F.Cu" /tmp/merge-real-result.kicad_pcb
```

Expected: SVG exports successfully — KiCad can parse the merged file.

- [ ] **Step 4: Commit any fixes**

```bash
git add -A
git commit -m "fix: merge engine fixes from real-file testing"
```
