//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_frame::band::{band_from_dense, band_ldlt_solve, half_bandwidth};
use ricemath_frame::diagram::{
    LinearLoad, section_deflection_couple, section_deflection_linear, section_deflection_point,
    section_forces_couple, section_forces_linear, section_forces_point,
};
use ricemath_frame::element::{frame_global_geometric_stiffness, frame_local_geometric_stiffness};
use ricemath_frame::frame::{frame_solve_p_delta, frame_solve_prescribed, frame_solve_with_axial};
use ricemath_frame::frame3d::{self, Section3, amplify_p_delta_af};
use ricemath_frame::inclined::{inclined_restore, inclined_restrain, inclined_rotation};
use ricemath_frame::linalg::ldlt_solve;
use ricemath_frame::model::check_slices;
use ricemath_frame::release::{spring_fixed_end, spring_local_stiffness};
use ricemath_frame::release::{timoshenko_global_stiffness, timoshenko_local_stiffness};
use ricemath_frame::truss::{bar_forces_imposed, truss_solve_imposed};
use ricemath_frame::*;
use std::panic::catch_unwind;

// not here: error_kind: it exists only in the C header and takes a whole number code
// not here: error_kind_name: it exists only in the C header and gives a text
// not here: note_text: it exists only in the C header and gives a text
// not here: version: it exists only in the C header and takes no argument

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A beam fixed at node 0 with a free node 1.
fn beam(x: f64, e: f64, area: f64, inertia: f64) -> ([[f64; 2]; 2], [Member<f64>; 1]) {
    let member = Member {
        start: 0,
        end: 1,
        e,
        area,
        inertia,
        release: Release::Neither,
    };
    ([[0.0, 0.0], [x, 0.0]], [member])
}

const FIXED: [Support<f64>; 1] = [Support {
    node: 0,
    fix: [true, true, true],
    spring: [0.0; 3],
}];

#[test]
fn stress_life() {
    sweeps! {
        // name(argument = good value, ...) => call;
        section_forces(a = 1.0, b = 2.0, c = 3.0, d = 4.0, w = 1.0, n = 1.0, l = 4.0, x = 2.0) => {
            section_forces([a, b, c, d, 0.0, 0.0], w, n, l, x)
        };
        section_deflection(a = 1.0, b = 2.0, e = 200.0, i = 0.01, w = 1.0, l = 4.0, x = 2.0) => {
            section_deflection([a, b, 0.0, 0.0, 0.0, 0.0], e, i, w, l, x)
        };
        section_forces_point(a = 1.0, b = 2.0, p = 1.0, at = 1.0, l = 4.0, x = 2.0) => {
            section_forces_point([a, b, 0.0, 0.0, 0.0, 0.0], p, at, l, x)
        };
        section_forces_linear(a = 1.0, b = 2.0, w1 = 1.0, w2 = 2.0, s = 1.0, t = 3.0, l = 4.0, x = 2.0) => {
            section_forces_linear([a, b, 0.0, 0.0, 0.0, 0.0], w1, w2, s, t, l, x)
        };
        section_forces_couple(a = 1.0, b = 2.0, m = 1.0, at = 1.0, l = 4.0, x = 2.0) => {
            section_forces_couple([a, b, 0.0, 0.0, 0.0, 0.0], m, at, l, x)
        };
        section_deflection_point(a = 1.0, b = 2.0, e = 200.0, i = 0.01, p = 1.0, at = 1.0, l = 4.0, x = 2.0) => {
            section_deflection_point([a, b, 0.0, 0.0, 0.0, 0.0], e, i, p, at, l, x)
        };
        section_deflection_couple(a = 1.0, b = 2.0, e = 200.0, i = 0.01, m = 1.0, at = 1.0, l = 4.0, x = 2.0) => {
            section_deflection_couple([a, b, 0.0, 0.0, 0.0, 0.0], e, i, m, at, l, x)
        };
        section_deflection_linear(a = 1.0, b = 2.0, e = 200.0, i = 0.01, w1 = 1.0, w2 = 2.0, s = 1.0, t = 3.0, l = 4.0, x = 2.0) => {
            section_deflection_linear([a, b, 0.0, 0.0, 0.0, 0.0], e, i, LinearLoad { w1, w2, a: s, b: t }, l, x)
        };
    }
}

