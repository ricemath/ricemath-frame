//! Runs the Python checks of the uncertain path (`tests/uncertain_python/check.py`).

mod outside_program;
use std::process::Command;

/// Each check line that the script must print.
const CHECKS: [&str; 13] = [
    "plain_tuple",
    "no_import",
    "value_bits",
    "std_dev_linear",
    "exact_inputs",
    "x_minus_x",
    "x_minus_half",
    "bad_std_dev_name",
    "plain_error_class",
    "near_limit",
    "near_limit_result",
    "warning_class",
    "reference_tsv",
];

// Given a test class with `nominal` and `std_dev`, when the Python functions run with it, then
// the plain bits, the x - x cancellation, the named errors and the near_limit warning hold.
#[test]
fn python_accepts_uncertain_numbers() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let library = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/release");
    if !library.join("libricemath_frame_capi.so").is_file() {
        return;
    }
    let output = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/uncertain_python/check.py"
        ))
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for check in CHECKS {
        assert!(text.contains(&format!("OK {check}")), "missing {check}");
    }
}
