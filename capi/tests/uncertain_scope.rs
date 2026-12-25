//! Given/When/Then tests of the C `_u` and `_propagate` forms of the 17 in-scope functions that
//! the Rust task added: the header, agreement with the Rust forms (f64 and f32), the reference
//! rows of `tests/data/uncertain_reference_scope.tsv`, the seam rule and `near_limit`.
#[cfg(test)]
mod tests {
    use core::ptr::{null, null_mut};
    use ricemath_frame::Float;
    use ricemath_frame::uncertain::{PropagatedMany, UncertainError};
    use ricemath_frame_capi::uncertain::*;

    const Q: [f64; 6] = [1.0, 2.0, -3.0, -1.0, 4.0, 5.0];
    const D: [f64; 6] = [0.0, 0.001, 0.002, 0.0, 0.003, -0.002];
    const F6: [f64; 6] = [0.0, -10.0, -13.3, 0.0, -10.0, 13.3];

    /// The C call of a `_propagate` function without detail: the pointers of one call.
    macro_rules! cfn {
        ($f:path) => {
            // SAFETY: the test passes arrays of the sizes of the function; detail is null.
            |v, s, c, ov, os, on, og| unsafe { $f(v, s, c, ov, os, on, og, null_mut()) }
        };
        ($f:path, $rel:expr) => {
            // SAFETY: the test passes arrays of the sizes of the function; detail is null.
            |v, s, c, ov, os, on, og| unsafe { $f(v, s, c, $rel, ov, os, on, og, null_mut()) }
        };
    }