#[test]
fn elements_and_loads() {
    sweeps! {
        frame_local_stiffness(e = 200.0, a = 0.5, i = 0.01, l = 3.0) => frame_local_stiffness(e, a, i, l);
        frame_global_stiffness(e = 200.0, a = 0.5, i = 0.01, x1 = 0.0, y1 = 0.0, x2 = 3.0, y2 = 1.0) => {
            frame_global_stiffness(e, a, i, [x1, y1], [x2, y2])
        };
        truss_global_stiffness(e = 200.0, a = 0.5, x1 = 0.0, y1 = 0.0, x2 = 3.0, y2 = 1.0) => {
            truss_global_stiffness(e, a, [x1, y1], [x2, y2])
        };
        frame_local_geometric_stiffness(n = 1.0, l = 3.0) => frame_local_geometric_stiffness(n, l);
        frame_global_geometric_stiffness(n = 1.0, x1 = 0.0, y1 = 0.0, x2 = 3.0, y2 = 1.0) => {
            frame_global_geometric_stiffness(n, [x1, y1], [x2, y2])
        };
        released_local_stiffness(e = 200.0, a = 0.5, i = 0.01, l = 3.0) => {
            released_local_stiffness(e, a, i, l, Release::Both)
        };
        released_fixed_end(l = 3.0, f1 = 1.0, f2 = 2.0, f3 = 3.0) => {
            released_fixed_end(l, [0.0, f1, f2, 0.0, f3, f1], Release::Start)
        };
        timoshenko_local_stiffness(e = 200.0, g = 80.0, a = 0.5, s = 0.4, i = 0.01, l = 3.0) => {
            timoshenko_local_stiffness(e, g, a, s, i, l)
        };
        timoshenko_global_stiffness(e = 200.0, g = 80.0, a = 0.5, s = 0.4, i = 0.01, x1 = 0.0, y1 = 0.0, x2 = 3.0, y2 = 1.0) => {
            timoshenko_global_stiffness(e, g, a, s, i, [x1, y1], [x2, y2])
        };
    }
}

#[test]
fn spring_and_load_forms() {
    sweeps! {
        spring_local_stiffness(e = 200.0, a = 0.5, i = 0.01, l = 3.0, k1 = 10.0, k2 = 20.0) => {
            spring_local_stiffness(e, a, i, l, k1, k2)
        };
        spring_fixed_end(e = 200.0, i = 0.01, l = 3.0, k1 = 10.0, k2 = 20.0, f1 = 1.0, f2 = 2.0) => {
            spring_fixed_end(e, i, l, k1, k2, [0.0, f1, f2, 0.0, f1, f2])
        };
        local_load(qx = 1.0, qy = 2.0, x1 = 0.0, y1 = 0.0, x2 = 3.0, y2 = 1.0) => {
            local_load(qx, qy, [x1, y1], [x2, y2])
        };
        projected_load(qy = 2.0, x1 = 0.0, y1 = 0.0, x2 = 3.0, y2 = 1.0) => {
            projected_load(qy, [x1, y1], [x2, y2])
        };
    }
}

