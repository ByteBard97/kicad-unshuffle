use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::sexpr::writer::write_to_string;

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
