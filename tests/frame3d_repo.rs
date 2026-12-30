//! Repository check for the 3-D frame module: it reads a file outside the crate package, so the
//! package leaves it out (see `include` in `Cargo.toml`).

// Given the lint baseline, when its lines are read, then no line names `src/frame3d.rs`.
#[test]
fn lint_baseline_has_no_line_for_frame3d() {
    assert!(
        !include_str!("../tools/lint/baseline.txt")
            .lines()
            .any(|line| line.starts_with("src/frame3d.rs "))
    );
}
