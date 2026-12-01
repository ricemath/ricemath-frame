//! Replay and property tests for thermal forces and distributed load directions.
mod common;

use ricemath_frame::element::frame_local_stiffness;
use ricemath_frame::projection::{local_load, projected_load};
use ricemath_frame::thermal::fef_thermal;
use ricemath_frame::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("fef_thermal", |a| {
        fef_thermal(a[1], a[2], a[3], a[4], a[5], a[6], a[7]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (26, 2, 18));
    let r = common::replay::<T, _>("local_load", |a| {
        local_load(a[1], a[2], [a[3], a[4]], [a[5], a[6]]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (9, 1, 7));
    let r = common::replay::<T, _>("projected_load", |a| {
        projected_load(a[1], [a[2], a[3]], [a[4], a[5]]).map(|v| common::at(v, a[0]))
    });
    assert_eq!(r.counts(), (11, 1, 10));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn close(actual: f64, expected: f64, ulps: u64) {
    assert!(
        actual.to_bits().abs_diff(expected.to_bits()) <= ulps,
        "{actual} != {expected} within {ulps} ulps"
    );
}

fn zero(value: f64) {
    assert_eq!(value.abs().to_bits(), 0.0_f64.to_bits());
}

#[test]
fn thermal_components_and_superposition() {
    let (e, a, i, alpha, depth) = (210.0, 0.7, 0.03, 0.000_012, 0.4);
    for dt in [-23.0_f64, 0.0, 37.0] {
        for gradient in [-12.0_f64, 0.0, 19.0] {
            let uniform = fef_thermal(e, a, i, alpha, dt, 0.0, depth).unwrap();
            let bending = fef_thermal(e, a, i, alpha, 0.0, gradient, depth).unwrap();
            let both = fef_thermal(e, a, i, alpha, dt, gradient, depth).unwrap();
            for entry in [1, 2, 4, 5] {
                zero(uniform[entry]);
            }
            for entry in [0, 1, 3, 4] {
                zero(bending[entry]);
            }
            close(uniform[3], -uniform[0], 0);
            close(uniform[0].abs(), e * a * alpha * dt.abs(), 8);
            close(bending[5], -bending[2], 0);
            close(bending[2].abs(), e * i * alpha * gradient.abs() / depth, 8);
            for ((sum, axial), moment) in both.into_iter().zip(uniform).zip(bending) {
                close(sum, axial + moment, 8);
            }
        }
    }
}

#[test]
fn thermal_forces_hold_free_expansion_and_curvature() {
    let (e, a, i, alpha, dt, gradient, depth, length) =
        (128.0, 0.5, 0.25, 0.125, 2.0, 4.0, 2.0, 4.0);
    let curvature = alpha * gradient / depth;
    let free = [
        0.0,
        0.0,
        0.0,
        alpha * dt * length,
        -curvature * length * length / 2.0,
        -curvature * length,
    ];
    let stiffness = frame_local_stiffness(e, a, i, length).unwrap();
    let forces = fef_thermal(e, a, i, alpha, dt, gradient, depth).unwrap();
    for (row, force) in stiffness.into_iter().zip(forces) {
        let resisting: f64 = row.into_iter().zip(free).map(|(k, u)| -k * u).sum();
        close(force.abs(), resisting.abs(), 8);
        if force.abs() > 0.0 {
            close(force, resisting, 8);
        }
    }
}

#[test]
fn local_rotation_preserves_load_length() {
    for end in [
        [3.0_f64, 4.0],
        [-3.0, 4.0],
        [0.0, -5.0],
        [5.0, 0.0],
        [1e20, 1e20],
    ] {
        for [qx, qy] in [[3.0_f64, -7.0], [0.0, 0.0], [-11.0, 2.0]] {
            let [wx, wy] = local_load(qx, qy, [0.0, 0.0], end).unwrap();
            close(wx.hypot(wy), qx.hypot(qy), 4);
        }
    }
}

#[test]
fn projected_load_preserves_total_vertical_load() {
    for end in [[0.0_f64, 5.0], [0.0, -5.0]] {
        for value in projected_load(-10.0, [0.0, 0.0], end).unwrap() {
            zero(value);
        }
    }
    for end in [[3.0_f64, 4.0], [-3.0, 4.0], [3.0, -4.0], [-3.0, -4.0]] {
        let [wx, wy] = projected_load(-10.0, [0.0, 0.0], end).unwrap();
        let (c, s) = (end[0] / 5.0, end[1] / 5.0);
        close((s * wx + c * wy) * 5.0, -10.0 * 3.0, 8);
        assert!((c * wx - s * wy).abs() <= 8.0 * f64::EPSILON * 10.0);
    }
}

#[test]
fn invalid_inputs_name_depth_and_end() {
    assert!(matches!(
        fef_thermal(1.0_f64, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "depth", .. })
    ));
    assert!(matches!(
        local_load(1.0_f64, 1.0, [2.0, 3.0], [2.0, 3.0]),
        Err(Error::InvalidInput { name: "end", .. })
    ));
    assert!(matches!(
        projected_load(1.0_f64, [2.0, 3.0], [2.0, 3.0]),
        Err(Error::InvalidInput { name: "end", .. })
    ));
}

#[test]
fn input_checks_follow_signature_order_and_reject_overflow() {
    for (index, name) in ["e", "a", "i", "alpha", "dt", "dt_grad", "depth"]
        .into_iter()
        .enumerate()
    {
        let mut args = [1.0_f64; 7];
        // Later invalid arguments must not hide the first invalid argument.
        for value in args.iter_mut().skip(index) {
            *value = f64::NAN;
        }
        assert!(matches!(
            fef_thermal(args[0], args[1], args[2], args[3], args[4], args[5], args[6]),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name
        ));
    }
    for (result, expected) in [
        (
            local_load(f64::NAN, f64::NAN, [f64::NAN; 2], [f64::NAN; 2]),
            "qx",
        ),
        (
            local_load(1.0, f64::NAN, [f64::NAN; 2], [f64::NAN; 2]),
            "qy",
        ),
        (local_load(1.0, 1.0, [f64::NAN; 2], [f64::NAN; 2]), "start"),
        (local_load(1.0, 1.0, [0.0; 2], [f64::NAN; 2]), "end"),
        (projected_load(f64::NAN, [f64::NAN; 2], [f64::NAN; 2]), "qy"),
        (projected_load(1.0, [f64::NAN; 2], [f64::NAN; 2]), "start"),
        (projected_load(1.0, [0.0; 2], [f64::NAN; 2]), "end"),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
    assert!(matches!(
        fef_thermal(f32::MAX, 2.0, 1.0, 1.0, 1.0, 0.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        local_load(f32::MAX, f32::MAX, [0.0; 2], [1.0, 1.0]),
        Err(Error::NoValue { .. })
    ));
}
