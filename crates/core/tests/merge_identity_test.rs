use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::merge::identity::{extract_identity, extract_label};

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
