use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::sexpr::SExpr;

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
    assert_eq!(result.children().len(), 4);
    let at_node = result.find_child("at").unwrap();
    assert_eq!(at_node.children().len(), 3);
}

#[test]
fn test_parse_minimal_pcb_fixture() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let result = parse(&input).unwrap();
    assert_eq!(result.tag(), Some("kicad_pcb"));
    let footprints: Vec<_> = result.children().iter().filter(|c| c.tag() == Some("footprint")).collect();
    assert_eq!(footprints.len(), 2);
    let segments: Vec<_> = result.children().iter().filter(|c| c.tag() == Some("segment")).collect();
    assert_eq!(segments.len(), 2);
}

#[test]
fn test_parse_escape_in_quoted_string() {
    let input = r#"(property "Value" "5\"x10\"")"#;
    let result = parse(input).unwrap();
    assert_eq!(result.children().len(), 3);
}
