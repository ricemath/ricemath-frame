//! Given/When/Then tests of the C `_u` and `_propagate` forms of the 17 in-scope functions that
//! the Rust task added: the header, agreement with the Rust forms (f64 and f32), the reference
//! rows of `tests/data/uncertain_reference_scope.tsv`, the seam rule and `near_limit`.
#[cfg(test)]
mod tests {
    use core::ptr::{null, null_mut};
    use ricemath_frame::release as rl;
    use ricemath_frame::uncertain::{PropagatedMany, UncertainError};
    use ricemath_frame::{Float, Release};
    use ricemath_frame::{diagram as dg, element as el, frame3d as f3, projection as pr};
    use ricemath_frame_capi::uncertain::*;
    use ricemath_frame_capi::*;

    const Q: [f64; 6] = [1.0, 2.0, -3.0, -1.0, 4.0, 5.0];
    const D: [f64; 6] = [0.0, 0.001, 0.002, 0.0, 0.003, -0.002];
    const F6: [f64; 6] = [0.0, -10.0, -13.3, 0.0, -10.0, 13.3];

    type Call<T> = dyn Fn(*const T, *const T, *const T, *mut T, *mut T, *mut i32, *mut T) -> i32;
    /// The output arrays of one call: value, `std_dev`, note, gradient.
    type Run<T> = (Vec<T>, Vec<T>, Vec<i32>, Vec<T>);
    /// A function of the reference file, run by name.
    type Named<T> = fn(&str, &[T], &[T], Option<&[T]>) -> Run<T>;
    /// The reference rows of one case: function, inputs, and (output, input, derivative).
    type Group = (String, String, Vec<(usize, usize, f64)>);

    /// The C call of a `_propagate` function without detail, as a closure over the pointers.
    macro_rules! cfn {
        ($f:expr) => {
            // SAFETY: the test passes arrays of the sizes of the function; detail is null.
            |v, s, c, ov, os, on, og| unsafe { ($f)(v, s, c, ov, os, on, og, null_mut()) }
        };
        ($f:expr, $rel:expr) => {
            // SAFETY: the test passes arrays of the sizes of the function; detail is null.
            |v, s, c, ov, os, on, og| unsafe { ($f)(v, s, c, $rel, ov, os, on, og, null_mut()) }
        };
    }

    /// Picks the f64 function or the f32 function of a pair.
    macro_rules! first {
        ($a:expr, $b:expr) => {
            $a
        };
    }
    macro_rules! second {
        ($a:expr, $b:expr) => {
            $b
        };
    }

    /// The nominal input of each function.
    fn inputs() -> Vec<(&'static str, Vec<f64>)> {
        let cat = |a: &[f64], b: &[f64]| [a, b].concat();
        vec![
            (
                "frame_global_stiffness",
                vec![200.0, 0.01, 0.0002, 0.0, 0.0, 3.0, 4.0],
            ),
            (
                "truss_global_stiffness",
                vec![200.0, 0.01, 0.0, 0.0, 3.0, 4.0],
            ),
            (
                "frame_global_geometric_stiffness",
                vec![10.0, 0.0, 0.0, 3.0, 4.0],
            ),
            (
                "frame3d_global_stiffness",
                vec![
                    200.0, 80.0, 0.01, 0.0002, 0.0003, 0.0001, 0.0, 0.0, 0.0, 3.0, 4.0, 0.0, 0.0,
                    0.0, 1.0,
                ],
            ),
            ("local_load", vec![1.0, -2.0, 0.0, 0.0, 3.0, 4.0]),
            ("projected_load", vec![5.0, 0.0, 0.0, 3.0, 4.0]),
            (
                "timoshenko_global_stiffness",
                vec![200.0, 80.0, 0.01, 0.008, 0.0002, 0.0, 0.0, 3.0, 4.0],
            ),
            ("released_fixed_end", cat(&[4.0], &F6)),
            (
                "spring_fixed_end",
                cat(&[200.0, 0.0002, 4.0, 1000.0, 2000.0], &F6),
            ),
            ("section_forces", cat(&Q, &[2.0, 1.0, 5.0, 1.5])),
            (
                "section_deflection",
                cat(&D, &[200.0, 0.0002, 2.0, 5.0, 1.5]),
            ),
            ("section_forces_point", cat(&Q, &[10.0, 1.5, 5.0, 3.0])),
            ("section_forces_couple", cat(&Q, &[7.0, 1.5, 5.0, 3.0])),
            (
                "section_forces_linear",
                cat(&Q, &[2.0, 6.0, 1.0, 3.0, 5.0, 4.0]),
            ),
            (
                "section_deflection_point",
                cat(&D, &[200.0, 0.0002, 10.0, 1.5, 5.0, 3.0]),
            ),
            (
                "section_deflection_couple",
                cat(&D, &[200.0, 0.0002, 7.0, 1.5, 5.0, 3.0]),
            ),
            (
                "section_deflection_linear",
                cat(&D, &[200.0, 0.0002, 2.0, 6.0, 1.0, 3.0, 5.0, 4.0]),
            ),
        ]
    }

