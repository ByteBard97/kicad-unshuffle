use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::merge::resolver::three_way_merge;

#[test]
fn test_merge_no_conflict_different_changes() {
    let base = parse(&std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap()).unwrap();
    let ours = parse(&std::fs::read_to_string("tests/fixtures/merge_ours.kicad_pcb").unwrap()).unwrap();
    let theirs = parse(&std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap()).unwrap();

    let result = three_way_merge(&base, &ours, &theirs);

    assert_eq!(result.conflicts.len(), 0, "should have no conflicts: {:?}", result.conflicts);
    assert!(result.stats.elements_auto_merged > 0);

    let merged_str = kicad_unshuffle_core::sexpr::writer::write_to_string(&result.merged);
    assert!(merged_str.contains("12.0 22.0"), "R1 at ours position");
    assert!(merged_str.contains("\"22K\""), "R2 with theirs value");
    assert!(merged_str.contains("seg-3-ours-uuid"), "ours segment");
    assert!(merged_str.contains("via-1-theirs-uuid"), "theirs via");
}

#[test]
fn test_merge_detects_conflict() {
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
    let base = parse(&std::fs::read_to_string("tests/fixtures/merge_base.kicad_pcb").unwrap()).unwrap();
    let theirs = parse(&std::fs::read_to_string("tests/fixtures/merge_theirs.kicad_pcb").unwrap()).unwrap();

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

    assert!(s.elements_unchanged > 0);
    assert!(s.elements_modified_ours > 0);
    assert!(s.elements_modified_theirs > 0);
    assert!(s.elements_added_ours > 0);
    assert!(s.elements_added_theirs > 0);
    assert_eq!(s.conflicts, 0);
}
