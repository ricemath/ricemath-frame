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

// Given invalid ratios, when evaluated, then output is retained and the error identifies the input.
#[test]
fn invalid_denominator_and_null_precedence() {
    let mut out = [91.0; 6];
    let bad = RmRatio { num: 1, den: 0 };
    let length = RmRatio { num: 4, den: 1 };
    // SAFETY: out is a separate writable vector and detail is optional.
    let code =
        unsafe { rm_frame_fef_uniform_ratio(bad, length, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, RM_FRAME_INVALID_INPUT + 256);
    assert_eq!(out, [91.0; 6]);
    // SAFETY: a null required output is rejected before the invalid input.
    let code = unsafe {
        rm_frame_fef_uniform_ratio(bad, length, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code, RM_FRAME_NULL_POINTER + 3 * 256);
    // SAFETY: a ratio representing an unrepresentable integer is rejected, too.
    let code = unsafe {
        rm_frame_fef_uniform_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
            length,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_FRAME_INVALID_INPUT + 256);
}

// Given exact amplification, when the result fits then it is exact; otherwise output stays untouched.
#[test]
fn exact_result_and_range() {
    let mut out = RmRatio { num: 91, den: 1 };
    let of = |num, den| RmRatio { num, den };
    // SAFETY: out is writable and detail is optional.
    let code = unsafe {
        rm_frame_frame3d_amplify_p_delta_af_ratio(
            of(-1, -3),
            of(1, 1),
            of(3, 1),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, of(1, 2));
    // SAFETY: the same output storage remains valid.
    let code = unsafe {
        rm_frame_frame3d_amplify_p_delta_af_i64(
            9_007_199_254_740_993,
            0,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, of(9_007_199_254_740_993, 1));
    // SAFETY: an exact result too large for the C pair is an error.
    let code = unsafe {
        rm_frame_frame3d_amplify_p_delta_af_i64(i64::MAX, 1, 2, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(rm_frame_error_kind(code), RM_FRAME_NO_VALUE);
    assert_eq!(out, of(9_007_199_254_740_993, 1));
}

// Given a float calculation above its range, when evaluated then it returns no value.
#[test]
fn float_overflow_is_reported() {
    let mut out = [91.0; 6];
    // SAFETY: out is a separate writable vector and detail is optional.
    let code =
        unsafe { rm_frame_fef_uniform_f32(f32::MAX, 4.0, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(rm_frame_error_kind(code), RM_FRAME_NO_VALUE);
    assert_eq!(out, [91.0; 6]);
}
