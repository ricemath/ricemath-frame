//! Kills the `checked_slices` mutants: the exported length check must pass or fail as the core does.
use ricemath_frame::model::check_slices;
use ricemath_frame_capi::{rm_frame_check_slices, rm_frame_check_slices_f32};

type Call = unsafe extern "C" fn(
    usize,
    usize,
    usize,
    usize,
    *mut usize,
    *mut ricemath_frame_capi::RmFrameErrorDetail,
) -> i32;

/// Runs one export and returns its status and its output (the sentinel when nothing is written).
fn run(call: Call, n: usize, work: usize, disp: usize, react: usize) -> (i32, usize) {
    let mut out = usize::MAX;
    // SAFETY: `out` is a valid writable usize and the detail pointer is null, which is allowed.
    let code = unsafe { call(n, work, disp, react, &raw mut out, core::ptr::null_mut()) };
    (code, out)
}

fn core_ok(n: usize, work: usize, disp: usize, react: usize) -> bool {
    check_slices(n, &vec![(); work], &vec![(); disp], &vec![(); react]).is_ok()
}

#[test]
fn every_length_combination_matches_the_core() {
    let calls: [Call; 2] = [rm_frame_check_slices, rm_frame_check_slices_f32];
    for call in calls {
        for n in [0usize, 1, 2, 5] {
            let exact = n * (n + 1);
            for work in [0, exact.saturating_sub(1), exact, exact + 1] {
                for disp in [0, n.saturating_sub(1), n, n + 1] {
                    for react in [0, n.saturating_sub(1), n, n + 1] {
                        let (code, out) = run(call, n, work, disp, react);
                        if core_ok(n, work, disp, react) {
                            assert_eq!((code, out), (0, n), "{n} {work} {disp} {react}");
                        } else {
                            assert_ne!(code, 0, "{n} {work} {disp} {react}");
                            assert_eq!(out, usize::MAX, "no write on failure");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn success_returns_n_not_a_constant() {
    for n in [2usize, 7] {
        assert_eq!(run(rm_frame_check_slices, n, n * (n + 1), n, n), (0, n));
        assert_eq!(run(rm_frame_check_slices_f32, n, n * (n + 1), n, n), (0, n));
    }
}

#[test]
fn each_short_or_long_slice_is_rejected() {
    assert_ne!(run(rm_frame_check_slices, 3, 11, 3, 3).0, 0);
    assert_ne!(run(rm_frame_check_slices, 3, 12, 2, 3).0, 0);
    assert_ne!(run(rm_frame_check_slices, 3, 12, 3, 4).0, 0);
}

fn dirty_detail() -> ricemath_frame_capi::RmFrameErrorDetail {
    ricemath_frame_capi::RmFrameErrorDetail {
        code: -1,
        set: 31,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [65; 32],
        reason: [65; 128],
    }
}

fn assert_text<const N: usize>(actual: [core::ffi::c_char; N], expected: &str) {
    assert!(
        actual.into_iter().eq(expected
            .bytes()
            .map(|byte| core::ffi::c_char::from_ne_bytes([byte]))
            .chain(core::iter::repeat(0))
            .take(N))
    );
}

fn assert_detail(
    detail: ricemath_frame_capi::RmFrameErrorDetail,
    code: i32,
    field: &str,
    reason: &str,
) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_text(detail.field, field);
    assert_text(detail.reason, reason);
}

#[test]
fn exact_error_details_match_core_and_success_clears_them() {
    // Given invalid lengths, including simultaneous faults, when either export is called,
    // then the first core error determines the exact status and fully initialized detail.
    let calls: [Call; 2] = [rm_frame_check_slices, rm_frame_check_slices_f32];
    for call in calls {
        let mut detail = dirty_detail();
        for (work, disp, react, code) in [
            (11, 2, 4, 513),
            (12, 2, 4, 769),
            (12, 4, 3, 769),
            (12, 3, 2, 1025),
            (12, 3, 4, 1025),
        ] {
            let expected = check_slices(3, &vec![(); work], &vec![(); disp], &vec![(); react]);
            assert!(expected.is_err());
            let (name, reason) = match expected {
                Err(ricemath_frame::Error::InvalidInput { name, reason }) => (name, reason),
                _ => ("unexpected", "unexpected"),
            };
            let mut out = usize::MAX;
            // SAFETY: output and detail are separate aligned writable objects.
            let actual = unsafe { call(3, work, disp, react, &raw mut out, &raw mut detail) };
            assert_eq!(actual, code);
            assert_eq!(ricemath_frame_capi::rm_frame_error_kind(actual), 1);
            // SAFETY: the export returns a static nul-terminated string.
            let kind = unsafe {
                core::ffi::CStr::from_ptr(ricemath_frame_capi::rm_frame_error_kind_name(actual))
            };
            assert_eq!(kind, c"invalid_input");
            assert_detail(detail, code, name, reason);
            assert_eq!(out, usize::MAX);
        }
        // Given a reused detail, when zero or positive valid lengths pass, then all fields clear.
        for n in [0, 1, 3] {
            let mut out = usize::MAX;
            // SAFETY: output and detail are separate aligned writable objects.
            let actual = unsafe { call(n, n * (n + 1), n, n, &raw mut out, &raw mut detail) };
            assert_eq!((actual, out), (0, n));
            assert_detail(detail, 0, "", "");
        }
    }
}

#[test]
fn null_output_precedes_length_errors_with_exact_detail() {
    // Given a null output and invalid lengths, when called, then pointer validation wins.
    let calls: [Call; 2] = [rm_frame_check_slices, rm_frame_check_slices_f32];
    for call in calls {
        for (n, work, disp, react) in [(0, 0, 0, 0), (3, 0, 0, 0)] {
            let mut detail = dirty_detail();
            // SAFETY: a null output is rejected; detail points to a writable aligned object.
            let code =
                unsafe { call(n, work, disp, react, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 1284);
            assert_eq!(ricemath_frame_capi::rm_frame_error_kind(code), 4);
            assert_detail(detail, 1284, "out", "the pointer is null");
        }
    }
}

#[test]
fn every_kind_has_exact_mask_and_exported_name() {
    // Given plain and argument-packed codes, when decoded, then each kind and name is exact.
    for (kind, expected) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"unstable"),
        (3, c"no_value"),
        (4, c"null_pointer"),
        (5, c"panic"),
        (6, c"unknown_error"),
        (7, c"bad_std_dev"),
        (8, c"bad_correlation"),
        (9, c"unavailable"),
        (10, c"unknown"),
        (255, c"unknown"),
    ] {
        for offset in [0, 256, 1280, 0x7fff_ff00, -256] {
            let code = offset + kind;
            assert_eq!(ricemath_frame_capi::rm_frame_error_kind(code), kind);
            // SAFETY: the export returns a static nul-terminated string for every code.
            let actual = unsafe {
                core::ffi::CStr::from_ptr(ricemath_frame_capi::rm_frame_error_kind_name(code))
            };
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn maximum_slice_counts_match_core_without_allocating_buffers() {
    // Given size_t::MAX counts and a bounded n, when checked, then both exports match the core.
    let calls: [Call; 2] = [rm_frame_check_slices, rm_frame_check_slices_f32];
    for call in calls {
        for (work, disp, react, code) in [
            (usize::MAX, 2, 2, 0),
            (usize::MAX, usize::MAX, 2, 769),
            (usize::MAX, 2, usize::MAX, 1025),
            (0, usize::MAX, usize::MAX, 513),
        ] {
            // Zero-sized vectors model the lengths without allocating caller-sized buffers.
            let expected = check_slices(2, &vec![(); work], &vec![(); disp], &vec![(); react]);
            let mut out = usize::MAX;
            let mut detail = dirty_detail();
            // SAFETY: output and detail are separate aligned writable objects.
            let actual = unsafe { call(2, work, disp, react, &raw mut out, &raw mut detail) };
            assert_eq!(actual, code);
            match expected {
                Ok(()) => {
                    assert_eq!(out, 2);
                    assert_detail(detail, 0, "", "");
                }
                Err(ricemath_frame::Error::InvalidInput { name, reason }) => {
                    assert_eq!(out, usize::MAX);
                    assert_detail(detail, code, name, reason);
                }
                Err(error) => panic!("unexpected core error: {error:?}"),
            }
        }
    }
}
