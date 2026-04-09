use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::merge::diff::{diff_trees, Change};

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

    let r1_change = changes.iter().find(|c| c.identity() == "uuid:fp-r1-uuid").unwrap();
    assert!(matches!(r1_change, Change::Modified { .. }), "R1 should be modified (moved)");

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
    assert!(added.iter().any(|c| c.identity() == "uuid:seg-3-ours-uuid"), "new segment should be detected as added");
}

#[test]
fn test_diff_detects_modified_value() {
    let base = std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap();
    let theirs = std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap();
    let base_tree = parse(&base).unwrap();
    let theirs_tree = parse(&theirs).unwrap();
    let changes = diff_trees(&base_tree, &theirs_tree);

    let r2 = changes.iter().find(|c| c.identity() == "uuid:fp-r2-uuid").unwrap();
    assert!(matches!(r2, Change::Modified { .. }));

    let added: Vec<_> = changes.iter().filter(|c| matches!(c, Change::Added { .. })).collect();
    assert!(added.iter().any(|c| c.identity() == "uuid:via-1-theirs-uuid"));
}
