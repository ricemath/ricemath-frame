//! Runs the "Test the archive and check its size" step of the C release
//! workflow with bash, in a folder that holds an archive and a not-run note.

use std::fs;
use std::process::Command;

const WORKFLOW: &str = ".github/workflows/c-release.yml";
const STEP: &str = "name: Test the archive and check its size";
const NOTE: &str = "not run: processor lacks x86-64-v4\n";

/// Returns the `run:` text of the named step, dedented by its indentation.
fn step_script(workflow: &str) -> String {
    let lines: Vec<&str> = workflow.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim().trim_start_matches("- ") == STEP)
        .expect("step");
    let run = (start..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run");
    let run_indent = lines[run].len() - lines[run].trim_start().len();
    let mut body = Vec::new();
    for line in &lines[run + 1..] {
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= run_indent {
            break;
        }
        body.push(line.get(run_indent + 2..).unwrap_or(""));
    }
    body.join("\n") + "\n"
}

/// Runs the step in a fresh folder with a dist/ holding `files`; returns the exit code.
fn run_step(tag: &str, with_archive: bool) -> Option<i32> {
    if !(have("bash") && have("tar")) {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "bash or tar is missing and RICEMATH_REPO_TESTS=1"
        );
        println!("SKIP: bash or tar is missing");
        return None;
    }
    let root =
        std::env::temp_dir().join(format!("frame-archive-check-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dist = root.join("dist");
    fs::create_dir_all(&dist).unwrap();
    fs::write(dist.join("not-run-x86_64-v4.txt"), NOTE).unwrap();
    if with_archive {
        let src = root.join("src");
        for f in [
            "include/ricemath_frame.h",
            "include/ricemath_frame_uncertain.h",
            "LICENSE",
            "lib/libricemath_frame_capi.a",
        ] {
            fs::create_dir_all(src.join(f).parent().unwrap()).unwrap();
            fs::write(src.join(f), b"x").unwrap();
        }
        let ok = Command::new("tar")
            .args(["-czf"])
            .arg(dist.join("ricemath-frame-c-test.tar.gz"))
            .arg("-C")
            .arg(&src)
            .arg(".")
            .status()
            .unwrap()
            .success();
        assert!(ok);
    }
    let script = root.join("step.sh");
    fs::write(&script, step_script(&fs::read_to_string(WORKFLOW).unwrap())).unwrap();
    let code = Command::new("bash")
        .arg(&script)
        .current_dir(&root)
        .env("LIB_HEADER", "ricemath_frame.h")
        .status()
        .unwrap()
        .code();
    let _ = fs::remove_dir_all(&root);
    code
}

fn have(tool: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {tool} >/dev/null 2>&1"))
        .status()
        .is_ok_and(|s| s.success())
}

#[test]
fn archive_with_not_run_note_passes() {
    if let Some(code) = run_step("pass", true) {
        assert_eq!(code, 0);
    }
}

#[test]
fn note_without_archive_fails() {
    if let Some(code) = run_step("note-only", false) {
        assert_ne!(code, 0);
    }
}