#[test]
fn fixed_end_forces() {
    sweeps! {
        fef_uniform(w = 1.0, l = 3.0) => fef_uniform(w, l);
        fef_partial_uniform(w = 1.0, a = 1.0, b = 2.0, l = 3.0) => fef_partial_uniform(w, a, b, l);
        fef_point(p = 1.0, a = 1.0, l = 3.0) => fef_point(p, a, l);
        fef_couple(m = 1.0, a = 1.0, l = 3.0) => fef_couple(m, a, l);
        fef_linear(w1 = 1.0, w2 = 2.0, a = 1.0, b = 2.0, l = 3.0) => fef_linear(w1, w2, a, b, l);
        fef_axial_uniform(n = 1.0, l = 3.0) => fef_axial_uniform(n, l);
        fef_axial_point(p = 1.0, a = 1.0, l = 3.0) => fef_axial_point(p, a, l);
        fef_thermal(e = 200.0, a = 0.5, i = 0.01, alpha = 1.0e-5, dt = 10.0, g = 5.0, d = 0.3) => {
            fef_thermal(e, a, i, alpha, dt, g, d)
        };
    }
}

#[test]
fn rotations_and_solvers() {
    sweeps! {
        inclined_rotation(c = 0.6, s = 0.8) => inclined_rotation(c, s);
        inclined_restrain(k = 1.0, f = 2.0, c = 0.6, s = 0.8) => {
            let mut stiffness = [0.0; 36];
            for d in 0..6 {
                stiffness[7 * d] = k;
            }
            let mut force = [f; 6];
            inclined_restrain(&mut stiffness, &mut force, 1, c, s).map(|()| (stiffness, force))
        };
        inclined_restore(a = 1.0, b = 2.0, c = 0.6, s = 0.8) => {
            let mut v = [a, b, 0.0, a, b, 0.0];
            inclined_restore(&mut v, 1, c, s).map(|()| v)
        };
        frame3d_rotation(x = 3.0, y = 0.0, z = 0.0, u = 1.0) => {
            frame3d::rotation([0.0; 3], [x, y, z], [0.0, u, 0.0])
        };
        frame3d_local_stiffness(e = 200.0, g = 80.0, a = 0.5, iy = 0.01, iz = 0.02, j = 0.005, l = 3.0) => {
            frame3d::local_stiffness(e, g, a, iy, iz, j, l)
        };
        frame3d_global_stiffness(e = 200.0, g = 80.0, a = 0.5, iy = 0.01, iz = 0.02, j = 0.005, x = 3.0, y = 1.0, u = 1.0) => {
            let section = Section3 { e, g, area: a, iy, iz, j };
            frame3d::global_stiffness(section, [0.0; 3], [x, y, 0.0], [0.0, 0.0, u])
        };
        frame3d_amplify_p_delta_af(f = 1.0, p = 1.0, c = 10.0) => amplify_p_delta_af(f, p, c);
        frame3d_combine(a = 1.0, b = 2.0, f = 1.0, g = 0.5) => {
            let mut out = [0.0; 2];
            frame3d::combine(&[&[a, b], &[b, a]], &[f, g], &mut out).map(|()| out)
        };
        ldlt_solve(a = 4.0, b = 1.0, c = 3.0, r = 1.0) => {
            let mut m = [a, b, b, c];
            let mut rhs = [r, r];
            ldlt_solve(&mut m, &mut rhs).map(|()| rhs)
        };
        half_bandwidth(a = 4.0, b = 1.0, c = 3.0) => half_bandwidth(&[a, b, b, c], 2);
        band_from_dense(a = 4.0, b = 1.0, c = 3.0) => {
            let mut band = [0.0; 4];
            band_from_dense(&[a, b, b, c], 2, 1, &mut band).map(|()| band)
        };
        band_ldlt_solve(a = 4.0, b = 1.0, c = 3.0, r = 1.0) => {
            let mut band = [a, 0.0, c, b];
            let mut rhs = [r, r];
            band_ldlt_solve(&mut band, 1, &mut rhs).map(|()| rhs)
        };
    }
}

