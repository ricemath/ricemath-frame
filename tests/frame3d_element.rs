//! Reference tests for the 3-D element functions (not yet written).
//!
//! Run with `cargo test --features frame3d-reference`. No value is typed from a table: each
//! reference is a closed form of linear beam and bar theory, evaluated here. The mpmath script in
//! `docs/expansion/x43-3-d-frame-analysis.md` ("mpmath script") re-derives the forms (E1 to E3).
//!
//! Axes: local x from start to end, local y in the plane of x and `up`, z = x cross y.
//! End vector: `[u, v, w, rx, ry, rz]` at the start, then at the end.
#![cfg(feature = "frame3d-reference")]

use ricemath_frame::Error;
use ricemath_frame::frame3d::{global_stiffness, local_stiffness, rotation};

const E: f64 = 210e6;
const G: f64 = 80e6;
const A: f64 = 0.01;
const IY: f64 = 2e-5;
const IZ: f64 = 8e-5;
const J: f64 = 1e-5;

fn close(got: f64, want: f64, scale: f64) {
    assert!(
        (got - want).abs() <= 1e-12 * scale,
        "got {got}, want {want}"
    );
}

#[test]
fn local_stiffness_matches_closed_forms() {
    let l: f64 = 3.0;
    let k = local_stiffness(E, G, A, IY, IZ, J, l).unwrap();
    let scale = E * A / l;
    // Source E1: bar EA/L, shaft GJ/L (mpmath script).
    close(k[0][0], E * A / l, scale);
    close(k[0][6], -E * A / l, scale);
    close(k[3][3], G * J / l, scale);
    close(k[3][9], -G * J / l, scale);
    // Source E2: bending in x-y with Iz (mpmath script).
    close(k[1][1], 12.0 * E * IZ / l.powi(3), scale);
    close(k[1][5], 6.0 * E * IZ / l.powi(2), scale);
    close(k[5][5], 4.0 * E * IZ / l, scale);
    close(k[5][11], 2.0 * E * IZ / l, scale);
    // Source E2: bending in x-z with Iy; ry = -dw/dx, so the coupling is negative.
    close(k[2][2], 12.0 * E * IY / l.powi(3), scale);
    close(k[2][4], -6.0 * E * IY / l.powi(2), scale);
    close(k[4][4], 4.0 * E * IY / l, scale);
    close(k[4][10], 2.0 * E * IY / l, scale);
    for (i, row) in k.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            close(*value, k[j][i], scale);
        }
    }
}

#[test]
fn rotation_of_vertical_and_skew_members() {
    // Source E3: unit vectors and cross product (mpmath script).
    let r = rotation([0.0, 0.0, 0.0], [0.0, 0.0, 5.0], [1.0, 0.0, 0.0]).unwrap();
    let want = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for (got, want) in r.iter().flatten().zip(want.iter().flatten()) {
        close(*got, *want, 1.0);
    }
    let r = rotation([1.0, 2.0, 3.0], [3.0, 5.0, 9.0], [3.0, -6.0, 2.0]).unwrap();
    let want = [[2.0, 3.0, 6.0], [3.0, -6.0, 2.0], [6.0, 2.0, -3.0]];
    for (got, want) in r.iter().flatten().zip(want.iter().flatten()) {
        close(*got, *want / 7.0, 1.0);
    }
}

#[test]
fn global_stiffness_of_skew_member_follows_local_axes() {
    let (start, end, up) = ([1.0, 2.0, 3.0], [3.0, 5.0, 9.0], [3.0, -6.0, 2.0]);
    let k = global_stiffness(E, G, A, IY, IZ, J, start, end, up).unwrap();
    let l: f64 = 7.0;
    let scale = E * A / l;
    // Source E3: the local axes of this member; E1 and E2: the stiffness along each axis.
    let axes = [
        ([2.0, 3.0, 6.0], E * A / l),
        ([3.0, -6.0, 2.0], 12.0 * E * IZ / l.powi(3)),
        ([6.0, 2.0, -3.0], 12.0 * E * IY / l.powi(3)),
    ];
    for (axis, stiffness) in axes {
        for row in 0..3 {
            let force: f64 = (0..3).map(|c| k[6 + row][6 + c] * axis[c] / 7.0).sum();
            close(force, stiffness * axis[row] / 7.0, scale);
        }
    }
    // Source: statics, a rigid translation gives no force.
    for row in &k {
        for c in 0..3 {
            close(row[c] + row[6 + c], 0.0, scale);
        }
    }
}

#[test]
fn zero_length_member_and_parallel_up_are_refused() {
    let p = [1.0, 1.0, 1.0];
    let up = [0.0, 1.0, 0.0];
    assert!(matches!(
        local_stiffness(E, G, A, IY, IZ, J, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        global_stiffness(E, G, A, IY, IZ, J, p, p, up),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        rotation([0.0, 0.0, 0.0], [0.0, 2.0, 0.0], up),
        Err(Error::InvalidInput { .. })
    ));
}
