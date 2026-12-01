//! Section result replay (routes O, X and P) and independent mechanical properties.
mod common;

use ricemath_frame::diagram::{section_deflection, section_forces};
use ricemath_frame::{Error, Float};

fn forces<T: Float>(a: &[T]) -> Result<T, Error> {
    section_forces(
        [a[1], a[2], a[3], a[4], a[5], a[6]],
        a[7],
        a[8],
        a[9],
        a[10],
    )
    .map(|v| common::at(v, a[0]))
}

fn deflection<T: Float>(a: &[T]) -> Result<T, Error> {
    section_deflection(
        [a[1], a[2], a[3], a[4], a[5], a[6]],
        a[7],
        a[8],
        a[9],
        a[10],
        a[11],
    )
    .map(|v| common::at(v, a[0]))
}

#[test]
fn section_forces_replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("section_forces", forces).counts(),
        (63, 3, 60)
    );
}

#[test]
fn section_forces_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("section_forces", forces).counts(),
        (63, 3, 60)
    );
}

#[test]
fn section_deflection_replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("section_deflection", deflection).counts(),
        (38, 2, 36)
    );
}

#[test]
fn section_deflection_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("section_deflection", deflection).counts(),
        (38, 2, 36)
    );
}

#[test]
fn start_forces_and_unused_end_forces() {
    let q = [3.0_f64, -7.0, 11.0, 13.0, 17.0, 19.0];
    let start = section_forces(q, -2.0, 4.0, 6.0, 0.0).unwrap();
    for (got, expected) in start.into_iter().zip([-3.0_f64, -7.0, -11.0]) {
        assert_eq!(got.to_bits(), expected.to_bits());
    }
    let mut other = q;
    other[3..].fill(-99.0);
    let original = section_forces(q, -2.0, 4.0, 6.0, 2.5).unwrap();
    let changed = section_forces(other, -2.0, 4.0, 6.0, 2.5).unwrap();
    for (a, b) in original.into_iter().zip(changed) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn moment_derivative_is_midpoint_shear() {
    let l = 7.3;
    let step = l / 1024.0;
    let q = [2.0_f64, 19.0, -3.0, 0.0, 0.0, 0.0];
    for x in [l / 8.0, l / 3.0, 3.0 * l / 4.0] {
        let left = section_forces(q, -2.7, 1.5, l, x).unwrap();
        let right = section_forces(q, -2.7, 1.5, l, x + step).unwrap();
        let midpoint = section_forces(q, -2.7, 1.5, l, x + step / 2.0).unwrap();
        let derivative = (right[2] - left[2]) / step;
        assert!((derivative - midpoint[1]).abs() <= 1e-9 * midpoint[1].abs());
    }
}

fn within_ulps(got: f64, expected: f64, bound: u64) {
    assert_eq!(got.is_sign_negative(), expected.is_sign_negative());
    assert!(
        got.to_bits().abs_diff(expected.to_bits()) <= bound,
        "{got} != {expected}"
    );
}

#[test]
fn simply_supported_midpoint_moment() {
    let (w, l) = (-3.7, 5.3);
    let q = [0.0_f64, -w * l / 2.0, 0.0, 0.0, 0.0, 0.0];
    let result = section_forces(q, w, 0.0, l, l / 2.0).unwrap();
    within_ulps(result[2], -w * l * l / 8.0, 8);
}

#[test]
fn deflection_endpoints_and_fixed_beam_midpoint() {
    let d = [0.7_f64, -1.3, 0.2, -0.9, 2.1, -0.4];
    let (e, i, w, l) = (17.0_f64, 0.3, -2.7, 5.3_f64);
    for (x, expected) in [(0.0, [d[0], d[1]]), (l, [d[3], d[4]])] {
        let result = section_deflection(d, e, i, w, l, x).unwrap();
        for (got, end) in result.into_iter().zip(expected) {
            within_ulps(got, end, 4);
        }
    }
    let result = section_deflection([0.0_f64; 6], e, i, w, l, l / 2.0).unwrap();
    within_ulps(result[1], w * l.powi(4) / (384.0 * e * i), 8);
}

#[test]
fn input_errors_follow_signature_order() {
    let q = [0.0_f64; 6];
    for (w, n, l, x, name) in [
        (f64::NAN, f64::NAN, 0.0, -1.0, "w"),
        (0.0, f64::INFINITY, 0.0, -1.0, "n"),
        (0.0, 0.0, 0.0, -1.0, "l"),
        (0.0, 0.0, 1.0, 2.0, "x"),
        (0.0, 0.0, 1.0, -0.1, "x"),
        (0.0, 0.0, 1.0, f64::NAN, "x"),
    ] {
        assert!(matches!(section_forces(q, w, n, l, x),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name));
    }
    let mut bad = q;
    bad[5] = f64::NAN;
    assert!(matches!(
        section_forces(bad, f64::NAN, 0.0, 0.0, -1.0),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        section_deflection(bad, 0.0, 0.0, f64::NAN, 0.0, -1.0),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    for (e, i, w, l, x, name) in [
        (0.0, 0.0, f64::NAN, 0.0, -1.0, "e"),
        (1.0, 0.0, f64::NAN, 0.0, -1.0, "i"),
        (1.0, 1.0, f64::NAN, 0.0, -1.0, "w"),
        (1.0, 1.0, 0.0, 0.0, -1.0, "l"),
        (1.0, 1.0, 0.0, 1.0, 2.0, "x"),
        (1.0, 1.0, 0.0, 1.0, f64::INFINITY, "x"),
    ] {
        assert!(matches!(section_deflection(q, e, i, w, l, x),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name));
    }
}

#[test]
fn nonfinite_results_are_no_value() {
    assert!(matches!(
        section_forces([0.0_f32; 6], f32::MAX, 0.0, 4.0, 2.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        section_deflection([0.0_f64; 6], f64::MIN_POSITIVE, 0.1, f64::MAX, 4.0, 2.0),
        Err(Error::NoValue { .. })
    ));
}
