//! Given/When/Then: the gate check `tools/check_uncertain_scope_forms.py` compares the scope page
//! with the C header.

mod outside_program;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(scope: &Path, header: &Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_uncertain_scope_forms.py"))
        .arg(scope)
        .arg(header)
        .output()
        .expect("python3 runs")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scope_forms_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn real() -> (PathBuf, String, String) {
    let scope = root().join("docs/uncertainty-scope.md");
    let header = root().join("capi/include/ricemath_frame_uncertain.h");
    let h = std::fs::read_to_string(&header).unwrap();
    let s = std::fs::read_to_string(&scope).unwrap();
    (scope, s, h)
}

#[test]
fn the_check_passes_on_the_real_scope_page_and_header() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let (scope, _, _) = real();
    let header = root().join("capi/include/ricemath_frame_uncertain.h");
    let out = run(&scope, &header);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn the_check_fails_and_names_the_function_when_a_form_is_removed() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let (scope, _, h) = real();
    let dir = temp_dir("removed");
    let header = dir.join("h.h");
    let cut = h.replace("rm_frame_section_forces_point", "rm_frame_removed_form");
    std::fs::write(&header, cut).unwrap();
    let out = run(&scope, &header);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(!out.status.success());
    assert!(text.contains("section_forces_point"), "{text}");
    std::fs::remove_file(&header).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn a_function_marked_out_of_scope_without_a_form_does_not_fail_the_check() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let (scope, s, h) = real();
    let dir = temp_dir("out");
    let page = dir.join("s.md");
    let header = dir.join("h.h");
    let page_text = s.replace(
        "| `section_forces_point` | in scope |",
        "| `section_forces_point` | not in scope |",
    );
    std::fs::write(&page, page_text).unwrap();
    let cut = h.replace("rm_frame_section_forces_point", "rm_frame_removed_form");
    std::fs::write(&header, cut).unwrap();
    let out = run(&page, &header);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let _ = scope;
    std::fs::remove_file(&page).unwrap();
    std::fs::remove_file(&header).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn the_gate_calls_the_check() {
    let gate = std::fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("tools/check_uncertain_scope_forms.py"));
}
