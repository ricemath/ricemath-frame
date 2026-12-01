//! Frame replay and independent mechanics checks with test material numbers.
mod common;

use ricemath_frame::frame::{frame_solve, member_end_forces};
use ricemath_frame::{Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support};

fn solve<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::frame(a);
    let f = d.frame();
    let n = f.dofs();
    let mut w = vec![T::ZERO; ricemath_frame::work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    frame_solve(&f, &mut w, &mut u, &mut r).map(|()| common::pick(&d, &u, &r))
}

fn ends<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::frame(a);
    let f = d.frame();
    let n = f.dofs();
    let mut w = vec![T::ZERO; ricemath_frame::work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    frame_solve(&f, &mut w, &mut u, &mut r)?;
    let mut out = vec![[T::ZERO; 6]; f.members.len()];
    member_end_forces(&f, &u, &mut out).map(|()| out[d.index / 6][d.index % 6])
}

#[test]
fn replay() {
    assert_eq!(
        common::replay::<f64, _>("frame_solve", solve).counts(),
        (156, 6, 150)
    );
    assert_eq!(
        common::replay::<f32, _>("frame_solve", solve).counts(),
        (156, 6, 150)
    );
    assert_eq!(
        common::replay::<f64, _>("member_end_forces", ends).counts(),
        (114, 6, 108)
    );
    assert_eq!(
        common::replay::<f32, _>("member_end_forces", ends).counts(),
        (114, 6, 108)
    );
}

fn member(start: usize, end: usize, release: Release) -> Member<f64> {
    Member {
        start,
        end,
        e: 128.0,
        area: 2.0,
        inertia: 0.5,
        release,
    }
}
fn support(node: usize, fix: [bool; 3]) -> Support<f64> {
    Support {
        node,
        fix,
        spring: [0.0; 3],
    }
}
fn run(f: &Frame<'_, f64>) -> (Vec<f64>, Vec<f64>, Vec<[f64; 6]>) {
    let n = f.dofs();
    let (mut w, mut u, mut r) = (
        vec![0.0; ricemath_frame::work_len(n)],
        vec![0.0; n],
        vec![0.0; n],
    );
    frame_solve(f, &mut w, &mut u, &mut r).unwrap();
    let mut q = vec![[0.0; 6]; f.members.len()];
    member_end_forces(f, &u, &mut q).unwrap();
    (u, r, q)
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1.0), "{a} versus {b}");
}

// Given a cantilever, when solved, then its displacement and base moment match closed forms.
#[test]
fn cantilever() {
    let f = Frame {
        nodes: &[[0.0, 0.0], [4.0, 0.0]],
        members: &[member(0, 1, Release::Neither)],
        supports: &[support(0, [true; 3])],
        loads: &[NodalLoad {
            node: 1,
            force: [0.0, -3.0, 0.0],
        }],
        member_loads: &[],
    };
    let (u, r, _) = run(&f);
    close(
        u[4],
        -3.0 * 4.0_f64.powi(3) / (3.0 * 128.0 * 0.5),
        8.0 * f64::EPSILON,
    );
    close(r[2], 12.0, 8.0 * f64::EPSILON);
}

// Given a portal and member loading, when solved, then global and member equilibrium hold.
#[test]
fn portal_equilibrium_and_release() {
    let f = Frame {
        nodes: &[[0.0, 0.0], [0.0, 3.0], [4.0, 3.0], [4.0, 0.0]],
        members: &[
            member(0, 1, Release::Neither),
            member(1, 2, Release::End),
            member(3, 2, Release::Neither),
        ],
        supports: &[support(0, [true; 3]), support(3, [true; 3])],
        loads: &[NodalLoad {
            node: 1,
            force: [5.0, -2.0, 1.0],
        }],
        member_loads: &[MemberLoad {
            member: 1,
            fef: [0.0, 6.0, 4.0, 0.0, 6.0, -4.0],
        }],
    };
    let (_, r, q) = run(&f);
    let mut total = [5.0, -14.0, -38.0]; // Nodal force plus uniform downward load of 3 per length.
    for (p, force) in f.nodes.iter().zip(r.chunks_exact(3)) {
        total[0] += force[0];
        total[1] += force[1];
        total[2] += force[2] + p[0] * force[1] - p[1] * force[0];
    }
    for value in total {
        close(value, 0.0, 1e-9);
    }
    for (i, (m, v)) in f.members.iter().zip(&q).enumerate() {
        let a = f.nodes[m.start];
        let b = f.nodes[m.end];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        close(v[0] + v[3], 0.0, 1e-9);
        close(v[1] + v[4], if i == 1 { 12.0 } else { 0.0 }, 1e-9);
        close(
            v[2] + v[5] + l * v[4],
            if i == 1 { 24.0 } else { 0.0 },
            1e-9,
        );
    }
    assert_eq!(q[1][5].to_bits(), 0.0_f64.to_bits());
}

// Given a mechanism or incorrectly sized slices, when called, then the named error is returned.
#[test]
fn mechanism_and_slice_errors() {
    let f = Frame {
        nodes: &[[0.0, 0.0], [4.0, 0.0]],
        members: &[member(0, 1, Release::Both)],
        supports: &[
            support(0, [true, true, false]),
            support(1, [true, true, false]),
        ],
        loads: &[],
        member_loads: &[],
    };
    let (mut w, mut u, mut r) = ([0.0; 42], [0.0; 6], [0.0; 6]);
    assert_eq!(
        frame_solve(&f, &mut w, &mut u, &mut r),
        Err(Error::Unstable { dof: 2 })
    );
    for (result, expected) in [
        (frame_solve(&f, &mut [], &mut [], &mut []), "work"),
        (frame_solve(&f, &mut w, &mut [], &mut []), "disp"),
        (frame_solve(&f, &mut w, &mut u, &mut []), "react"),
        (member_end_forces(&f, &[], &mut []), "disp"),
        (member_end_forces(&f, &u, &mut []), "out"),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}
