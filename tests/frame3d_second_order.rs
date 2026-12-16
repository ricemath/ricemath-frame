//! Reference tests for 3-D P-Delta and load combinations (not yet written).
//!
//! Run with `cargo test --features frame3d-reference`. No value is typed from a table: the
//! P-Delta references are the exact solutions of the beam-column equation, evaluated here; the
//! mpmath script in `docs/expansion/x43-3-d-frame-analysis.md` solves the equation (P1).
//! The load factors are test numbers, not the factors of any standard.
#![cfg(feature = "frame3d-reference")]

use ricemath_frame::frame3d::{
    Frame3, Member3, NodalLoad3, Support3, combine, solve, solve_p_delta,
};
use ricemath_frame::{Error, work_len};

const E: f64 = 210e6;
const IY: f64 = 2e-5;
const IZ: f64 = 8e-5;
const L: f64 = 3.0;
const PARTS: usize = 4;
const DOFS: usize = 6 * (PARTS + 1);

/// A cantilever along X in four equal parts, with one tip load.
fn cantilever(tip: [f64; 6], second_order: bool) -> Vec<f64> {
    let nodes: [[f64; 3]; PARTS + 1] =
        core::array::from_fn(|i| [L * i as f64 / PARTS as f64, 0.0, 0.0]);
    let members: [Member3<f64>; PARTS] = core::array::from_fn(|i| Member3 {
        start: i,
        end: i + 1,
        e: E,
        g: 80e6,
        area: 0.01,
        iy: IY,
        iz: IZ,
        j: 1e-5,
        up: [0.0, 1.0, 0.0],
        release: [false; 12],
    });
    let supports = [Support3 {
        node: 0,
        fixed: [true; 6],
        spring: [0.0; 6],
    }];
    let loads = [NodalLoad3 {
        node: PARTS,
        load: tip,
    }];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut work = vec![0.0; work_len(DOFS)];
    let (mut disp, mut react) = (vec![0.0; DOFS], vec![0.0; DOFS]);
    if second_order {
        let mut axial = [0.0; PARTS];
        solve_p_delta(
            &frame, 30, 1e-12, &mut axial, &mut work, &mut disp, &mut react,
        )
        .unwrap();
    } else {
        solve(&frame, &mut work, &mut disp, &mut react).unwrap();
    }
    disp
}

fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

/// Axial force of 0.3 of the smaller Euler load of the cantilever (a test number).
fn axial_load() -> f64 {
    0.3 * core::f64::consts::PI.powi(2) * E * IY / (4.0 * L * L)
}

#[test]
fn p_delta_compression_amplifies_both_bending_planes() {
    let (p, hy, hz) = (axial_load(), 4.0, 3.0);
    let disp = cantilever([-p, hy, hz, 0.0, 0.0, 0.0], true);
    // Source P1: H (tan kL - kL) / (P k), k = sqrt(P / EI) (mpmath script).
    for (dof, h, i) in [(1, hy, IZ), (2, hz, IY)] {
        let k = (p / (E * i)).sqrt();
        let want = h * ((k * L).tan() - k * L) / (p * k);
        // Four cubic parts: the discretisation error is below 1e-4.
        close(disp[6 * PARTS + dof], want, 1e-4);
    }
}

#[test]
fn p_delta_tension_stiffens() {
    let (p, h) = (axial_load(), 4.0);
    let disp = cantilever([p, h, 0.0, 0.0, 0.0, 0.0], true);
    // Source P1: H (kL - tanh kL) / (P k) (mpmath script).
    let k = (p / (E * IZ)).sqrt();
    let want = h * (k * L - (k * L).tanh()) / (p * k);
    close(disp[6 * PARTS + 1], want, 1e-4);
}

#[test]
fn combination_equals_solution_of_combined_loads() {
    let dead = [0.0, -10.0, 0.0, 0.0, 0.0, 0.0];
    let wind = [0.0, 0.0, 4.0, 1.0, 0.0, 0.0];
    let factors = [1.5, -0.5];
    let a = cantilever(dead, false);
    let b = cantilever(wind, false);
    let mut out = vec![0.0; DOFS];
    combine(&[&a, &b], &factors, &mut out).unwrap();
    // Source: superposition in linear statics (first order only).
    let both = core::array::from_fn(|i| factors[0] * dead[i] + factors[1] * wind[i]);
    let want = cantilever(both, false);
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (got, want) in out.iter().zip(&want) {
        assert!((got - want).abs() <= 1e-9 * scale);
    }
}

#[test]
fn combination_refuses_unequal_lengths() {
    let a = [1.0, 2.0];
    let mut out = [0.0; 2];
    // Source: a sum of vectors needs one factor per case and equal lengths.
    assert!(matches!(
        combine(&[&a, &a[..1]], &[1.0, 1.0], &mut out),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        combine(&[&a], &[1.0, 1.0], &mut out),
        Err(Error::InvalidInput { .. })
    ));
}
