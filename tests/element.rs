//! Tests of the element stiffness matrices: the replay of every fixture row (routes O and X)
//! and the properties of route P (symmetry, rigid body motion, the rotation).

mod common;

use ricemath_frame::element::{
    frame_global_stiffness, frame_local_stiffness, truss_global_stiffness,
};
use ricemath_frame::{Error, Float};

fn local<T: Float>(a: &[T]) -> Result<T, Error> {
    frame_local_stiffness(a[1], a[2], a[3], a[4]).map(|k| common::at2(k, a[0]))
}

fn global<T: Float>(a: &[T]) -> Result<T, Error> {
    frame_global_stiffness(a[1], a[2], a[3], [a[4], a[5]], [a[6], a[7]])
        .map(|k| common::at2(k, a[0]))
}

fn bar<T: Float>(a: &[T]) -> Result<T, Error> {
    truss_global_stiffness(a[1], a[2], [a[3], a[4]], [a[5], a[6]]).map(|k| common::at2(k, a[0]))
}

#[test]
fn frame_local_stiffness_replays_f64() {
    let r = common::replay::<f64, _>("frame_local_stiffness", local);
    assert_eq!(r.counts(), (366, 6, 360));
}

#[test]
fn frame_local_stiffness_replays_f32() {
    let r = common::replay::<f32, _>("frame_local_stiffness", local);
    assert_eq!(r.counts(), (331, 7, 324));
}

#[test]
fn frame_global_stiffness_replays_f64() {
    let r = common::replay::<f64, _>("frame_global_stiffness", global);
    assert_eq!(r.counts(), (436, 4, 416));
}

#[test]
fn frame_global_stiffness_replays_f32() {
    let r = common::replay::<f32, _>("frame_global_stiffness", global);
    assert_eq!(r.counts(), (401, 5, 380));
}

#[test]
fn truss_global_stiffness_replays_f64() {
    let r = common::replay::<f64, _>("truss_global_stiffness", bar);
    assert_eq!(r.counts(), (132, 4, 116));
}

#[test]
fn truss_global_stiffness_replays_f32() {
    let r = common::replay::<f32, _>("truss_global_stiffness", bar);
    assert_eq!(r.counts(), (132, 4, 116));
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

/// Route P: the matrices are symmetric, and a rigid translation gives no end forces.
#[test]
fn symmetric_and_free_of_rigid_body_forces() {
    let k = frame_global_stiffness(2e8_f64, 4e-3, 8e-5, [1.0, 2.0], [-2.0, 6.0]).unwrap();
    for r in 0..6 {
        for c in 0..6 {
            assert_eq!(k[r][c].to_bits(), k[c][r].to_bits(), "({r}, {c})");
        }
        // Translation by (1, 1) of both nodes.
        let f = k[r][0] + k[r][1] + k[r][3] + k[r][4];
        assert!(f.abs() <= 1e-9 * k[0][0].abs().max(k[1][1].abs()), "{f}");
    }
    let t = truss_global_stiffness(70e9_f32, 1.5e-3, [0.0, 0.0], [3.0, 4.0]).unwrap();
    for r in 0..4 {
        let f = t[r][0] + t[r][2];
        assert!(f.abs() <= 1e-6 * t[0][0], "{f}");
    }
}

/// Route P: a member along +x has the global matrix equal to the local matrix, and a rigid
/// rotation of the whole element about the start node gives no end forces.
#[test]
fn rotation_properties() {
    let kl = frame_local_stiffness(3e4_f64, 0.09, 6.75e-4, 3.0).unwrap();
    let kg = frame_global_stiffness(3e4_f64, 0.09, 6.75e-4, [5.0, 1.0], [8.0, 1.0]).unwrap();
    for r in 0..6 {
        for c in 0..6 {
            assert!(rel(kl[r][c], kg[r][c]) < 1e-15, "({r}, {c})");
        }
    }
    // Rigid rotation by a small angle t about the start node of a member from (0, 0) to
    // (3, 4): u = (0, 0, t, -4t, 3t, t).
    let k = frame_global_stiffness(2e8_f64, 4e-3, 8e-5, [0.0, 0.0], [3.0, 4.0]).unwrap();
    for row in &k {
        let f = row[2] - 4.0 * row[3] + 3.0 * row[4] + row[5];
        assert!(f.abs() <= 1e-9 * 1e5, "{f}");
    }
}

/// Route P: a scale of the length by s scales EA/l by 1/s and 12EI/l^3 by 1/s^3 (powers of
/// two are exact).
#[test]
fn length_scaling() {
    let a = frame_local_stiffness(2e8_f64, 4e-3, 8e-5, 4.0).unwrap();
    let b = frame_local_stiffness(2e8_f64, 4e-3, 8e-5, 8.0).unwrap();
    assert!(rel(a[0][0], 2.0 * b[0][0]) < 1e-15);
    assert!(rel(a[1][1], 8.0 * b[1][1]) < 1e-15);
    assert!(rel(a[1][2], 4.0 * b[1][2]) < 1e-15);
    assert!(rel(a[2][2], 2.0 * b[2][2]) < 1e-15);
}

#[test]
fn input_errors_name_the_argument() {
    let name = |r: Result<[[f64; 6]; 6], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(frame_local_stiffness(0.0, 1.0, 1.0, 1.0)), "e");
    assert_eq!(name(frame_local_stiffness(1.0, f64::NAN, 1.0, 1.0)), "a");
    assert_eq!(name(frame_local_stiffness(1.0, 1.0, -1.0, 1.0)), "i");
    assert_eq!(name(frame_local_stiffness(1.0, 1.0, 1.0, 0.0)), "l");
    assert_eq!(
        name(frame_global_stiffness(
            1.0,
            1.0,
            1.0,
            [0.0, 0.0],
            [0.0, 0.0]
        )),
        "end"
    );
    assert_eq!(
        name(frame_global_stiffness(
            1.0,
            1.0,
            1.0,
            [f64::INFINITY, 0.0],
            [0.0, 0.0]
        )),
        "start"
    );
}
