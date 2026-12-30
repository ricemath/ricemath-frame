//! Repository check for the 3-D frame module: it reads a file outside the crate package, so the
//! package leaves it out (see `include` in `Cargo.toml`).

// Given the lint baseline, when its lines are read, then no line names `src/frame3d.rs`.
#[test]
fn lint_baseline_has_no_line_for_frame3d() {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(
        !String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .any(|line| line.starts_with("src/frame3d.rs "))
    );
}
