//! Runs the "Check the tag and query MetaCPAN" step of .github/workflows/cpan.yml with bash.
//! A fake `python3` first in PATH checks its arguments and prints 404; no network is used.
//! The check is skipped with a SKIP line when bash is missing, unless RICEMATH_REPO_TESTS=1.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const STEP_NAME: &str = "      - name: Check the tag and query MetaCPAN";

/// Returns the `run:` text of the MetaCPAN step, with the 10-space block indent removed.
fn metacpan_step_script(workflow: &str) -> String {
    let mut lines = workflow.lines();
    let found = lines.by_ref().any(|line| line == STEP_NAME);
    assert!(found, "step not found in cpan.yml");
    let mut body = Vec::new();
    let mut in_run = false;
    for line in lines {
        if !in_run {
            if line == "        run: |" {
                in_run = true;
            }
            continue;
        }
        if line.starts_with("      - ") {
            break;
        }
        body.push(line.strip_prefix("          ").unwrap_or(line.trim_start()));
    }
    assert!(in_run, "no run block in the MetaCPAN step");
    body.join("\n")
}

fn scratch_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "metacpan-step-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// Fake python3: accepts only `-c <text ending in print(error.code)> <v-version>` and prints 404.
fn write_fake_python(bin: &Path) {
    fs::create_dir_all(bin).expect("create fake bin dir");
    let script = r#"#!/bin/bash
if [ "$#" -ne 3 ] || [ "$1" != "-c" ]; then
  echo "fake python3: expected -c TEXT VERSION, got $# args" >&2
  exit 2
fi
case "$2" in
  *"print(error.code)") ;;
  *) echo "fake python3: text does not end with print(error.code)" >&2; exit 2 ;;
esac
if [ "$3" != "v0.2.0" ]; then
  echo "fake python3: version argument is '$3', expected v0.2.0" >&2
  exit 2
fi
echo 404
"#;
    let path = bin.join("python3");
    fs::write(&path, script).expect("write fake python3");
    let status = Command::new("chmod")
        .arg("+x")
        .arg(&path)
        .status()
        .expect("run chmod");
    assert!(status.success());
}

/// Runs the step for `tag`; returns the bash exit status.
fn run_step(script: &str, tag: &str, work: &Path, bin: &Path) -> std::process::ExitStatus {
    let path_var = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output_file = work.join("github_output");
    fs::write(&output_file, "").expect("create GITHUB_OUTPUT");
    Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(work)
        .env("PATH", path_var)
        .env("GITHUB_REF_NAME", tag)
        .env("GITHUB_OUTPUT", &output_file)
        .status()
        .expect("run bash")
}

#[test]
fn metacpan_step_passes_for_its_own_tag_and_fails_for_another_version() {
    if Command::new("bash").arg("-c").arg("true").status().is_err() {
        if std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1") {
            panic!("bash is missing but RICEMATH_REPO_TESTS=1");
        }
        println!("SKIP: bash is missing; MetaCPAN step not run");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflow_path = root.join(".github/workflows/cpan.yml");
    let Ok(workflow) = fs::read_to_string(&workflow_path) else {
        println!("SKIP: no .github/workflows/cpan.yml in this package");
        return;
    };
    let script = metacpan_step_script(&workflow);

    let base = scratch_dir("base");
    let bin = base.join("bin");
    write_fake_python(&bin);

    let work = base.join("work");
    fs::create_dir_all(work.join("dist")).expect("create dist");
    fs::write(work.join("dist/Math-RiceMath-Frame-v0.2.0.tar.gz"), "").expect("write tarball");

    let own = run_step(&script, "perl-v0.2.0", &work, &bin);
    assert!(own.success(), "step must pass for tag perl-v0.2.0: {own:?}");
    let output = fs::read_to_string(work.join("github_output")).expect("read GITHUB_OUTPUT");
    assert_eq!(output.trim(), "skip=false", "404 means not yet on MetaCPAN");

    let other = run_step(&script, "perl-v0.2.1", &work, &bin);
    assert!(!other.success(), "step must fail for tag perl-v0.2.1: {other:?}");

    let _ = fs::remove_dir_all(&base);
}