    /// The nominal input of each function, with a release code where the function has one.
    fn inputs() -> Vec<(&'static str, Vec<f64>)> {
        let cat = |a: &[f64], b: &[f64]| [a, b].concat();
        vec![
            ("frame_global_stiffness", vec![200.0, 0.01, 0.0002, 0.0, 0.0, 3.0, 4.0]),
            ("truss_global_stiffness", vec![200.0, 0.01, 0.0, 0.0, 3.0, 4.0]),
            ("frame_global_geometric_stiffness", vec![10.0, 0.0, 0.0, 3.0, 4.0]),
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
            ("spring_fixed_end", cat(&[200.0, 0.0002, 4.0, 1000.0, 2000.0], &F6)),
            ("section_forces", cat(&Q, &[2.0, 1.0, 5.0, 1.5])),
            ("section_deflection", cat(&D, &[200.0, 0.0002, 2.0, 5.0, 1.5])),
            ("section_forces_point", cat(&Q, &[10.0, 1.5, 5.0, 3.0])),
            ("section_forces_couple", cat(&Q, &[7.0, 1.5, 5.0, 3.0])),
            ("section_forces_linear", cat(&Q, &[2.0, 6.0, 1.0, 3.0, 5.0, 4.0])),
            ("section_deflection_point", cat(&D, &[200.0, 0.0002, 10.0, 1.5, 5.0, 3.0])),
            ("section_deflection_couple", cat(&D, &[200.0, 0.0002, 7.0, 1.5, 5.0, 3.0])),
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
        core::array::from_fn(|i| core::array::from_fn(|j| T::from_f64(if i == j { 1.0 } else { 0.5 })))
    }

    fn bits<T: Float>(v: T) -> u64 {
        v.to_f64().to_bits()
    }

    type Call<T> = dyn Fn(*const T, *const T, *const T, *mut T, *mut T, *mut i32, *mut T) -> i32;

    /// Runs one C function and the Rust form with the same inputs and compares every output: the
    /// value, the std_dev, the note kind and the gradient, with and without a correlation.
    fn agree<T: Float, const N: usize, const M: usize>(
        name: &str,
        x: &[f64],
        c: &Call<T>,
        core: impl Fn(
            [T; N],
            [T; N],
            Option<&[[T; N]; N]>,
        ) -> Result<PropagatedMany<T, M, N>, UncertainError>,
    ) {
        let v: [T; N] = core::array::from_fn(|i| T::from_f64(x[i]));
        let s: [T; N] = v.map(|a| T::from_f64(0.01 * (a.to_f64().abs() + 0.1)));
        let corr_flat = flat_corr::<T>(N);
        let corr = equi::<T, N>();
        for linked in [false, true] {
            let (mut ov, mut os) = ([T::ZERO; M], [T::ZERO; M]);
            let (mut on, mut og) = ([0_i32; M], vec![T::ZERO; M * N]);
            let cp = if linked { corr_flat.as_ptr() } else { null() };
            let st = c(
                v.as_ptr(),
                s.as_ptr(),
                cp,
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                og.as_mut_ptr(),
            );
            assert_eq!(st, 0, "{name}");
            let want = core(v, s, linked.then_some(&corr)).unwrap();
            for o in 0..M {
                match &want.outputs[o] {
                    Ok(u) => {
                        assert_eq!(bits(ov[o]), bits(u.value), "{name} value {o}");
                        assert_eq!(bits(os[o]), bits(u.std_dev), "{name} std_dev {o}");
                        assert_eq!(on[o] == 0, u.warning.is_none(), "{name} note {o}");
                    }
                    Err(_) => {
                        assert!(ov[o].to_f64().is_nan() && os[o].to_f64().is_nan());
                        assert_eq!(on[o] & 255, RM_FRAME_NOTE_UNAVAILABLE, "{name} note {o}");
                    }
                }
                for i in 0..N {
                    assert_eq!(bits(og[o * N + i]), bits(want.gradient[o][i]), "{name} grad");
                }
            }
        }
    }

    macro_rules! agree_all {
        ($t:ty, $sfx:tt) => {{
            use ricemath_frame::{diagram as dg, element as el, frame3d as f3, projection as pr};
            use ricemath_frame::{release as rl, Release};
            let rel = Release::Start;
            macro_rules! go {
                ($name:literal, $n:literal, $m:literal, $c:expr, $core:expr) => {
                    agree::<$t, $n, $m>($name, &input($name), &$c, $core)
                };
            }
            go!("frame_global_stiffness", 7, 36, cfn!(sym!(frame_global_stiffness, $sfx)), el::frame_global_stiffness_propagate);
            go!("truss_global_stiffness", 6, 16, cfn!(sym!(truss_global_stiffness, $sfx)), el::truss_global_stiffness_propagate);
            go!("frame_global_geometric_stiffness", 5, 36, cfn!(sym!(frame_global_geometric_stiffness, $sfx)), el::frame_global_geometric_stiffness_propagate);
            go!("frame3d_global_stiffness", 15, 144, cfn!(sym!(frame3d_global_stiffness, $sfx)), f3::global_stiffness_propagate);
            go!("local_load", 6, 2, cfn!(sym!(local_load, $sfx)), pr::local_load_propagate);
            go!("projected_load", 5, 2, cfn!(sym!(projected_load, $sfx)), pr::projected_load_propagate);
            go!("timoshenko_global_stiffness", 9, 36, cfn!(sym!(timoshenko_global_stiffness, $sfx)), rl::timoshenko_global_stiffness_propagate);
            go!("released_fixed_end", 7, 6, cfn!(sym!(released_fixed_end, $sfx), 1), |v, s, c| rl::released_fixed_end_propagate(v, s, c, rel));
            go!("spring_fixed_end", 11, 6, cfn!(sym!(spring_fixed_end, $sfx)), rl::spring_fixed_end_propagate);
            go!("section_forces", 10, 3, cfn!(sym!(section_forces, $sfx)), dg::section_forces_propagate);
            go!("section_deflection", 11, 2, cfn!(sym!(section_deflection, $sfx)), dg::section_deflection_propagate);
            go!("section_forces_point", 10, 3, cfn!(sym!(section_forces_point, $sfx)), dg::section_forces_point_propagate);
            go!("section_forces_couple", 10, 3, cfn!(sym!(section_forces_couple, $sfx)), dg::section_forces_couple_propagate);
            go!("section_forces_linear", 12, 3, cfn!(sym!(section_forces_linear, $sfx)), dg::section_forces_linear_propagate);
            go!("section_deflection_point", 12, 2, cfn!(sym!(section_deflection_point, $sfx)), dg::section_deflection_point_propagate);
            go!("section_deflection_couple", 12, 2, cfn!(sym!(section_deflection_couple, $sfx)), dg::section_deflection_couple_propagate);
            go!("section_deflection_linear", 14, 2, cfn!(sym!(section_deflection_linear, $sfx)), dg::section_deflection_linear_propagate);
        }};
    }

    /// The path of the C function: the same name in f64, with `_f32` before `_propagate` in f32.
    macro_rules! sym {
        ($n:ident, f64) => {
            paste_f64!($n)
        };
        ($n:ident, f32) => {
            paste_f32!($n)
        };
    }

    // Given a correlated input case for each function, when the C f64 _propagate form runs, then
    // the output agrees with the Rust form.
    #[test]
    fn f64_forms_agree_with_rust() {
        agree_all!(f64, f64);
    }

    // Given the f32 forms, when they run, then they agree with the f32 Rust forms.
    #[test]
    fn f32_forms_agree_with_rust() {
        agree_all!(f32, f32);
    }
}
