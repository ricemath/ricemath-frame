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
