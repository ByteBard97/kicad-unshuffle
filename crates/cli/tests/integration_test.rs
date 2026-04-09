use std::process::Command;

fn cargo_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kicad-unshuffle"))
}

#[test]
fn test_normalize_pcb_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_pcb");
    std::fs::copy("tests/fixtures/minimal.kicad_pcb", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first_output = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second_output = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first_output, second_output, "normalization must be idempotent");
}

#[test]
fn test_normalize_sch_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_sch");
    std::fs::copy("tests/fixtures/minimal.kicad_sch", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_normalize_pro_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_pro");
    std::fs::copy("tests/fixtures/minimal.kicad_pro", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_normalize_dru_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_dru");
    std::fs::copy("tests/fixtures/minimal.kicad_dru", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_normalize_sym_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_sym");
    std::fs::copy("tests/fixtures/minimal.kicad_sym", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_normalize_mod_fixture_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_mod");
    std::fs::copy("tests/fixtures/minimal.kicad_mod", &dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let first = std::fs::read_to_string(&dest).unwrap();

    let status = cargo_bin().arg(&dest).status().unwrap();
    assert!(status.success());
    let second = std::fs::read_to_string(&dest).unwrap();

    assert_eq!(first, second);
}

#[test]
fn test_check_mode_returns_error_on_unsorted() {
    // Create a file that the normalizer will change (extra trailing whitespace
    // causes the round-tripped output to differ from the input).
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("unsorted.kicad_pcb");
    let content = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    // Append trailing whitespace to a line so the writer output differs
    let mangled = content.replace("(thickness 1.6)", "(thickness 1.6)   ");
    std::fs::write(&dest, &mangled).unwrap();

    let status = cargo_bin()
        .arg("--check")
        .arg(&dest)
        .status()
        .unwrap();
    assert!(!status.success(), "--check should fail on unsorted file");
}

#[test]
fn test_check_mode_returns_success_on_sorted() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("test.kicad_pcb");
    std::fs::copy("tests/fixtures/minimal.kicad_pcb", &dest).unwrap();

    // Normalize first
    cargo_bin().arg(&dest).status().unwrap();

    // Check should pass
    let status = cargo_bin().arg("--check").arg(&dest).status().unwrap();
    assert!(status.success(), "--check should pass on sorted file");
}

#[test]
fn test_stdin_stdout_mode() {
    let input = std::fs::read_to_string("tests/fixtures/minimal.kicad_pcb").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kicad-unshuffle"))
        .arg("--stdin")
        .arg("--stdin-type")
        .arg("pcb")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
            child.wait_with_output()
        })
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("kicad_pcb"));
}
