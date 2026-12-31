//! `tools/lint.sh` picks the languages that a branch changed, exits 1 with the language name on a
//! finding, and fails when a tool is missing. The test uses a temporary git repository, a copy of the
//! script and its own small PATH with fake linters, so that it needs no real tool.
//!
//! The crate package has no tools/ folder, so the test passes with a message when the script or git
//! is not there.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// A temporary repository with the script, a `capi` and a `go` folder, and a folder of fake tools.
fn setup(name: &str, tools: &[&str]) -> Option<(PathBuf, PathBuf)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !script.is_file() {
        eprintln!("lint_script: tools/lint.sh is not in this package; test skipped");
        return None;
    }
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("lint_script: git is not installed; test skipped");
        return None;
    }
    let base = std::env::temp_dir().join(format!("ricemath-lint-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let bin = base.join("bin");
    fs::create_dir_all(&bin).expect("mkdir");
    write(
        &repo.join("tools/lint.sh"),
        &fs::read_to_string(&script).expect("read script"),
    );
    write(&repo.join("capi/ok.c"), "int ok;\n");
    write(&repo.join("go/ok.go"), "package ok\n");
    for tool in tools {
        let body = if *tool == "cc" {
            "#!/bin/sh\ncase \"$*\" in *bad.c*) echo 'bad.c: finding' >&2; exit 1 ;; esac\nexit 0\n"
        } else {
            "#!/bin/sh\nexit 0\n"
        };
        let path = bin.join(tool);
        fs::write(&path, body).expect("write tool");
        let _ = Command::new("chmod").arg("+x").arg(&path).status();
    }
    git(repo.parent().expect("base"), &["init", "-q", "repo"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "start"]);
    // The head is shared: a branch that has no change of its own.
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some((repo, bin))
}

fn run(repo: &Path, bin: &Path, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(repo)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("HOME", repo.join("no-home"))
        .output()
        .expect("run lint.sh")
}

const TOOLS: [&str; 5] = ["cc", "c++", "gofmt", "go", "golangci-lint"];

#[test]
fn clean_branch_lints_no_language() {
    let Some((repo, bin)) = setup("clean", &TOOLS) else {
        return;
    };
    let out = run(&repo, &bin, &[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains("lint:"),
        "no language is expected"
    );
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((repo, bin)) = setup("new", &TOOLS) else {
        return;
    };
    write(&repo.join("go/new.go"), "package ok\n");
    git(&repo, &["add", "-A"]);
    let out = run(&repo, &bin, &[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("lint: go is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_1_and_names_language() {
    let Some((repo, bin)) = setup("finding", &TOOLS) else {
        return;
    };
    write(&repo.join("capi/bad.c"), "int bad;\n");
    git(&repo, &["add", "-A"]);
    let out = run(&repo, &bin, &[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some((repo, bin)) = setup("missing", &["c++"]) else {
        return;
    };
    let out = run(&repo, &bin, &["go"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
}
