//! Runs the version check of tools/gate.sh on small trees: the Python version follows the crate.

mod outside_program;
use std::fs;
use std::path::Path;
use std::process::Command;

const GATE: &str = include_str!("../tools/gate.sh");

/// The script of the gate step that compares the two versions.
fn check_script() -> &'static str {
    let (_, rest) = GATE
        .split_once("<<'PY_VERSION'\n")
        .expect("the gate has the version check");
    let (script, _) = rest
        .split_once("\nPY_VERSION\n")
        .expect("the end of the version check");
    script
}

/// Whether the check passes on a tree with the two versions.
fn check_passes(name: &str, crate_version: &str, python_version: &str) -> bool {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(root.join("python")).expect("a temporary tree");
    fs::write(
        root.join("Cargo.toml"),
        format!("[package]\nversion = \"{crate_version}\"\n"),
    )
    .expect("Cargo.toml");
    fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .expect("pyproject.toml");
    Command::new("python3")
        .args(["-I", "-c", check_script()])
        .current_dir(root)
        .status()
        .expect("python3 runs")
        .success()
}

// Given equal versions, when the gate check runs, then it passes.
#[test]
fn equal_versions_pass() {
    if !outside_program::program_starts("python3") {
        return;
    }
    assert!(check_passes("version_equal", "2.3.4", "2.3.4"));
}

// Given a pyproject version that differs from Cargo.toml, when the gate check runs, then it fails.
#[test]
fn different_versions_fail() {
    if !outside_program::program_starts("python3") {
        return;
    }
    assert!(!check_passes("version_older", "2.3.4", "2.3.3"));
    assert!(!check_passes("version_newer", "2.3.4", "2.3.5"));
    assert!(!check_passes("version_longer", "2.3.4", "2.3.40"));
}