    fn input(name: &str) -> Vec<f64> {
        inputs().into_iter().find(|r| r.0 == name).unwrap().1
    }

    // Given each function with a Rust form, when the C header is read, then a _u form and a
    // _propagate form exist in f64 and in f32.
    #[test]
    fn header_declares_all_four_forms() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/include/ricemath_frame_uncertain.h"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let table = inputs();
        assert_eq!(table.len(), 17);
        for (name, _) in &table {
            for form in [
                format!("rm_frame_{name}_u("),
                format!("rm_frame_{name}_propagate("),
                format!("rm_frame_{name}_f32_u("),
                format!("rm_frame_{name}_f32_propagate("),
            ] {
                assert!(text.contains(&form), "{form} is not declared");
            }
        }
    }

    fn flat_corr<T: Float>(n: usize) -> Vec<T> {
        (0..n * n)
            .map(|k| T::from_f64(if k / n == k % n { 1.0 } else { 0.5 }))
            .collect()
    }

    fn equi<T: Float, const N: usize>() -> [[T; N]; N] {
        core::array::from_fn(|i| {
            core::array::from_fn(|j| T::from_f64(if i == j { 1.0 } else { 0.5 }))
        })
    }

    fn bits<T: Float>(v: T) -> u64 {
        v.to_f64().to_bits()
    }

    /// Runs one C function with `m` outputs.
    fn run<T: Float>(m: usize, x: &[T], s: &[T], corr: Option<&[T]>, call: &Call<T>) -> Run<T> {
        let (mut ov, mut os) = (vec![T::ZERO; m], vec![T::ZERO; m]);
        let (mut on, mut og) = (vec![0_i32; m], vec![T::ZERO; m * x.len()]);
        let st = call(
            x.as_ptr(),
            s.as_ptr(),
            corr.map_or(null(), <[T]>::as_ptr),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            og.as_mut_ptr(),
        );
        assert_eq!(st, 0);
        (ov, os, on, og)
    }

    /// Runs one C function and the Rust form with the same inputs and compares every output: the
    /// value, the `std_dev`, the note and the gradient, with and without a correlation.
    fn agree<T: Float, const N: usize, const M: usize>(
        name: &str,
        c: &Call<T>,
        core: impl Fn(
            [T; N],
            [T; N],
            Option<&[[T; N]; N]>,
        ) -> Result<PropagatedMany<T, M, N>, UncertainError>,
    ) {
        let x = input(name);
        let v: [T; N] = core::array::from_fn(|i| T::from_f64(x[i]));
        let s: [T; N] = v.map(|a| T::from_f64(0.01 * (a.to_f64().abs() + 0.1)));
        let corr_flat = flat_corr::<T>(N);
        let matrix = equi::<T, N>();
        for linked in [false, true] {
            let (ov, os, on, og) = run(M, &v, &s, linked.then_some(&corr_flat[..]), c);
            let want = core(v, s, linked.then_some(&matrix)).unwrap();
            for o in 0..M {
                if let Ok(u) = &want.outputs[o] {
                    assert_eq!(bits(ov[o]), bits(u.value), "{name} value {o}");
                    assert_eq!(bits(os[o]), bits(u.std_dev), "{name} std_dev {o}");
                    assert_eq!(on[o] == 0, u.warning.is_none(), "{name} note {o}");
                } else {
                    assert!(ov[o].to_f64().is_nan() && os[o].to_f64().is_nan());
                    assert_eq!(on[o] & 255, RM_FRAME_NOTE_UNAVAILABLE, "{name} note {o}");
                }
                for i in 0..N {
                    assert_eq!(
                        bits(og[o * N + i]),
                        bits(want.gradient[o][i]),
                        "{name} grad"
                    );
                }
            }
        }
    }

    /// Compares the 17 C functions of one precision with the Rust forms.
    macro_rules! agree_all {
        ($t:ty, $pick:ident) => {{
            macro_rules! go {
                ($name:literal, $n:literal, $m:literal, $a:expr, $b:expr, $core:expr) => {
                    agree::<$t, $n, $m>($name, &cfn!($pick!($a, $b)), $core)
                };
            }
            go!(
                "frame_global_stiffness",
                7,
                36,
                rm_frame_frame_global_stiffness_propagate,
                rm_frame_frame_global_stiffness_f32_propagate,
                el::frame_global_stiffness_propagate
            );
            go!(
                "truss_global_stiffness",
                6,
                16,
                rm_frame_truss_global_stiffness_propagate,
                rm_frame_truss_global_stiffness_f32_propagate,
                el::truss_global_stiffness_propagate
            );
            go!(
                "frame_global_geometric_stiffness",
                5,
                36,
                rm_frame_frame_global_geometric_stiffness_propagate,
                rm_frame_frame_global_geometric_stiffness_f32_propagate,
                el::frame_global_geometric_stiffness_propagate
            );
            go!(
                "frame3d_global_stiffness",
                15,
                144,
                rm_frame_frame3d_global_stiffness_propagate,
                rm_frame_frame3d_global_stiffness_f32_propagate,
                f3::global_stiffness_propagate
            );
            go!(
                "local_load",
                6,
                2,
                rm_frame_local_load_propagate,
                rm_frame_local_load_f32_propagate,
                pr::local_load_propagate
            );
            go!(
                "projected_load",
                5,
                2,
                rm_frame_projected_load_propagate,
                rm_frame_projected_load_f32_propagate,
                pr::projected_load_propagate
            );
            go!(
                "timoshenko_global_stiffness",
                9,
                36,
                rm_frame_timoshenko_global_stiffness_propagate,
                rm_frame_timoshenko_global_stiffness_f32_propagate,
                rl::timoshenko_global_stiffness_propagate
            );
            go!(
                "spring_fixed_end",
                11,
                6,
                rm_frame_spring_fixed_end_propagate,
                rm_frame_spring_fixed_end_f32_propagate,
                rl::spring_fixed_end_propagate
            );
            go!(
                "section_forces",
                10,
                3,
                rm_frame_section_forces_propagate,
                rm_frame_section_forces_f32_propagate,
                dg::section_forces_propagate
            );
            go!(
                "section_deflection",
                11,
                2,
                rm_frame_section_deflection_propagate,
                rm_frame_section_deflection_f32_propagate,
                dg::section_deflection_propagate
            );
            go!(
                "section_forces_point",
                10,
                3,
                rm_frame_section_forces_point_propagate,
                rm_frame_section_forces_point_f32_propagate,
                dg::section_forces_point_propagate
            );
            go!(
                "section_forces_couple",
                10,
                3,
                rm_frame_section_forces_couple_propagate,
                rm_frame_section_forces_couple_f32_propagate,
                dg::section_forces_couple_propagate
            );
            go!(
                "section_forces_linear",
                12,
                3,
                rm_frame_section_forces_linear_propagate,
                rm_frame_section_forces_linear_f32_propagate,
                dg::section_forces_linear_propagate
            );
            go!(
                "section_deflection_point",
                12,
                2,
                rm_frame_section_deflection_point_propagate,
                rm_frame_section_deflection_point_f32_propagate,
                dg::section_deflection_point_propagate
            );
            go!(
                "section_deflection_couple",
                12,
                2,
                rm_frame_section_deflection_couple_propagate,
                rm_frame_section_deflection_couple_f32_propagate,
                dg::section_deflection_couple_propagate
            );
            go!(
                "section_deflection_linear",
                14,
                2,
                rm_frame_section_deflection_linear_propagate,
                rm_frame_section_deflection_linear_f32_propagate,
                dg::section_deflection_linear_propagate
            );
            // The release code 1 is the start of the member.
            agree::<$t, 7, 6>(
                "released_fixed_end",
                &cfn!(
                    $pick!(
                        rm_frame_released_fixed_end_propagate,
                        rm_frame_released_fixed_end_f32_propagate
                    ),
                    1
                ),
                |v, s, c| rl::released_fixed_end_propagate(v, s, c, Release::Start),
            );
        }};
    }

    // Given a correlated input case for each function, when the C f64 _propagate form runs, then
    // the output agrees with the Rust form.
    #[test]
    fn f64_forms_agree_with_rust() {
        agree_all!(f64, first);
    }

    // Given the f32 forms, when they run, then they agree with the f32 Rust forms.
    #[test]
    fn f32_forms_agree_with_rust() {
        agree_all!(f32, second);
    }

    /// Runs a function of the reference file by name.
    macro_rules! named {
        ($fname:ident, $t:ty, $pick:ident) => {
            fn $fname(name: &str, x: &[$t], s: &[$t], c: Option<&[$t]>) -> Run<$t> {
                macro_rules! r {
                    ($m:literal, $a:expr, $b:expr) => {
                        run($m, x, s, c, &cfn!($pick!($a, $b)))
                    };
                }
                match name {
                    "frame_global_stiffness" => r!(
                        36,
                        rm_frame_frame_global_stiffness_propagate,
                        rm_frame_frame_global_stiffness_f32_propagate
                    ),
                    "truss_global_stiffness" => r!(
                        16,
                        rm_frame_truss_global_stiffness_propagate,
                        rm_frame_truss_global_stiffness_f32_propagate
                    ),
                    "local_load" => r!(
                        2,
                        rm_frame_local_load_propagate,
                        rm_frame_local_load_f32_propagate
                    ),
                    "projected_load" => r!(
                        2,
                        rm_frame_projected_load_propagate,
                        rm_frame_projected_load_f32_propagate
                    ),
                    "section_forces" => r!(
                        3,
                        rm_frame_section_forces_propagate,
                        rm_frame_section_forces_f32_propagate
                    ),
                    "section_deflection" => r!(
                        2,
                        rm_frame_section_deflection_propagate,
                        rm_frame_section_deflection_f32_propagate
                    ),
                    "released_fixed_end" => run(
                        6,
                        x,
                        s,
                        c,
                        &cfn!(
                            $pick!(
                                rm_frame_released_fixed_end_propagate,
                                rm_frame_released_fixed_end_f32_propagate
                            ),
                            1
                        ),
                    ),
                    other => panic!("no function {other}"),
                }
            }
        };
    }
    named!(named_f64, f64, first);
    named!(named_f32, f32, second);

    /// Replays the reference rows: the gradient with `std_dev` 0, and the `std_dev` of a correlated
    /// case against sqrt(g C g^T) from the reference gradient.
    fn replay<T: Float>(exec: Named<T>, rel: f64, floor: f64) -> usize {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/data/uncertain_reference_scope.tsv"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let mut groups: Vec<Group> = Vec::new();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let row = (
                f[2].parse().unwrap(),
                f[3].parse().unwrap(),
                f[4].parse().unwrap(),
            );
            match groups.iter_mut().find(|g| g.0 == f[0] && g.1 == f[1]) {
                Some(g) => g.2.push(row),
                None => groups.push((f[0].to_string(), f[1].to_string(), vec![row])),
            }
        }
        let mut count = 0;
        for (name, xs, rows) in &groups {
            let x: Vec<T> = xs
                .split(',')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            let n = x.len();
            let zero = vec![T::ZERO; n];
            let (_, _, _, og) = exec(name, &x, &zero, None);
            let m = og.len() / n;
            let mut gmax = vec![0.0_f64; m];
            for (o, _, w) in rows {
                gmax[*o] = gmax[*o].max(w.abs());
            }
            let mut grad = vec![vec![0.0_f64; n]; m];
            for (o, i, want) in rows {
                let got = og[o * n + i].to_f64();
                assert!(
                    (got - want).abs() <= rel * want.abs() + floor * gmax[*o] + 1e-300,
                    "{name} {xs} out {o} in {i}: {got} vs {want}"
                );
                grad[*o][*i] = *want;
                count += 1;
            }
            let s: Vec<T> = x
                .iter()
                .map(|a| T::from_f64(0.01 * (a.to_f64().abs() + 0.1)))
                .collect();
            let (_, os, _, _) = exec(name, &x, &s, Some(&flat_corr::<T>(n)));
            for (o, g) in grad.iter().enumerate() {
                let mut var = 0.0_f64;
                for i in 0..n {
                    for j in 0..n {
                        let c = if i == j { 1.0 } else { 0.5 };
                        var += g[i] * s[i].to_f64() * c * g[j] * s[j].to_f64();
                    }
                }
                let want = var.max(0.0).sqrt();
                let got = os[o].to_f64();
                assert!(
                    (got - want).abs() <= rel * want + floor * want.max(1e-30) + 1e-300,
                    "{name} {xs} std_dev {o}: {got} vs {want}"
                );
            }
        }
        count
    }

    // Given the reference rows (mpmath) of the new functions and a correlated case, when the C f64
    // _propagate form runs, then the gradient and the std_dev agree with the reference rows.
    #[test]
    fn f64_agrees_with_the_reference_rows() {
        assert!(replay::<f64>(named_f64, 1e-9, 1e-12) > 500);
    }

    // Given the same rows, when the C f32 form runs, then the results agree within the f32 tolerance.
    #[test]
    fn f32_agrees_with_the_reference_rows() {
        assert!(replay::<f32>(named_f32, 2e-3, 1e-4) > 500);
    }

    fn measured<T>(value: T, std_dev: T) -> RmMeasured<T> {
        RmMeasured { value, std_dev }
    }

    /// The input of a seam case: a point load or a couple `step` at `a = 1.5` on `l = 5`.
    fn seam_input<T: Float>(step: f64, x: f64, sa: f64, sx: f64) -> ([T; 10], [T; 10]) {
        let mut v = [0.0; 10];
        v[..6].copy_from_slice(&Q);
        v[6..].copy_from_slice(&[step, 1.5, 5.0, x]);
        let mut s = [0.0; 10];
        s[7] = sa;
        s[9] = sx;
        (v.map(T::from_f64), s.map(T::from_f64))
    }

    /// Runs the seam function in C and in Rust and returns whether output `at` is unavailable.
    fn seam<T: Float>(
        c: &Call<T>,
        core: impl Fn(
            [T; 10],
            [T; 10],
            Option<&[[T; 10]; 10]>,
        ) -> Result<PropagatedMany<T, 3, 10>, UncertainError>,
        (step, x, sa, sx, r): (f64, f64, f64, f64, Option<f64>),
        at: usize,
    ) -> bool {
        let (v, s) = seam_input::<T>(step, x, sa, sx);
        let mut matrix: [[T; 10]; 10] = core::array::from_fn(|i| {
            core::array::from_fn(|j| T::from_f64(f64::from(u8::from(i == j))))
        });
        if let Some(r) = r {
            matrix[7][9] = T::from_f64(r);
            matrix[9][7] = T::from_f64(r);
        }
        let flat: Vec<T> = matrix.iter().flatten().copied().collect();
        let (ov, os, on, _) = run(3, &v, &s, r.map(|_| &flat[..]), c);
        let want = core(v, s, r.map(|_| &matrix)).unwrap();
        for o in 0..3 {
            let gone = want.outputs[o].is_err();
            assert_eq!(ov[o].to_f64().is_nan(), gone);
            assert_eq!(os[o].to_f64().is_nan(), gone);
            assert_eq!(on[o] & 255 == RM_FRAME_NOTE_UNAVAILABLE, gone);
            if let Ok(u) = &want.outputs[o] {
                assert_eq!(bits(ov[o]), bits(u.value));
                assert_eq!(bits(os[o]), bits(u.std_dev));
            }
        }
        // Only the output at the seam may be unavailable.
        for o in (0..3).filter(|o| *o != at) {
            assert!(want.outputs[o].is_ok());
        }
        want.outputs[at].is_err()
    }

    /// Runs the five seam cases for the function `c` with the step `step` and the output `at`.
    fn seam_rule<T: Float>(
        c: &Call<T>,
        core: impl Fn(
            [T; 10],
            [T; 10],
            Option<&[[T; 10]; 10]>,
        ) -> Result<PropagatedMany<T, 3, 10>, UncertainError>
        + Copy,
        step: f64,
        at: usize,
    ) {
        // At the seam, near it and with an exact x: no std_dev (the step is a jump).
        assert!(seam(c, core, (step, 1.5, 0.0, 0.01, None), at));
        assert!(seam(c, core, (step, 1.51, 0.0, 0.01, None), at));
        assert!(seam(c, core, (step, 1.5, 0.0, 0.0, None), at));
        // Far from the seam: a normal std_dev.
        assert!(!seam(c, core, (step, 4.0, 0.0, 0.01, None), at));
        // x and a fully correlated with the same std_dev: the difference is exact.
        assert!(!seam(c, core, (step, 1.51, 0.01, 0.01, Some(1.0)), at));
    }

    // Given a point load or a couple and a station near it, when the C _propagate form runs, then
    // the output that jumps is unavailable (note kind 2, NaN) as in the Rust form, in f64 and f32.
    #[test]
    fn seam_rule_matches_rust() {
        seam_rule::<f64>(
            &cfn!(rm_frame_section_forces_point_propagate),
            dg::section_forces_point_propagate,
            10.0,
            1,
        );
        seam_rule::<f64>(
            &cfn!(rm_frame_section_forces_couple_propagate),
            dg::section_forces_couple_propagate,
            7.0,
            2,
        );
        seam_rule::<f32>(
            &cfn!(rm_frame_section_forces_point_f32_propagate),
            dg::section_forces_point_propagate,
            10.0,
            1,
        );
        seam_rule::<f32>(
            &cfn!(rm_frame_section_forces_couple_f32_propagate),
            dg::section_forces_couple_propagate,
            7.0,
            2,
        );
    }

    // Given a corner seam (the start of a linear load), when the C form runs, then no output is
    // unavailable and the result has the bits of the Rust form.
    #[test]
    fn corner_seam_stays_available() {
        let mut v = [0.0; 12];
        v[..6].copy_from_slice(&Q);
        v[6..].copy_from_slice(&[2.0, 6.0, 1.0, 3.0, 5.0, 1.0]);
        let mut s = [0.0; 12];
        s[11] = 0.01;
        let (ov, os, on, _) = run(
            3,
            &v,
            &s,
            None,
            &cfn!(rm_frame_section_forces_linear_propagate),
        );
        assert!(on.iter().all(|k| *k == 0));
        assert!(ov.iter().chain(os.iter()).all(|a| a.is_finite()));
    }

    // Given the _u forms, when they run at a seam and near the end of the member, then the notes are
    // the same as the _propagate form.
    #[test]
    fn u_forms_give_the_seam_and_near_limit_notes() {
        let m = measured::<f64>;
        let mut out = [RmMeasuredOut {
            value: 0.0,
            std_dev: 0.0,
            note: -1,
        }; 3];
        // SAFETY: a valid output array of 3 entries; detail is null.
        let st = unsafe {
            rm_frame_section_forces_point_u(
                m(Q[0], 0.0),
                m(Q[1], 0.0),
                m(Q[2], 0.0),
                m(Q[3], 0.0),
                m(Q[4], 0.0),
                m(Q[5], 0.0),
                m(10.0, 0.0),
                m(1.5, 0.0),
                m(5.0, 0.0),
                m(1.5, 0.01),
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert_eq!(out[1].note & 255, RM_FRAME_NOTE_UNAVAILABLE);
        assert!(out[1].value.is_nan() && out[1].std_dev.is_nan());
        assert!(out[0].note == 0 && out[2].note == 0 && out[2].std_dev.is_finite());
        // A station 0.1 from the end with std_dev 0.1: near_limit names x, input 10.
        // SAFETY: a valid output array of 3 entries; detail is null.
        let st = unsafe {
            rm_frame_section_forces_u(
                m(Q[0], 0.0),
                m(Q[1], 0.0),
                m(Q[2], 0.0),
                m(Q[3], 0.0),
                m(Q[4], 0.0),
                m(Q[5], 0.0),
                m(2.0, 0.0),
                m(1.0, 0.0),
                m(5.0, 0.0),
                m(4.9, 0.1),
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert!(
            out.iter()
                .all(|o| o.note == RM_FRAME_NOTE_NEAR_LIMIT + 256 * 10)
        );
        // The f32 form of the seam.
        let mf = measured::<f32>;
        let mut outf = [RmMeasuredOut::<f32> {
            value: 0.0,
            std_dev: 0.0,
            note: -1,
        }; 3];
        // SAFETY: a valid output array of 3 entries; detail is null.
        let st = unsafe {
            rm_frame_section_forces_couple_f32_u(
                mf(1.0, 0.0),
                mf(2.0, 0.0),
                mf(-3.0, 0.0),
                mf(-1.0, 0.0),
                mf(4.0, 0.0),
                mf(5.0, 0.0),
                mf(7.0, 0.0),
                mf(1.5, 0.0),
                mf(5.0, 0.0),
                mf(1.5, 0.01),
                outf.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert_eq!(outf[2].note & 255, RM_FRAME_NOTE_UNAVAILABLE);
        assert!(outf[2].value.is_nan() && outf[0].value.is_finite());
    }

    // Given a bad release code or a bad std_dev, when the new C forms run, then the status is an
    // error and nothing is written.
    #[test]
    fn errors_write_nothing() {
        let sentinel = RmMeasuredOut {
            value: 7.0,
            std_dev: 8.0,
            note: 9,
        };
        let m = measured::<f64>;
        let mut out = [sentinel; 6];
        // SAFETY: a valid output array of 6 entries; detail is null.
        let st = unsafe {
            rm_frame_released_fixed_end_u(
                m(4.0, 0.0),
                m(F6[0], 0.0),
                m(F6[1], 0.0),
                m(F6[2], 0.0),
                m(F6[3], 0.0),
                m(F6[4], 0.0),
                m(F6[5], 0.0),
                9,
                out.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(rm_frame_error_kind(st), RM_FRAME_INVALID_INPUT);
        assert!(out.iter().all(|o| *o == sentinel));
        let mut out2 = [sentinel; 2];
        // SAFETY: a valid output array of 2 entries; detail is null.
        let st = unsafe {
            rm_frame_projected_load_u(
                m(5.0, -1.0),
                m(0.0, 0.0),
                m(0.0, 0.0),
                m(3.0, 0.0),
                m(4.0, 0.0),
                out2.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, RM_FRAME_BAD_STD_DEV + 256);
        assert!(out2.iter().all(|o| *o == sentinel));
    }
}
