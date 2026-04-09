use kicad_unshuffle_core::repo::KicadRepo;
use std::path::Path;

// These tests run against the kicad-unshuffle repo itself (which is a git repo).
// They test basic repo operations without needing external test repos.

#[test]
fn test_open_repo() {
    let repo = KicadRepo::open(Path::new("."));
    assert!(repo.is_ok(), "should open the current repo");
}

#[test]
fn test_list_branches() {
    let repo = KicadRepo::open(Path::new(".")).unwrap();
    let branches = repo.branches().unwrap();
    assert!(branches.contains(&"master".to_string()), "should have master branch");
}

#[test]
fn test_resolve_rev() {
    let repo = KicadRepo::open(Path::new(".")).unwrap();
    let oid = repo.resolve_rev("HEAD");
    assert!(oid.is_ok(), "should resolve HEAD");
}

#[test]
fn test_resolve_invalid_rev() {
    let repo = KicadRepo::open(Path::new(".")).unwrap();
    let oid = repo.resolve_rev("nonexistent-branch-xyz");
    assert!(oid.is_err(), "should fail on invalid rev");
}