#[test]
fn models() {
    sweeps! {
        frame_check(x = 3.0, e = 200.0, a = 0.5, i = 0.01, f = 1.0) => {
            let (nodes, members) = beam(x, e, a, i);
            let loads = [NodalLoad { node: 1, force: [f, f, f] }];
            Frame { nodes: &nodes, members: &members, supports: &FIXED, loads: &loads, member_loads: &[] }.check()
        };
        truss_check(x = 3.0, e = 200.0, a = 0.5) => {
            let nodes = [[0.0, 0.0], [x, 0.0]];
            let bars = [Bar { start: 0, end: 1, e, area: a }];
            let supports = [Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
                Support { node: 1, fix: [false, true, false], spring: [0.0; 3] }];
            Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &[] }.check()
        };
        frame_solve(x = 3.0, e = 200.0, a = 0.5, i = 0.01, f = 1.0, q = 2.0) => {
            let (nodes, members) = beam(x, e, a, i);
            let loads = [NodalLoad { node: 1, force: [f, f, f] }];
            let member_loads = [MemberLoad { member: 0, fef: [q, 0.0, 0.0, q, 0.0, 0.0] }];
            let frame = Frame { nodes: &nodes, members: &members, supports: &FIXED, loads: &loads, member_loads: &member_loads };
            let mut work = vec![0.0; work_len(6)];
            let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
            frame_solve(&frame, &mut work, &mut disp, &mut react).map(|()| (disp, react))
        };
        member_end_forces(x = 3.0, e = 200.0, a = 0.5, i = 0.01, d = 0.001) => {
            let (nodes, members) = beam(x, e, a, i);
            let frame = Frame { nodes: &nodes, members: &members, supports: &FIXED, loads: &[], member_loads: &[] };
            let mut out = [[0.0; 6]];
            member_end_forces(&frame, &[0.0, 0.0, 0.0, d, d, d], &mut out).map(|()| out)
        };
        frame_solve_with_axial(x = 3.0, e = 200.0, a = 0.5, i = 0.01, f = 1.0, n = 1.0) => {
            let (nodes, members) = beam(x, e, a, i);
            let loads = [NodalLoad { node: 1, force: [f, f, f] }];
            let frame = Frame { nodes: &nodes, members: &members, supports: &FIXED, loads: &loads, member_loads: &[] };
            let mut work = vec![0.0; work_len(6)];
            let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
            frame_solve_with_axial(&frame, &[n], &mut work, &mut disp, &mut react).map(|()| (disp, react))
        };
        frame_solve_p_delta(x = 3.0, e = 200.0, a = 0.5, i = 0.01, f = 1.0, tol = 1.0e-9) => {
            let (nodes, members) = beam(x, e, a, i);
            let loads = [NodalLoad { node: 1, force: [f, f, f] }];
            let frame = Frame { nodes: &nodes, members: &members, supports: &FIXED, loads: &loads, member_loads: &[] };
            let mut work = vec![0.0; work_len(6)];
            let (mut disp, mut react, mut axial) = ([0.0; 6], [0.0; 6], [0.0; 1]);
            frame_solve_p_delta(&frame, 5, tol, &mut axial, &mut work, &mut disp, &mut react).map(|k| (k, disp, react))
        };
        frame_solve_prescribed(x = 3.0, e = 200.0, a = 0.5, i = 0.01, f = 1.0, p = 0.001) => {
            let (nodes, members) = beam(x, e, a, i);
            let loads = [NodalLoad { node: 1, force: [f, f, f] }];
            let frame = Frame { nodes: &nodes, members: &members, supports: &FIXED, loads: &loads, member_loads: &[] };
            let mut work = vec![0.0; work_len(6)];
            let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
            frame_solve_prescribed(&frame, &[p, p, p, 0.0, 0.0, 0.0], &mut work, &mut disp, &mut react).map(|()| (disp, react))
        };
    }
}

