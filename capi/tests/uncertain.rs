//! Given/When/Then tests of the uncertain C functions: replay of the reference file, layout,
//! null pointers, `near_limit`, errors and threads.
#[cfg(test)]
mod tests {

    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};
    use ricemath_frame_capi::uncertain::*;
    use ricemath_frame_capi::*;

    type PropFn = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmFrameErrorDetail,
    ) -> i32;

    /// Name, number of inputs, number of outputs, `_propagate` function, plain core function.
    type Row = (&'static str, usize, usize, PropFn, fn(&[f64]) -> Vec<f64>);

    fn rows() -> Vec<Row> {
        use ricemath_frame::{element, fixed_end, varying};
        vec![
            ("fef_uniform", 2, 6, rm_frame_fef_uniform_propagate, |x| {
                fixed_end::fef_uniform(x[0], x[1]).unwrap().to_vec()
            }),
            (
                "fef_partial_uniform",
                4,
                6,
                rm_frame_fef_partial_uniform_propagate,
                |x| {
                    fixed_end::fef_partial_uniform(x[0], x[1], x[2], x[3])
                        .unwrap()
                        .to_vec()
                },
            ),
            ("fef_point", 3, 6, rm_frame_fef_point_propagate, |x| {
                fixed_end::fef_point(x[0], x[1], x[2]).unwrap().to_vec()
            }),
            ("fef_couple", 3, 6, rm_frame_fef_couple_propagate, |x| {
                fixed_end::fef_couple(x[0], x[1], x[2]).unwrap().to_vec()
            }),
            ("fef_linear", 5, 6, rm_frame_fef_linear_propagate, |x| {
                varying::fef_linear(x[0], x[1], x[2], x[3], x[4])
                    .unwrap()
                    .to_vec()
            }),
            (
                "fef_axial_uniform",
                2,
                6,
                rm_frame_fef_axial_uniform_propagate,
                |x| varying::fef_axial_uniform(x[0], x[1]).unwrap().to_vec(),
            ),
            (
                "fef_axial_point",
                3,
                6,
                rm_frame_fef_axial_point_propagate,
                |x| varying::fef_axial_point(x[0], x[1], x[2]).unwrap().to_vec(),
            ),
            (
                "frame_local_stiffness",
                4,
                36,
                rm_frame_frame_local_stiffness_propagate,
                |x| {
                    element::frame_local_stiffness(x[0], x[1], x[2], x[3])
                        .unwrap()
                        .iter()
                        .flatten()
                        .copied()
                        .collect()
                },
            ),
        ]
    }

    // Given every row of the reference file, when the _propagate function runs with std_dev 0, then
    // the value bits equal the Rust result and out_grad agrees with the mpmath derivative.
    #[test]
    fn propagate_replays_the_reference_file() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/data/uncertain_reference.tsv"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let table = rows();
        let mut count = 0;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let x: Vec<f64> = f[1].split(',').map(|v| v.parse().unwrap()).collect();
            let (o, i): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
            let want: f64 = f[4].parse().unwrap();
            // The C forms of the newer reference rows come in the next task.
            let Some((_, n, m, p, plain)) = table.iter().find(|r| r.0 == f[0]) else {
                continue;
            };
            let mut ov = vec![0.0; *m];
            let mut os = vec![0.0; *m];
            let mut on = vec![0; *m];
            let mut og = vec![0.0; m * n];
            let sd = vec![0.0; *n];
            // SAFETY: arrays of the sizes of the function.
            let status = unsafe {
                p(
                    x.as_ptr(),
                    sd.as_ptr(),
                    null(),
                    ov.as_mut_ptr(),
                    os.as_mut_ptr(),
                    on.as_mut_ptr(),
                    og.as_mut_ptr(),
                    null_mut(),
                )
            };
            assert_eq!(status, 0);
            let bits: Vec<u64> = plain(&x).iter().map(|v| v.to_bits()).collect();
            assert_eq!(bits, ov.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
            assert!(os.iter().all(|s| *s == 0.0) && on.iter().all(|k| *k == 0));
            let got = og[o * n + i];
            let ok = if want == 0.0 {
                got.abs() <= 1e-12
            } else {
                ((got - want) / want).abs() <= 1e-9
            };
            assert!(ok, "{} {x:?} out {o} in {i}: {got} vs {want}", f[0]);
            count += 1;
        }
        assert!(count > 500);
    }

    fn measured(value: f64, std_dev: f64) -> RmMeasured<f64> {
        RmMeasured { value, std_dev }
    }

    // Given the _u form, when it runs with a std_dev, then the value has the bits of the plain call
    // and the std_dev follows the slopes; the linked form adds slopes of inputs with correlation 1.
    #[test]
    fn u_form_agrees_with_plain_and_propagate() {
        let mut plain = [0.0_f64; 6];
        // SAFETY: valid output array.
        let st = unsafe { rm_frame_fef_uniform(-10.0, 4.0, &raw mut plain, null_mut()) };
        assert_eq!(st, 0);
        let mut out = [RmMeasuredOut {
            value: 0.0,
            std_dev: 0.0,
            note: -1,
        }; 6];
        // SAFETY: valid output array.
        let st = unsafe {
            rm_frame_fef_uniform_u(
                measured(-10.0, 0.5),
                measured(4.0, 0.0),
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        for (o, p) in out.iter().zip(plain.iter()) {
            assert_eq!(o.value.to_bits(), p.to_bits());
            assert_eq!(o.note, 0);
        }
        // V1 = -w l / 2: slope -2 for w, so std_dev 1.0.
        assert!((out[1].std_dev - 1.0).abs() < 1e-12);
        let (v, s, r) = ([-10.0, 4.0], [0.5, 0.5], [1.0, 1.0, 1.0, 1.0]);
        let (mut ov, mut os, mut on, mut og) = ([0.0; 6], [0.0; 6], [0_i32; 6], [0.0; 12]);
        // SAFETY: valid arrays.
        let st = unsafe {
            rm_frame_fef_uniform_propagate(
                v.as_ptr(),
                s.as_ptr(),
                r.as_ptr(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                og.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert!((os[1] - (og[2] * 0.5 + og[3] * 0.5).abs()).abs() < 1e-12);
    }

    // Given the types, when the layout is read, then the sizes and offsets are the frozen ones.
    #[test]
    fn layout_is_frozen() {
        assert_eq!(
            (
                size_of::<RmMeasured<f64>>(),
                offset_of!(RmMeasured<f64>, std_dev)
            ),
            (16, 8)
        );
        assert_eq!(
            (
                size_of::<RmMeasuredOut<f64>>(),
                offset_of!(RmMeasuredOut<f64>, note)
            ),
            (24, 16)
        );
        assert_eq!(
            (
                size_of::<RmMeasured<f32>>(),
                offset_of!(RmMeasured<f32>, std_dev)
            ),
            (8, 4)
        );
        assert_eq!(
            (
                size_of::<RmMeasuredOut<f32>>(),
                offset_of!(RmMeasuredOut<f32>, note)
            ),
            (12, 8)
        );
    }

    // Given an error, when the function runs, then the status names the reason and the output memory
    // is unchanged.
    #[test]
    fn errors_write_nothing() {
        let sentinel = RmMeasuredOut {
            value: 7.0,
            std_dev: 8.0,
            note: 9,
        };
        let m = measured;
        let mut detail = core::mem::MaybeUninit::<RmFrameErrorDetail>::uninit();
        for (w, l, kind, position) in [
            (m(-10.0, -1.0), m(4.0, 0.0), RM_FRAME_BAD_STD_DEV, 1),
            (m(-10.0, 0.0), m(4.0, f64::NAN), RM_FRAME_BAD_STD_DEV, 2),
            (
                m(-10.0, f64::INFINITY),
                m(4.0, 0.0),
                RM_FRAME_BAD_STD_DEV,
                1,
            ),
            (m(-10.0, 0.0), m(-4.0, 0.0), RM_FRAME_INVALID_INPUT, 2),
        ] {
            let mut out = [sentinel; 6];
            // SAFETY: valid output array and detail.
            let code =
                unsafe { rm_frame_fef_uniform_u(w, l, out.as_mut_ptr(), detail.as_mut_ptr()) };
            assert_eq!(code, kind + 256 * position);
            assert!(out.iter().all(|o| *o == sentinel));
            // SAFETY: the call wrote the detail.
            assert_eq!(unsafe { detail.assume_init_ref() }.code, code);
        }
        // A matrix that is not symmetric.
        let (v, s, r) = ([-10.0, 4.0], [0.5, 0.5], [1.0, 0.5, 0.2, 1.0]);
        let (mut ov, mut os, mut on) = ([7.0; 6], [7.0; 6], [7_i32; 6]);
        // SAFETY: valid arrays.
        let st = unsafe {
            rm_frame_fef_uniform_propagate(
                v.as_ptr(),
                s.as_ptr(),
                r.as_ptr(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(st, RM_FRAME_BAD_CORRELATION);
        assert!(
            ov.iter()
                .chain(os.iter())
                .all(|x| (*x - 7.0).abs() < f64::EPSILON)
                && on.iter().all(|k| *k == 7)
        );
        // A bad release code.
        let mut out = [sentinel; 36];
        // SAFETY: valid output array.
        let st = unsafe {
            rm_frame_released_local_stiffness_u(
                m(200.0, 0.0),
                m(0.01, 0.0),
                m(0.0002, 0.0),
                m(4.0, 0.0),
                9,
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(rm_frame_error_kind(st), RM_FRAME_INVALID_INPUT);
        assert!(out.iter().all(|o| *o == sentinel));
    }

    // Given a NULL pointer, when the function runs, then the status is null_pointer and nothing is
    // written; corr and out_grad may be NULL.
    #[test]
    fn null_pointers() {
        // SAFETY: a null output is allowed and reported.
        let st = unsafe {
            rm_frame_fef_uniform_u(
                measured(1.0, 0.0),
                measured(1.0, 0.0),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(rm_frame_error_kind(st), RM_FRAME_NULL_POINTER);
        let (v, s) = ([1.0, 1.0], [0.0, 0.0]);
        let (mut ov, mut os, mut on) = ([7.0; 6], [7.0; 6], [7_i32; 6]);
        // SAFETY: valid arrays, null where reported.
        let st = unsafe {
            rm_frame_fef_uniform_propagate(
                null(),
                s.as_ptr(),
                null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(rm_frame_error_kind(st), RM_FRAME_NULL_POINTER);
        assert!(ov.iter().all(|x| (*x - 7.0).abs() < f64::EPSILON));
        // SAFETY: valid arrays; corr and out_grad may be null.
        let st = unsafe {
            rm_frame_fef_uniform_propagate(
                v.as_ptr(),
                s.as_ptr(),
                null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
    }

    // Given an input within 2 standard deviations of its limit, when the function runs, then the
    // status is 0 and note says near_limit and the position of the input.
    #[test]
    fn near_limit_gives_a_note() {
        let mut out = [RmMeasuredOut {
            value: 0.0,
            std_dev: 0.0,
            note: 0,
        }; 6];
        // SAFETY: valid output array.
        let st = unsafe {
            rm_frame_fef_uniform_u(
                measured(-10.0, 0.0),
                measured(1.0, 0.6),
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert!(
            out.iter()
                .all(|o| o.note == RM_FRAME_NOTE_NEAR_LIMIT + 256 * 2)
        );
        assert!(
            out.iter()
                .all(|o| o.value.is_finite() && o.std_dev.is_finite())
        );
        // SAFETY: the text is static.
        let text = unsafe { std::ffi::CStr::from_ptr(rm_frame_note_text(out[0].note)) };
        assert!(text.to_str().unwrap().starts_with("near_limit"));
        // SAFETY: valid output array.
        let st = unsafe {
            rm_frame_fef_uniform_u(
                measured(-10.0, 0.0),
                measured(4.0, 0.1),
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!((st, out[0].note), (0, 0));
    }

    // Given 4 threads, when each calls the function, then every result is the same.
    #[test]
    fn four_threads() {
        let run = || {
            let mut out = [RmMeasuredOut {
                value: 0.0,
                std_dev: 0.0,
                note: 0,
            }; 6];
            for _ in 0..200 {
                // SAFETY: valid output array of this thread.
                let st = unsafe {
                    rm_frame_fef_uniform_u(
                        measured(-10.0, 0.5),
                        measured(4.0, 0.1),
                        out.as_mut_ptr(),
                        null_mut(),
                    )
                };
                assert_eq!(st, 0);
            }
            out.map(|o| (o.value.to_bits(), o.std_dev.to_bits()))
        };
        let first = run();
        let handles: Vec<_> = (0..4).map(|_| std::thread::spawn(run)).collect();
        for h in handles {
            assert_eq!(h.join().unwrap(), first);
        }
    }

    // Given the error kinds, when the name is asked, then the new kinds have names.
    #[test]
    fn new_kinds_have_names() {
        for (kind, name) in [
            (7, "bad_std_dev"),
            (8, "bad_correlation"),
            (9, "unavailable"),
            (1, "invalid_input"),
        ] {
            // SAFETY: the text is static.
            let t = unsafe { std::ffi::CStr::from_ptr(rm_frame_error_kind_name(kind)) };
            assert_eq!(t.to_str().unwrap(), name);
        }
    }

    // Given the only output near its limit with a large std_dev, when the function runs, then the
    // result is never silent: a valid result with a note, or an error that writes nothing.
    #[test]
    fn single_output_near_the_limit_is_never_silent() {
        let mut out = RmMeasuredOut {
            value: 7.0,
            std_dev: 7.0,
            note: 7,
        };
        // SAFETY: valid output pointer.
        let st = unsafe {
            rm_frame_frame3d_amplify_p_delta_af_u(
                measured(1.0, 0.0),
                measured(0.99, 0.4),
                measured(1.0, 0.0),
                &raw mut out,
                null_mut(),
            )
        };
        if st == 0 {
            assert!(out.note != 0, "a result near the limit carries a note");
            assert!(out.value.is_finite());
        } else {
            assert_eq!((out.value, out.std_dev, out.note), (7.0, 7.0, 7));
        }
    }
}
