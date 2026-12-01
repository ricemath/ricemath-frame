//! Fixed-end force replay (routes O, X, P) and equilibrium properties.
mod common;

use ricemath_frame::fixed_end::{fef_couple, fef_partial_uniform, fef_point, fef_uniform};
use ricemath_frame::{Error, Float};

fn replay<T: Float>(uniform: (usize, usize, usize)) {
    assert_eq!(
        common::replay::<T, _>("fef_uniform", |a| fef_uniform(a[1], a[2])
            .map(|v| common::at(v, a[0])))
        .counts(),
        uniform
    );
    assert_eq!(
        common::replay::<T, _>("fef_partial_uniform", |a| fef_partial_uniform(
            a[1], a[2], a[3], a[4]
        )
        .map(|v| common::at(v, a[0])))
        .counts(),
        (39, 3, 36)
    );
    assert_eq!(
        common::replay::<T, _>("fef_point", |a| fef_point(a[1], a[2], a[3])
            .map(|v| common::at(v, a[0])))
        .counts(),
        (44, 2, 40)
    );
    assert_eq!(
        common::replay::<T, _>("fef_couple", |a| fef_couple(a[1], a[2], a[3])
            .map(|v| common::at(v, a[0])))
        .counts(),
        (31, 1, 30)
    );
}

#[test]
fn replays_f64() {
    replay::<f64>((32, 2, 30));
}

#[test]
fn replays_f32() {
    replay::<f32>((27, 3, 24));
}

fn ulp(scale: f64) -> f64 {
    let scale = scale.abs();
    f64::from_bits(scale.to_bits() + 1) - scale
}

fn balance(v: [f64; 6], l: f64, load: f64, moment: f64) {
    let [n1, v1, m1, n2, v2, m2] = v;
    assert_eq!(n1.to_bits(), 0);
    assert_eq!(n2.to_bits(), 0);
    let force_scale = v1.abs().max(v2.abs()).max(load.abs());
    assert!((v1 + v2 + load).abs() <= 16.0 * ulp(force_scale));
    let moment_scale = m1.abs().max(m2.abs()).max((l * v2).abs()).max(moment.abs());
    assert!((m1 + m2 + l * v2 + moment).abs() <= 16.0 * ulp(moment_scale));
}

#[test]
fn equilibrium_for_each_load() {
    for (q, a, b, l) in [
        (3.0, 0.2, 1.7, 2.0),
        (-7.0, 2.0, 5.0, 8.0),
        (0.25, 0.0, 0.5, 0.5),
    ] {
        balance(fef_uniform(q, l).unwrap(), l, q * l, q * l * l / 2.0);
        let total = q * (b - a);
        balance(
            fef_partial_uniform(q, a, b, l).unwrap(),
            l,
            total,
            total * (a + b) / 2.0,
        );
        balance(fef_point(q, a, l).unwrap(), l, q, q * a);
        balance(fef_couple(q, a, l).unwrap(), l, 0.0, q);
    }
}

#[test]
fn partial_loads_cover_and_split_whole() {
    for (w, l) in [(3.0_f64, 2.0), (-7.0, 8.0), (0.25, 0.5)] {
        let whole = fef_uniform(w, l).unwrap();
        let partial = fef_partial_uniform(w, 0.0, l, l).unwrap();
        let first = fef_partial_uniform(w, 0.0, l / 2.0, l).unwrap();
        let second = fef_partial_uniform(w, l / 2.0, l, l).unwrap();
        for (((expected, actual), left), right) in
            whole.into_iter().zip(partial).zip(first).zip(second)
        {
            assert!((actual - expected).abs() <= 8.0 * ulp(expected));
            assert!((left + right - expected).abs() <= 8.0 * ulp(expected));
        }
    }
}

#[test]
fn point_at_either_end_is_exact() {
    for (p, l) in [(3.0_f64, 2.0), (-7.0, 8.0), (0.25, 0.5)] {
        for (a, expected) in [
            (0.0, [0.0, -p, 0.0, 0.0, 0.0, 0.0]),
            (l, [0.0, 0.0, 0.0, 0.0, -p, 0.0]),
        ] {
            for (v, e) in fef_point(p, a, l).unwrap().into_iter().zip(expected) {
                // Signed zero represents the same exact zero force.
                assert_eq!((v + 0.0).to_bits(), (e + 0.0).to_bits());
            }
        }
    }
}

fn invalid(result: Result<[f64; 6], Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}

#[test]
fn input_errors_and_check_order() {
    invalid(fef_point(1.0, 3.0, 2.0), "a");
    invalid(fef_couple(1.0, 3.0, 2.0), "a");
    invalid(fef_partial_uniform(1.0, 3.0, 4.0, 2.0), "a");
    for b in [0.0, 1.0, 3.0, f64::NAN] {
        invalid(fef_partial_uniform(1.0, 1.0, b, 2.0), "b");
    }
    invalid(fef_uniform(1.0, 0.0), "l");
    invalid(fef_point(1.0, f64::NAN, 0.0), "l");
    invalid(fef_couple(1.0, -1.0, 0.0), "l");
    invalid(fef_partial_uniform(1.0, -1.0, 0.0, 0.0), "l");
    invalid(fef_uniform(f64::NAN, 0.0), "w");
    invalid(fef_partial_uniform(f64::INFINITY, -1.0, 0.0, 0.0), "w");
    invalid(fef_point(f64::INFINITY, -1.0, 0.0), "p");
    invalid(fef_couple(f64::NAN, -1.0, 0.0), "m");
    for a in [-1.0, f64::NAN, f64::INFINITY] {
        invalid(fef_point(1.0, a, 2.0), "a");
        invalid(fef_couple(1.0, a, 2.0), "a");
        invalid(fef_partial_uniform(1.0, a, 1.0, 2.0), "a");
    }
}
