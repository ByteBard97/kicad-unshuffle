use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::sort::keys::*;

#[test]
fn test_extract_coordinate_from_at() {
    let node = parse(r#"(footprint "R" (at 50.0 30.0))"#).unwrap();
    let key = extract_coordinate(&node, 10000);
    assert_eq!(key, vec![KeySegment::Num(50_000_000), KeySegment::Num(30_000_000)]);
}

#[test]
fn test_extract_coordinate_from_start() {
    let node = parse(r#"(segment (start 10.5 20.3) (end 15.0 20.3))"#).unwrap();
    let key = extract_coordinate(&node, 10000);
    assert_eq!(key, vec![KeySegment::Num(10_500_000), KeySegment::Num(20_300_000)]);
}

#[test]
fn test_extract_coordinate_grid_rounding() {
    let node = parse(r#"(footprint "R" (at 10.00004 20.0))"#).unwrap();
    let key = extract_coordinate(&node, 10000);
    assert_eq!(key, vec![KeySegment::Num(10_000_000), KeySegment::Num(20_000_000)]);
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
    let node = parse(r#"(segment (start 10.0 20.0) (end 15.0 20.0) (layer "F.Cu"))"#).unwrap();
    let key = extract_layer_then_coordinate(&node, 10000);
    assert_eq!(key, vec![
        KeySegment::Str("F.Cu".to_string()),
        KeySegment::Num(10_000_000),
        KeySegment::Num(20_000_000),
    ]);
}
