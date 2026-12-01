//! Tests of the fixed-end forces of a linearly varying transverse load and of axial loads:
//! the replay of every fixture row (routes O, X and P) and the properties of route P.

mod common;

use ricemath_frame::varying::{fef_axial_point, fef_axial_uniform, fef_linear};
use ricemath_frame::{Error, Float};

fn linear<T: Float>(a: &[T]) -> Result<T, Error> {
    fef_linear(a[1], a[2], a[3], a[4], a[5]).map(|v| common::at(v, a[0]))
}

fn axial_uniform<T: Float>(a: &[T]) -> Result<T, Error> {
    fef_axial_uniform(a[1], a[2]).map(|v| common::at(v, a[0]))
}

fn axial_point<T: Float>(a: &[T]) -> Result<T, Error> {
    fef_axial_point(a[1], a[2], a[3]).map(|v| common::at(v, a[0]))
}

#[test]
fn fef_linear_replays_f64() {
    let r = common::replay::<f64, _>("fef_linear", linear);
    assert_eq!(r.counts(), (38, 2, 36));
}

#[test]
fn fef_linear_replays_f32() {
    let r = common::replay::<f32, _>("fef_linear", linear);
    assert_eq!(r.counts(), (38, 2, 36));
}

#[test]
fn fef_axial_uniform_replays_f64() {
    let r = common::replay::<f64, _>("fef_axial_uniform", axial_uniform);
    assert_eq!(r.counts(), (19, 1, 18));
}

#[test]
fn fef_axial_uniform_replays_f32() {
    let r = common::replay::<f32, _>("fef_axial_uniform", axial_uniform);
    assert_eq!(r.counts(), (19, 1, 18));
}

#[test]
fn fef_axial_point_replays_f64() {
    let r = common::replay::<f64, _>("fef_axial_point", axial_point);
    assert_eq!(r.counts(), (43, 1, 36));
}

#[test]
fn fef_axial_point_replays_f32() {
    let r = common::replay::<f32, _>("fef_axial_point", axial_point);
    assert_eq!(r.counts(), (43, 1, 36));
}

/// `|diff|` is at most `n` ulps at the magnitude of `scale` (0 when `scale` is zero).
fn within_ulps(diff: f64, scale: f64, n: u32) -> bool {
    let mag = scale.abs();
    if mag.to_bits() == 0 {
        return diff.abs().to_bits() == 0;
    }
    let spacing = f64::from_bits(mag.to_bits() + 1) - mag;
    diff.abs() <= spacing * f64::from(n)
}

fn largest(terms: &[f64]) -> f64 {
    terms.iter().fold(0.0_f64, |m, v| m.max(v.abs()))
}

/// Moment about the start of a linear load from `w1` at `a` to `w2` at `b`.
fn load_moment(w1: f64, w2: f64, a: f64, b: f64) -> f64 {
    let span = b - a;
    span * (a * (w1 + w2) / 2.0 + span * (w1 + 2.0 * w2) / 6.0)
}

fn add(left: [f64; 6], right: [f64; 6]) -> [f64; 6] {
    let mut out = [0.0; 6];
    for i in 0..6 {
        out[i] = left[i] + right[i];
    }
    out
}

/// Route P: vertical equilibrium and moment equilibrium about the start.
#[test]
fn linear_load_is_in_equilibrium() {
    let cases = [
        (12.0, 12.0, 0.0, 6.0, 6.0),
        (0.0, 9.0, 0.0, 4.0, 4.0),
        (9.0, 0.0, 0.0, 4.0, 4.0),
        (-5.0, -10.0, 1.0, 4.0, 5.0),
        (3.0, 7.0, 1.0, 1.0 + 2.0_f64.powi(-18), 2.0),
        (4.0, -2.0, 0.5, 2.5, 3.0),
        (1.0, 1.0, 3.0, 4.0, 4.0),
        (-8.0, 2.0, 0.0, 1.0, 8.0),
    ];
    for (w1, w2, a, b, l) in cases {
        let f = fef_linear(w1, w2, a, b, l).unwrap();
        let shear = -((w1 + w2) * (b - a) / 2.0);
        assert!(
            within_ulps(f[1] + f[4] - shear, largest(&[f[1], f[4], shear]), 16),
            "shear {w1} {w2} {a} {b} {l}: {f:?}"
        );
        let moment = load_moment(w1, w2, a, b);
        let lever = l * f[4];
        let residual = f[2] + f[5] + lever + moment;
        assert!(
            within_ulps(residual, largest(&[f[2], f[5], lever, moment]), 16),
            "moment {w1} {w2} {a} {b} {l}: {residual:e} {f:?}"
        );
    }
}

/// Route P: the two end axial forces balance the applied axial load.
#[test]
fn axial_loads_are_in_equilibrium() {
    let uniform = [(5.0, 4.0), (-2.5, 10.0), (1.0e-6, 3.0), (-7.0, 0.2)];
    for (n, l) in uniform {
        let f = fef_axial_uniform(n, l).unwrap();
        let total = -(n * l);
        assert!(
            within_ulps(f[0] + f[3] - total, largest(&[f[0], f[3], total]), 16),
            "uniform {n} {l}"
        );
    }
    let point = [
        (12.0, 0.0, 6.0),
        (12.0, 2.5, 6.0),
        (12.0, 6.0, 6.0),
        (-7.0, 0.1, 0.2),
        (3.0, 1.0, 4.0),
    ];
    for (p, a, l) in point {
        let f = fef_axial_point(p, a, l).unwrap();
        let total = -p;
        assert!(
            within_ulps(f[0] + f[3] - total, largest(&[f[0], f[3], total]), 16),
            "point {p} {a} {l}"
        );
    }
}

