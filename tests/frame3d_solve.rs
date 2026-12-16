//! Reference tests for the 3-D frame solver and member results (not yet written).
//!
//! Run with `cargo test --features frame3d-reference`. No value is typed from a table: each
//! reference is a closed form of linear beam, bar and shaft theory or statics, evaluated here.
//! The mpmath script in `docs/expansion/x43-3-d-frame-analysis.md` re-derives S1 to S4.
//!
//! Axes and end vectors as in `tests/frame3d_element.rs`. Member end forces are the forces on
//! the member in local axes. `fef` is the local fixed-end force vector of the unreleased member.
#![cfg(feature = "frame3d-reference")]

use ricemath_frame::frame3d::{
    Frame3, Member3, MemberLoad3, NodalLoad3, Support3, member_end_forces, solve,
};
use ricemath_frame::{Error, work_len};

const E: f64 = 210e6;
const G: f64 = 80e6;
const A: f64 = 0.01;
const IY: f64 = 2e-5;
const IZ: f64 = 8e-5;
const J: f64 = 1e-5;

fn member(start: usize, end: usize, up: [f64; 3]) -> Member3<f64> {
    Member3 {
        start,
        end,
        e: E,
        g: G,
        area: A,
        iy: IY,
        iz: IZ,
        j: J,
        up,
        release: [false; 12],
    }
}

fn fixed(node: usize) -> Support3<f64> {
    Support3 {
        node,
        fixed: [true; 6],
        spring: [0.0; 6],
    }
}

fn run(frame: &Frame3<'_, f64>) -> Result<(Vec<f64>, Vec<f64>), Error> {
    let n = 6 * frame.nodes.len();
    let mut work = vec![0.0; work_len(n)];
    let (mut disp, mut react) = (vec![0.0; n], vec![0.0; n]);
    solve(frame, &mut work, &mut disp, &mut react)?;
    Ok((disp, react))
}

fn close(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len());
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-9 * scale,
            "entry {i}: got {g}, want {w}"
        );
    }
}

#[test]
fn cantilever_displacements_reactions_and_end_forces() {
    let l: f64 = 3.0;
    let (fx, fy, fz, mx) = (7.0, -11.0, 5.0, 2.0);
    let nodes = [[0.0, 0.0, 0.0], [l, 0.0, 0.0]];
    let members = [member(0, 1, [0.0, 1.0, 0.0])];
    let supports = [fixed(0)];
    let loads = [NodalLoad3 {
        node: 1,
        load: [fx, fy, fz, mx, 0.0, 0.0],
    }];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (disp, react) = run(&frame).unwrap();
    // Source S1: FL/EA, PL^3/3EI, PL^2/2EI, TL/GJ (mpmath script).
    close(
        &disp[6..],
        &[
            fx * l / (E * A),
            fy * l.powi(3) / (3.0 * E * IZ),
            fz * l.powi(3) / (3.0 * E * IY),
            mx * l / (G * J),
            -fz * l * l / (2.0 * E * IY),
            fy * l * l / (2.0 * E * IZ),
        ],
    );
    // Source: statics of the cantilever about the fixed end.
    close(&react[..6], &[-fx, -fy, -fz, -mx, fz * l, -fy * l]);
    let mut out = [[0.0; 12]];
    member_end_forces(&frame, &disp, &mut out).unwrap();
    close(
        &out[0],
        &[
            -fx,
            -fy,
            -fz,
            -mx,
            fz * l,
            -fy * l,
            fx,
            fy,
            fz,
            mx,
            0.0,
            0.0,
        ],
    );
}