#[test]
fn truss_models() {
    sweeps! {
        truss_solve(x = 3.0, e = 200.0, a = 0.5, f = 1.0) => {
            let nodes = [[0.0, 0.0], [x, 0.0]];
            let bars = [Bar { start: 0, end: 1, e, area: a }];
            let supports = [Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
                Support { node: 1, fix: [false, true, false], spring: [0.0; 3] }];
            let loads = [NodalLoad { node: 1, force: [f, 0.0, 0.0] }];
            let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
            let mut work = vec![0.0; work_len(4)];
            let (mut disp, mut react) = ([0.0; 4], [0.0; 4]);
            truss_solve(&truss, &mut work, &mut disp, &mut react).map(|()| (disp, react))
        };
        bar_forces(x = 3.0, e = 200.0, a = 0.5, d = 0.001) => {
            let nodes = [[0.0, 0.0], [x, 0.0]];
            let bars = [Bar { start: 0, end: 1, e, area: a }];
            let supports = [Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
                Support { node: 1, fix: [false, true, false], spring: [0.0; 3] }];
            let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &[] };
            let mut out = [0.0; 1];
            bar_forces(&truss, &[0.0, 0.0, d, 0.0], &mut out).map(|()| out)
        };
        truss_solve_imposed(x = 3.0, e = 200.0, a = 0.5, f = 1.0, s = 0.001) => {
            let nodes = [[0.0, 0.0], [x, 0.0]];
            let bars = [Bar { start: 0, end: 1, e, area: a }];
            let supports = [Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
                Support { node: 1, fix: [false, true, false], spring: [0.0; 3] }];
            let loads = [NodalLoad { node: 1, force: [f, 0.0, 0.0] }];
            let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
            let mut work = vec![0.0; work_len(4)];
            let (mut disp, mut react) = ([0.0; 4], [0.0; 4]);
            truss_solve_imposed(&truss, &[s], &[0.0; 4], &mut work, &mut disp, &mut react).map(|()| (disp, react))
        };
        bar_forces_imposed(x = 3.0, e = 200.0, a = 0.5, d = 0.001, s = 0.001) => {
            let nodes = [[0.0, 0.0], [x, 0.0]];
            let bars = [Bar { start: 0, end: 1, e, area: a }];
            let supports = [Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
                Support { node: 1, fix: [false, true, false], spring: [0.0; 3] }];
            let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &[] };
            let mut out = [0.0; 1];
            bar_forces_imposed(&truss, &[s], &[0.0, 0.0, d, 0.0], &mut out).map(|()| out)
        };
    }
}

/// Whole numbers: 0, 1 and the largest value of `usize`.
#[test]
fn whole_numbers() {
    for n in [0, 1, 2, usize::MAX / 2, usize::MAX] {
        run("work_len", &[], || {
            Ok::<_, Error>(core::hint::black_box(work_len(n)))
        });
        for m in [0, 1, usize::MAX] {
            run("check_slices", &[], || {
                check_slices(n, &vec![0.0; m.min(3)], &[0.0; 2], &[0.0; 2])
            });
            run("half_bandwidth", &[], || {
                half_bandwidth(&[1.0, 0.0, 0.0, 1.0], n)
            });
            run("band_from_dense", &[], || {
                band_from_dense(&[1.0, 0.0, 0.0, 1.0], n, m, &mut [0.0; 4])
            });
            run("band_ldlt_solve", &[], || {
                band_ldlt_solve(&mut [1.0, 0.0, 1.0, 0.0], n, &mut [1.0, 1.0])
            });
            run("inclined_restrain", &[], || {
                inclined_restrain(&mut [1.0; 36], &mut [1.0; 6], n, 1.0, 0.0)
            });
            run("inclined_restore", &[], || {
                inclined_restore(&mut [1.0; 6], n, 1.0, 0.0)
            });
        }
        let (nodes, members) = beam(3.0, 200.0, 0.5, 0.01);
        let loads = [NodalLoad {
            node: 1,
            force: [1.0; 3],
        }];
        let supports = [Support {
            node: n,
            fix: [true; 3],
            spring: [0.0; 3],
        }];
        let frame = Frame {
            nodes: &nodes,
            members: &members,
            supports: &supports,
            loads: &loads,
            member_loads: &[],
        };
        let mut axial = [0.0; 1];
        run("frame_solve_p_delta", &[], || {
            frame_solve_p_delta(
                &frame,
                n,
                1.0e-9,
                &mut axial,
                &mut [0.0; 42],
                &mut [0.0; 6],
                &mut [0.0; 6],
            )
        });
        run("frame_check", &[], || frame.check());
        run("dofs", &[], || Ok::<_, Error>(frame.dofs()));
    }
}

