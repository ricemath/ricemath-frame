//! Runs the "Test the archive and check its size" step of the C release
//! workflow with bash, in a folder that holds an archive and a not-run note.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKFLOW: &str = ".github/workflows/c-release.yml";
const STEP: &str = "name: Test the archive and check its size";

/// Returns the `run:` text of the named step, dedented by its indentation.
fn step_script(workflow: &str) -> String {
    let lines: Vec<&str> = workflow.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim().trim_start_matches("- ") == STEP)
        .expect("step not found in workflow");
    let run = (start..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run: | not found after the step");
    let run_indent = lines[run].len() - lines[run].trim_start().len();
    let mut body = Vec::new();
    for line in &lines[run + 1..] {
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= run_indent {
            break;
        }
        body.push(line.get(run_indent + 2..).unwrap_or("").to_string());
    }
    body.join("\n") + "\n"
}

fn have(tool: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {tool} >/dev/null 2>&1"))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn fresh_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "frame-archive-check-{}-{tag}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).unwrap();
    dir
}

/// Builds dist/<name>.tar.gz with the files the step checks for.
fn make_archive(root: &Path, name: &str) {
    let src = root.join("src");
    for file in [
        "include/ricemath_frame.h",
        "include/ricemath_frame_uncertain.h",
        "LICENSE",
        "lib/libricemath_frame_capi.a",
    ] {
        let path = src.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }
    let status = Command::new("tar")
        .arg("-czf")
        .arg(root.join("dist").join(name))
        .arg("-C")
        .arg(&src)
        .arg(".")
        .status()
        .unwrap();
    assert!(status.success());
}

/// Runs the step script in `root` and returns its exit code.
fn run_step(root: &Path, script: &str) -> i32 {
    let script_path = root.with_extension("sh");
    fs::write(&script_path, script).unwrap();
    let status = Command::new("bash")
        .arg(&script_path)
        .current_dir(root)
        .env("LIB_HEADER", "ricemath_frame.h")
        .status()
        .unwrap();
    let _ = fs::remove_file(&script_path);
    status.code().unwrap_or(-1)
}

fn skip_or_run() -> bool {
    if have("bash") && have("tar") {
        return true;
    }
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1") {
        panic!("bash or tar is missing and RICEMATH_REPO_TESTS=1");
    }
    println!("SKIP: bash or tar is missing");
    false
}

#[test]
fn archive_and_not_run_note_pass() {
    if !skip_or_run() {
        return;
    }
    let script = step_script(&fs::read_to_string(WORKFLOW).unwrap());
    let root = fresh_dir("pass");
    make_archive(&root, "ricemath-frame-c-test.tar.gz");
    fs::write(
        root.join("dist/not-run-x86_64-v4.txt"),
        "not run: processor lacks x86-64-v4\n",
    )
    .unwrap();
    assert_eq!(run_step(&root, &script), 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn only_a_not_run_note_fails() {
    if !skip_or_run() {
        return;
    }
    let script = step_script(&fs::read_to_string(WORKFLOW).unwrap());
    let root = fresh_dir("note-only");
    fs::write(
        root.join("dist/not-run-x86_64-v4.txt"),
        "not run: processor lacks x86-64-v4\n",
    )
    .unwrap();
    assert_ne!(run_step(&root, &script), 0);
    let _ = fs::remove_dir_all(&root);
}