#[test]
fn right_angle_bent_couples_bending_and_torsion() {
    let (a, b, p): (f64, f64, f64) = (2.0, 1.5, 10.0);
    let nodes = [[0.0, 0.0, 0.0], [a, 0.0, 0.0], [a, 0.0, b]];
    let up = [0.0, 1.0, 0.0];
    let members = [member(0, 1, up), member(1, 2, up)];
    let supports = [fixed(0)];
    let loads = [NodalLoad3 {
        node: 2,
        load: [0.0, -p, 0.0, 0.0, 0.0, 0.0],
    }];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (disp, _) = run(&frame).unwrap();
    // Source S2: unit load method, bending of both legs and torsion of the first (mpmath script).
    let want = -p * ((a.powi(3) + b.powi(3)) / (3.0 * E * IZ) + a * b * b / (G * J));
    close(&disp[13..14], &[want]);
}

#[test]
fn spring_support_shares_the_load() {
    let (l, k, p): (f64, f64, f64) = (3.0, 2000.0, -12.0);
    let nodes = [[0.0, 0.0, 0.0], [l, 0.0, 0.0]];
    let members = [member(0, 1, [0.0, 1.0, 0.0])];
    let spring = Support3 {
        node: 1,
        fixed: [false; 6],
        spring: [0.0, k, 0.0, 0.0, 0.0, 0.0],
    };
    let supports = [fixed(0), spring];
    // The force is applied with its end moment left free.
    let loads = [NodalLoad3 {
        node: 1,
        load: [0.0, p, 0.0, 0.0, 0.0, 0.0],
    }];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (disp, react) = run(&frame).unwrap();
    // Source S3: spring and cantilever 3EI/L^3 in parallel (mpmath script).
    let u = p / (k + 3.0 * E * IZ / l.powi(3));
    close(&disp[7..8], &[u]);
    close(&react[7..8], &[-k * u]);
}

#[test]
fn released_end_gives_propped_cantilever_under_uniform_load() {
    let (l, w): (f64, f64) = (4.0, 6.0);
    let nodes = [[0.0, 0.0, 0.0], [l, 0.0, 0.0]];
    let mut hinged = member(0, 1, [0.0, 1.0, 0.0]);
    hinged.release[11] = true;
    let members = [hinged];
    let supports = [fixed(0), fixed(1)];
    let (v, m) = (w * l / 2.0, w * l * l / 12.0);
    let member_loads = [MemberLoad3 {
        member: 0,
        fef: [0.0, v, 0.0, 0.0, 0.0, m, 0.0, v, 0.0, 0.0, 0.0, -m],
    }];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &[],
        member_loads: &member_loads,
    };
    let (disp, react) = run(&frame).unwrap();
    // Source S4: propped cantilever, 5wL/8, wL^2/8, 3wL/8, 0 (mpmath script).
    let want = [
        0.0,
        5.0 * w * l / 8.0,
        0.0,
        0.0,
        0.0,
        w * l * l / 8.0,
        0.0,
        3.0 * w * l / 8.0,
        0.0,
        0.0,
        0.0,
        0.0,
    ];
    close(&react, &want);
    let mut out = [[0.0; 12]];
    member_end_forces(&frame, &disp, &mut out).unwrap();
    close(&out[0], &want);
}

#[test]
fn unsupported_and_released_mechanisms_are_unstable() {
    let nodes = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
    let up = [0.0, 1.0, 0.0];
    let loads = [NodalLoad3 {
        node: 1,
        load: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0],
    }];
    // Source: statics, a body with no support has six rigid body motions.
    let members = [member(0, 1, up)];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &[],
        loads: &loads,
        member_loads: &[],
    };
    assert!(matches!(run(&frame), Err(Error::Unstable { .. })));
    // Source: statics, a cantilever with a hinge at its only support turns freely.
    let mut hinged = member(0, 1, up);
    hinged.release[5] = true;
    let members = [hinged];
    let supports = [fixed(0)];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    assert!(matches!(run(&frame), Err(Error::Unstable { .. })));
}

#[test]
fn zero_length_member_is_refused_by_the_solver() {
    // Source: a member of length zero has no local x axis.
    let nodes = [[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]];
    let members = [member(0, 1, [0.0, 1.0, 0.0])];
    let supports = [fixed(0)];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &[],
        member_loads: &[],
    };
    assert!(matches!(run(&frame), Err(Error::InvalidInput { .. })));
}