/// Route P: a triangle plus its mirror is the uniform load, within 8 ulps.
#[test]
fn triangle_plus_mirror_is_uniform() {
    let cases = [
        (6.0, 4.0),
        (-3.5, 8.0),
        (1.0, 1.0),
        (2.0_f64.powi(-18), 2.0),
    ];
    for (w, l) in cases {
        let rise = fef_linear(0.0, w, 0.0, l, l).unwrap();
        let fall = fef_linear(w, 0.0, 0.0, l, l).unwrap();
        let both = fef_linear(w, w, 0.0, l, l).unwrap();
        let sum = add(rise, fall);
        for i in 0..6 {
            let scale = sum[i].abs().max(both[i].abs());
            assert!(
                within_ulps(sum[i] - both[i], scale, 8),
                "{w} {l} [{i}]: {} vs {}",
                sum[i],
                both[i]
            );
        }
    }
}

/// Route P: a point axial load at the start is carried entirely by that end.
#[test]
fn axial_point_at_the_start_is_exact() {
    let p = 12.5_f64;
    let f = fef_axial_point(p, 0.0, 4.0).unwrap();
    assert_eq!(f[0].to_bits(), (-p).to_bits());
    assert_eq!(f[1].to_bits(), 0);
    assert_eq!(f[2].to_bits(), 0);
    // `-(p * (0 / l))` is a signed zero.
    assert_eq!(f[3].abs().to_bits(), 0);
    assert_eq!(f[4].to_bits(), 0);
    assert_eq!(f[5].to_bits(), 0);
}

/// Route P: axial entries of a transverse load, and transverse entries of an axial load, are 0.
#[test]
fn unused_components_are_zero() {
    let transverse: [[f64; 6]; 3] = [
        fef_linear(3.0, -1.5, 0.25, 1.25, 2.0).unwrap(),
        fef_linear(0.0, 4.0, 0.0, 1.0, 1.0).unwrap(),
        fef_linear(-2.0, -2.0, 1.0, 3.0, 4.0).unwrap(),
    ];
    for f in transverse {
        assert_eq!(f[0].to_bits(), 0);
        assert_eq!(f[3].to_bits(), 0);
    }
    let axial: [[f64; 6]; 5] = [
        fef_axial_uniform(-2.5, 10.0).unwrap(),
        fef_axial_uniform(5.0, 4.0).unwrap(),
        fef_axial_point(12.0, 2.5, 6.0).unwrap(),
        fef_axial_point(-7.0, 0.0, 0.2).unwrap(),
        fef_axial_point(8.0, 4.0, 4.0).unwrap(),
    ];
    for f in axial {
        assert_eq!(f[1].to_bits(), 0);
        assert_eq!(f[2].to_bits(), 0);
        assert_eq!(f[4].to_bits(), 0);
        assert_eq!(f[5].to_bits(), 0);
    }
}

fn invalid_name<T>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "novalue",
        Ok(_) => "none",
        Err(_) => "other",
    }
}

/// Route P: a bad bound reports the argument name from the input rules.
#[test]
fn input_errors_name_the_argument() {
    assert_eq!(invalid_name(fef_linear(1.0, 1.0, 0.0, 0.0, 4.0)), "b");
    assert_eq!(invalid_name(fef_linear(1.0, 2.0, 2.0, 1.0, 4.0)), "b");
    assert_eq!(invalid_name(fef_linear(1.0, 2.0, 0.0, 5.0, 4.0)), "b");
    assert_eq!(invalid_name(fef_linear(1.0, 2.0, -0.1, 1.0, 4.0)), "a");
    assert_eq!(invalid_name(fef_axial_point(1.0, -0.5, 4.0)), "a");
    assert_eq!(invalid_name(fef_axial_point(1.0, 3.0, 2.0)), "a");
    assert_eq!(invalid_name(fef_linear(1.0, 2.0, 0.0, 1.0, 0.0)), "l");
    assert_eq!(invalid_name(fef_axial_uniform(1.0, 0.0)), "l");
    assert_eq!(invalid_name(fef_axial_point(1.0, 0.0, 0.0)), "l");
    assert_eq!(
        invalid_name(fef_linear(f64::INFINITY, 1.0, 0.0, 1.0, 4.0)),
        "w1"
    );
    assert_eq!(invalid_name(fef_linear(1.0, f64::NAN, 0.0, 1.0, 4.0)), "w2");
    assert_eq!(invalid_name(fef_axial_uniform(f64::NAN, 4.0)), "n");
    assert_eq!(invalid_name(fef_axial_point(f64::INFINITY, 1.0, 4.0)), "p");
    assert_eq!(invalid_name(fef_linear(1.0, 1.0, 0.0, 1.0, -2.0)), "l");
    assert_eq!(invalid_name(fef_axial_uniform(1.0e300, 1.0e300)), "novalue");
}
