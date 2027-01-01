//! Coverage and integer precision at the C boundary.
use ricemath_frame_capi::*;

// Given a rounded form, when 2^53 + 1 is passed, then it is rejected without output writes.
#[test]
fn rounded_integer_is_rejected() {
    let mut out = [91.0; 6];
    // SAFETY: out is a live writable six-vector; detail is optional.
    let code = unsafe {
        rm_frame_fef_uniform_i64(
            9_007_199_254_740_993,
            4,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_frame_error_kind(code), RM_FRAME_INVALID_INPUT);
    assert_eq!(out, [91.0; 6]);
}

// Given the index, when coverage runs, then generated exports and exclusions are current.
#[test]
fn index_coverage_is_current() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