/// Empty lists and lists of a wrong length.
#[test]
fn wrong_lengths() {
    let (nodes, members) = beam(3.0, 200.0, 0.5, 0.01);
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &FIXED,
        loads: &[],
        member_loads: &[],
    };
    for len in [0, 1, 5, 7, 100] {
        let mut work = vec![0.0; len];
        let mut disp = vec![0.0; len];
        let mut react = vec![0.0; len];
        run("frame_solve", &[], || {
            frame_solve(&frame, &mut work, &mut disp, &mut react)
        });
        run("member_end_forces", &[], || {
            member_end_forces(&frame, &disp, &mut vec![[0.0; 6]; len])
        });
        run("frame_solve_with_axial", &[], || {
            frame_solve_with_axial(&frame, &disp, &mut work, &mut [0.0; 6], &mut [0.0; 6])
        });
        run("frame_solve_prescribed", &[], || {
            frame_solve_prescribed(&frame, &disp, &mut [0.0; 42], &mut [0.0; 6], &mut [0.0; 6])
        });
        run("frame_solve_p_delta", &[], || {
            frame_solve_p_delta(
                &frame,
                3,
                1.0e-9,
                &mut disp,
                &mut [0.0; 42],
                &mut [0.0; 6],
                &mut [0.0; 6],
            )
        });
    }
}

/// Lists of a wrong length for the solvers of a matrix, the combination and the trusses.
#[test]
fn wrong_lengths_of_lists() {
    let (nodes, _) = beam(3.0, 200.0, 0.5, 0.01);
    for len in [0, 1, 5, 7, 100] {
        let mut work = vec![0.0; len];
        let mut disp = vec![0.0; len];
        let mut react = vec![0.0; len];
        run("ldlt_solve", &[], || ldlt_solve(&mut work, &mut disp));
        run("band_ldlt_solve", &[], || {
            band_ldlt_solve(&mut work, 1, &mut disp)
        });
        run("band_from_dense", &[], || {
            band_from_dense(&work, 2, 1, &mut disp)
        });
        run("half_bandwidth", &[], || half_bandwidth(&work, 2));
        run("inclined_restrain", &[], || {
            inclined_restrain(&mut work, &mut disp, 0, 1.0, 0.0)
        });
        run("inclined_restore", &[], || {
            inclined_restore(&mut work, 0, 1.0, 0.0)
        });
        run("frame3d_combine", &[], || {
            frame3d::combine(&[&work[..len.min(2)]], &[1.0, 1.0], &mut disp)
        });
        run("frame3d_combine", &[], || {
            frame3d::combine(&[], &[], &mut disp)
        });
        let bars = vec![
            Bar {
                start: 0,
                end: 1,
                e: 1.0,
                area: 1.0
            };
            len
        ];
        let truss = Truss {
            nodes: &nodes,
            bars: &bars,
            supports: &FIXED,
            loads: &[],
        };
        run("truss_solve", &[], || {
            truss_solve(&truss, &mut work, &mut disp, &mut react)
        });
        run("bar_forces", &[], || bar_forces(&truss, &disp, &mut react));
        run("truss_solve_imposed", &[], || {
            truss_solve_imposed(
                &truss,
                &disp,
                &react,
                &mut work,
                &mut [0.0; 4],
                &mut [0.0; 4],
            )
        });
        run("bar_forces_imposed", &[], || {
            bar_forces_imposed(&truss, &disp, &react, &mut work)
        });
    }
}
