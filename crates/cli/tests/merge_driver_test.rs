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
        .arg("merge").arg(&base).arg(&ours).arg(&theirs)
        .arg("--output").arg(&output)
        .status().unwrap();

    assert!(status.success(), "clean merge should exit 0");
    let merged = std::fs::read_to_string(&output).unwrap();
    assert!(merged.contains("12.0 22.0"), "R1 at ours position");
    assert!(merged.contains("\"22K\""), "R2 with theirs value");
    assert!(merged.contains("seg-3-ours-uuid"), "ours segment");
    assert!(merged.contains("via-1-theirs-uuid"), "theirs via");
}

#[test]
fn test_merge_subcommand_with_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("base.kicad_pcb");
    let ours = dir.path().join("ours.kicad_pcb");
    let theirs = dir.path().join("theirs.kicad_pcb");
    let output = dir.path().join("merged.kicad_pcb");

    std::fs::copy("tests/fixtures/merge_base.kicad_pcb", &base).unwrap();
    std::fs::copy("tests/fixtures/merge_theirs.kicad_pcb", &ours).unwrap();
    std::fs::copy("tests/fixtures/merge_conflict.kicad_pcb", &theirs).unwrap();

    let status = cargo_bin()
        .arg("merge").arg(&base).arg(&ours).arg(&theirs)
        .arg("--output").arg(&output)
        .status().unwrap();

    assert!(!status.success(), "conflicting merge should exit 1");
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
        .arg("merge-driver").arg(&base).arg(&ours).arg(&theirs)
        .status().unwrap();

    assert!(status.success(), "clean merge driver should exit 0");
    let result = std::fs::read_to_string(&ours).unwrap();
    assert!(result.contains("via-1-theirs-uuid"), "ours should have merged content");
}
