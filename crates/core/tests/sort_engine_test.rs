use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::sexpr::writer::write_to_string;
use kicad_unshuffle_core::sort::engine::{sort_tree, SortRule, KeyType};
use std::collections::HashMap;

/// Minimal PCB config for testing
fn test_pcb_config() -> kicad_unshuffle_core::sort::config::SortConfig {
    let mut rules = HashMap::new();

    let pcb_section_order: Vec<String> = [
        "version", "generator", "generator_version", "general", "paper",
        "title_block", "layers", "setup", "property", "net",
        "footprint", "gr_line", "gr_arc", "gr_circle", "gr_rect",
        "gr_poly", "gr_text", "gr_text_box", "dimension",
        "segment", "arc", "via", "zone", "group", "generated",
        "embedded_fonts", "embedded_files",
    ].iter().map(|s| s.to_string()).collect();

    rules.insert("kicad_pcb".to_string(), SortRule::SectionThenKey(pcb_section_order, KeyType::Coordinate));

    kicad_unshuffle_core::sort::config::SortConfig {
        rules,
        grid_nm: 10_000,
    }
}

#[test]
fn test_sort_footprints_by_coordinate() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let mut expr = parse(&input).unwrap();
    let config = test_pcb_config();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);
    let r1_pos = output.find("\"R1\"").unwrap();
    let r2_pos = output.find("\"R2\"").unwrap();
    assert!(r1_pos < r2_pos, "R1 (at 10,20) should appear before R2 (at 50,30) in coordinate sort");
}

#[test]
fn test_sort_nets_by_number() {
    // When using SectionThenKey with Coordinate, nets (which lack coordinates)
    // should still be grouped together in section order
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let mut expr = parse(&input).unwrap();
    let config = test_pcb_config();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);
    let net0_pos = output.find("(net 0").unwrap();
    let net1_pos = output.find("(net 1").unwrap();
    let net2_pos = output.find("(net 2").unwrap();
    assert!(net0_pos < net1_pos);
    assert!(net1_pos < net2_pos);
}

#[test]
fn test_sort_is_idempotent() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let config = test_pcb_config();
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
    let config = test_pcb_config();
    sort_tree(&mut expr, &config);
    let output = write_to_string(&expr);
    let version_pos = output.find("(version").unwrap();
    let layers_pos = output.find("(layers").unwrap();
    let footprint_pos = output.find("(footprint").unwrap();
    let segment_pos = output.find("(segment").unwrap();
    assert!(version_pos < layers_pos);
    assert!(layers_pos < footprint_pos);
    assert!(footprint_pos < segment_pos);
}
