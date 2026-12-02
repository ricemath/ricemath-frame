//! Identity tests across the fixed-end force, thermal, projection and frame solve functions:
//! superposition of spans, linearity, equilibrium of fixed-end forces, and linearity of the solve.
//!
//! Each test names the identity it checks in its name and its doc line. Element-wise identities
//! use the tolerance `k * eps * scale`, where `scale` is the sum of the magnitudes of the terms
//! compared (element by element) and `k = 64`. The frame solve checks use the relative tolerances
//! of the row (1e-12 for f64, 1e-4 for f32), because the dense LDL^T solve rounds a sum of loads
//! in a different order from a sum of solves. All inputs are exact (powers of two, small integers,
//! or halves and quarters).

use ricemath_frame::{
    Float, Frame, Member, MemberLoad, NodalLoad, Release, Support, fef_linear, fef_partial_uniform,
    fef_thermal, fef_uniform, frame_solve, local_load, projected_load, work_len,
};

/// The tolerance factor of the element-wise identities.
const K: f64 = 64.0;

/// Converts an exact `f64` input to `T`.
fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

/// The machine epsilon of `T`, as `f64`.
fn eps<T: Float>() -> f64 {
    if size_of::<T>() == 8 {
        f64::EPSILON
    } else {
        f64::from(f32::EPSILON)
    }
}

/// Unwraps a result whose error would be a failure of the test.
fn ok<V, E: core::fmt::Debug>(r: Result<V, E>) -> V {
    match r {
        Ok(v) => v,
        Err(e) => panic!("unexpected error: {e:?}"),
    }
}

/// Converts a fixed-end vector to `f64`, exactly.
fn f6<T: Float>(v: [T; 6]) -> [f64; 6] {
    v.map(T::to_f64)
}

/// Checks `|x - y| <= K * eps * scale` for one pair of values.
fn check(x: f64, y: f64, scale: f64, eps: f64, what: &str) {
    let tol = K * eps * scale;
    assert!(
        (x - y).abs() <= tol,
        "{what}: {x:e} vs {y:e}, difference {:e} > tolerance {tol:e}",
        (x - y).abs()
    );
}

/// Checks two fixed-end vectors element by element; the scale of an element is the sum of the
/// magnitudes of the two values compared.
fn check6(x: [f64; 6], y: [f64; 6], eps: f64, what: &str) {
    for (i, (a, b)) in x.iter().zip(y.iter()).enumerate() {
        check(*a, *b, a.abs() + b.abs(), eps, &format!("{what}[{i}]"));
    }
}

/// Checks the equilibrium of a fixed-end vector `f = [N1, V1, M1, N2, V2, M2]` (signs of the
/// module `fixed_end`): axial sum zero, transverse sum `V1 + V2 + total = 0`, and the moment
/// about the start node `M1 + M2 + V2 * l + moment_load = 0`, where `moment_load` is the integral
/// of `w(x) * x` over the load.
fn equilibrium(f: [f64; 6], total: f64, moment_load: f64, l: f64, eps: f64, what: &str) {
    check(
        f[0] + f[3],
        0.0,
        f[0].abs() + f[3].abs(),
        eps,
        &format!("{what}: axial sum"),
    );
    check(
        f[1] + f[4] + total,
        0.0,
        f[1].abs() + f[4].abs() + total.abs(),
        eps,
        &format!("{what}: transverse sum"),
    );
    let v2l = f[4] * l;
    check(
        f[2] + f[5] + v2l + moment_load,
        0.0,
        f[2].abs() + f[5].abs() + v2l.abs() + moment_load.abs(),
        eps,
        &format!("{what}: moment sum"),
    );
}

// ---------------------------------------------------------------------------------------------
// Identity 1: a partial uniform load over the whole span is the uniform load; two partial loads
// that split the span add to the uniform load.

fn span_superposition<T: Float>() {
    let e = eps::<T>();
    let l: f64 = 4.0;
    for &wv in &[3.0_f64, -1.5] {
        let w: T = t::<T>(wv);
        let full = f6(ok(fef_uniform(w, t::<T>(l))));
        let whole = f6(ok(fef_partial_uniform(
            w,
            t::<T>(0.0),
            t::<T>(l),
            t::<T>(l),
        )));
        check6(full, whole, e, "uniform equals partial over the whole span");
        for &c in &[0.5_f64, 1.0, 2.5, 3.25] {
            let left = f6(ok(fef_partial_uniform(
                w,
                t::<T>(0.0),
                t::<T>(c),
                t::<T>(l),
            )));
            let right = f6(ok(fef_partial_uniform(w, t::<T>(c), t::<T>(l), t::<T>(l))));
            let mut sum = [0.0_f64; 6];
            let mut scale = [0.0_f64; 6];
            for i in 0..6 {
                sum[i] = left[i] + right[i];
                scale[i] = left[i].abs() + right[i].abs() + full[i].abs();
            }
            for i in 0..6 {
                check(
                    sum[i],
                    full[i],
                    scale[i],
                    e,
                    &format!("left + right at c={c} equals uniform[{i}]"),
                );
            }
        }
    }
}

#[test]
fn span_superposition_f64() {
    span_superposition::<f64>();
}

#[test]
fn span_superposition_f32() {
    span_superposition::<f32>();
}

// ---------------------------------------------------------------------------------------------
// Identity 2: a linear load with equal ends is a partial uniform load; the linear fixed-end
// forces are linear in (w1, w2).

fn linear_identities<T: Float>() {
    let e = eps::<T>();
    let (a, b, l) = (1.0_f64, 3.5_f64, 4.0_f64);
    for &w in &[2.0_f64, -0.5] {
        let lin = f6(ok(fef_linear(
            t::<T>(w),
            t::<T>(w),
            t::<T>(a),
            t::<T>(b),
            t::<T>(l),
        )));
        let part = f6(ok(fef_partial_uniform(
            t::<T>(w),
            t::<T>(a),
            t::<T>(b),
            t::<T>(l),
        )));
        check6(
            lin,
            part,
            e,
            "linear with equal ends equals partial uniform",
        );
    }
    // Linearity in (w1, w2): f(p1 + q1, p2 + q2) = f(p1, p2) + f(q1, q2).
    let (p1, p2) = (2.0_f64, 0.5_f64);
    let (q1, q2) = (1.0_f64, -1.5_f64);
    let sum_in = f6(ok(fef_linear(
        t::<T>(p1 + q1),
        t::<T>(p2 + q2),
        t::<T>(a),
        t::<T>(b),
        t::<T>(l),
    )));
    let p = f6(ok(fef_linear(
        t::<T>(p1),
        t::<T>(p2),
        t::<T>(a),
        t::<T>(b),
        t::<T>(l),
    )));
    let q = f6(ok(fef_linear(
        t::<T>(q1),
        t::<T>(q2),
        t::<T>(a),
        t::<T>(b),
        t::<T>(l),
    )));
    let mut sum = [0.0_f64; 6];
    let mut scale = [0.0_f64; 6];
    for i in 0..6 {
        sum[i] = p[i] + q[i];
        scale[i] = p[i].abs() + q[i].abs() + sum_in[i].abs();
    }
    for i in 0..6 {
        check(
            sum[i],
            sum_in[i],
            scale[i],
            e,
            &format!("fef_linear is additive in (w1, w2) at [{i}]"),
        );
    }
    // Scaling: f(2 w1, 2 w2) = 2 f(w1, w2), exact in binary.
    let dbl = f6(ok(fef_linear(
        t::<T>(2.0 * p1),
        t::<T>(2.0 * p2),
        t::<T>(a),
        t::<T>(b),
        t::<T>(l),
    )));
    for i in 0..6 {
        check(
            dbl[i],
            2.0 * p[i],
            2.0 * p[i].abs() + dbl[i].abs(),
            e,
            &format!("fef_linear is homogeneous at [{i}]"),
        );
    }
}

#[test]
fn linear_identities_f64() {
    linear_identities::<f64>();
}

#[test]
fn linear_identities_f32() {
    linear_identities::<f32>();
}

// ---------------------------------------------------------------------------------------------
// Identity 3: each fixed-end vector is in equilibrium with its load.

fn equilibrium_identities<T: Float>() {
    let e = eps::<T>();
    let l = 4.0_f64;
    for &w in &[3.0_f64, -1.5] {
        let f = f6(ok(fef_uniform(t::<T>(w), t::<T>(l))));
        equilibrium(f, w * l, w * l * l / 2.0, l, e, &format!("uniform w={w}"));
    }
    for &(a, b) in &[(0.5_f64, 2.5_f64), (1.0, 4.0)] {
        let w = 2.0_f64;
        let f = f6(ok(fef_partial_uniform(
            t::<T>(w),
            t::<T>(a),
            t::<T>(b),
            t::<T>(l),
        )));
        equilibrium(
            f,
            w * (b - a),
            w * (b * b - a * a) / 2.0,
            l,
            e,
            &format!("partial a={a} b={b}"),
        );
    }
    for &(w1, w2, a, b) in &[(2.0_f64, 0.5_f64, 1.0_f64, 3.5_f64), (-1.0, 3.0, 0.5, 2.5)] {
        let len = b - a;
        let total = len * (w1 + w2) / 2.0;
        // Integral of w(x) * x over [a, b], with w(x) = w1 + (w2 - w1) (x - a) / len.
        let moment = a * total + w1 * len * len / 2.0 + (w2 - w1) * len * len / 3.0;
        let f = f6(ok(fef_linear(
            t::<T>(w1),
            t::<T>(w2),
            t::<T>(a),
            t::<T>(b),
            t::<T>(l),
        )));
        equilibrium(
            f,
            total,
            moment,
            l,
            e,
            &format!("linear w1={w1} w2={w2} a={a} b={b}"),
        );
    }
}

#[test]
fn equilibrium_identities_f64() {
    equilibrium_identities::<f64>();
}

#[test]
fn equilibrium_identities_f32() {
    equilibrium_identities::<f32>();
}

// ---------------------------------------------------------------------------------------------
// Identity 4: the thermal fixed-end force is linear in dt and in dt_grad, and has the shape
// [nn, 0, -mm, -nn, 0, mm].

fn thermal_identities<T: Float>() {
    let e = eps::<T>();
    // e = 2, a = 4, i = 8, alpha = 0.5, depth = 2: nn = e a alpha dt, mm = e i alpha dt_grad / depth.
    let (ev, av, iv, alpha, depth) = (2.0_f64, 4.0_f64, 8.0_f64, 0.5_f64, 2.0_f64);
    let f = f6(ok(fef_thermal(
        t::<T>(ev),
        t::<T>(av),
        t::<T>(iv),
        t::<T>(alpha),
        t::<T>(2.0),
        t::<T>(4.0),
        t::<T>(depth),
    )));
    // Hand values: nn = 8, mm = 16.
    check6(
        f,
        [8.0, 0.0, -16.0, -8.0, 0.0, 16.0],
        e,
        "thermal hand values",
    );
    // Shape: [nn, 0, -mm, -nn, 0, mm].
    check(f[1], 0.0, 0.0, e, "thermal shape: V1 is zero");
    check(f[4], 0.0, 0.0, e, "thermal shape: V2 is zero");
    check(
        f[3],
        -f[0],
        f[0].abs() + f[3].abs(),
        e,
        "thermal shape: N2 = -N1",
    );
    check(
        f[5],
        -f[2],
        f[2].abs() + f[5].abs(),
        e,
        "thermal shape: M2 = -M1",
    );
    // Linearity: f(dt1 + dt2, g1 + g2) = f(dt1, g1) + f(dt2, g2).
    let (dt1, g1) = (2.0_f64, 4.0_f64);
    let (dt2, g2) = (0.5_f64, -1.0_f64);
    let fa = f6(ok(fef_thermal(
        t::<T>(ev),
        t::<T>(av),
        t::<T>(iv),
        t::<T>(alpha),
        t::<T>(dt1),
        t::<T>(g1),
        t::<T>(depth),
    )));
    let fb = f6(ok(fef_thermal(
        t::<T>(ev),
        t::<T>(av),
        t::<T>(iv),
        t::<T>(alpha),
        t::<T>(dt2),
        t::<T>(g2),
        t::<T>(depth),
    )));
    let fs = f6(ok(fef_thermal(
        t::<T>(ev),
        t::<T>(av),
        t::<T>(iv),
        t::<T>(alpha),
        t::<T>(dt1 + dt2),
        t::<T>(g1 + g2),
        t::<T>(depth),
    )));
    for i in 0..6 {
        check(
            fa[i] + fb[i],
            fs[i],
            fa[i].abs() + fb[i].abs() + fs[i].abs(),
            e,
            &format!("thermal additive at [{i}]"),
        );
    }
}

#[test]
fn thermal_identities_f64() {
    thermal_identities::<f64>();
}

#[test]
fn thermal_identities_f32() {
    thermal_identities::<f32>();
}

// ---------------------------------------------------------------------------------------------
// Identity 5: frame_solve is linear in the loads: scaling every load scales disp and react, and
// the solve of two load cases equals the solve of their sum.

/// Solves a fixed portal frame (columns 0-1 and 2-3, beam 1-2) with the given loads.
fn solve<T: Float>(nodal: &[NodalLoad<T>], member: &[MemberLoad<T>]) -> (Vec<f64>, Vec<f64>) {
    let nodes: [[T; 2]; 4] = [
        [t::<T>(0.0), t::<T>(0.0)],
        [t::<T>(0.0), t::<T>(4.0)],
        [t::<T>(4.0), t::<T>(4.0)],
        [t::<T>(4.0), t::<T>(0.0)],
    ];
    let members = [
        Member {
            start: 0,
            end: 1,
            e: t::<T>(2.0),
            area: t::<T>(2.0),
            inertia: t::<T>(0.5),
            release: Release::Neither,
        },
        Member {
            start: 1,
            end: 2,
            e: t::<T>(2.0),
            area: t::<T>(2.0),
            inertia: t::<T>(0.5),
            release: Release::Neither,
        },
        Member {
            start: 2,
            end: 3,
            e: t::<T>(2.0),
            area: t::<T>(2.0),
            inertia: t::<T>(0.5),
            release: Release::Neither,
        },
    ];
    let supports = [
        Support {
            node: 0,
            fix: [true, true, true],
            spring: [t::<T>(0.0); 3],
        },
        Support {
            node: 3,
            fix: [true, true, true],
            spring: [t::<T>(0.0); 3],
        },
    ];
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: nodal,
        member_loads: member,
    };
    let n = frame.dofs();
    let mut work = vec![t::<T>(0.0); work_len(n)];
    let mut disp = vec![t::<T>(0.0); n];
    let mut react = vec![t::<T>(0.0); n];
    ok(frame_solve(&frame, &mut work, &mut disp, &mut react));
    (
        disp.iter().map(|x| x.to_f64()).collect(),
        react.iter().map(|x| x.to_f64()).collect(),
    )
}

/// The largest magnitude of a vector; the scale of a relative comparison.
fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0_f64, |m, x| m.max(x.abs()))
}

/// Checks that `a` and `b` agree to `rel` of their largest magnitude.
fn close_vec(a: &[f64], b: &[f64], rel: f64, what: &str) {
    let scale = max_abs(a).max(max_abs(b));
    for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
        assert!(
            (x - y).abs() <= rel * scale,
            "{what}[{i}]: {x:e} vs {y:e}, tolerance {:e}",
            rel * scale
        );
    }
}

fn frame_linearity<T: Float>(rel: f64) {
    let w: T = t::<T>(2.0);
    let fef = ok(fef_uniform(w, t::<T>(4.0)));
    let first_case_loads = [NodalLoad {
        node: 1,
        force: [t::<T>(1.0), t::<T>(0.0), t::<T>(0.0)],
    }];
    let second_case_loads = [NodalLoad {
        node: 2,
        force: [t::<T>(0.0), t::<T>(-2.0), t::<T>(0.5)],
    }];
    let second_case_member = [MemberLoad { member: 1, fef }];

    // Case A alone, case B alone, and their sum.
    let (disp_first, react_first) = solve(&first_case_loads, &[]);
    let (disp_second, react_second) = solve(&second_case_loads, &second_case_member);
    let both_nodal = [first_case_loads[0], second_case_loads[0]];
    let (us, rs) = solve(&both_nodal, &second_case_member);
    let disp_sum: Vec<f64> = disp_first
        .iter()
        .zip(disp_second.iter())
        .map(|(x, y)| x + y)
        .collect();
    let react_sum: Vec<f64> = react_first
        .iter()
        .zip(react_second.iter())
        .map(|(x, y)| x + y)
        .collect();
    close_vec(
        &us,
        &disp_sum,
        rel,
        "disp of the sum equals the sum of the disp",
    );
    close_vec(
        &rs,
        &react_sum,
        rel,
        "react of the sum equals the sum of the react",
    );

    // Scaling by s = 3: every nodal and member load times 3 (the fef of w = 6 is 3 times that of
    // w = 2; both are exact for the fixed-end formula to this precision).
    let s3_nodal = [NodalLoad {
        node: 1,
        force: [t::<T>(3.0), t::<T>(0.0), t::<T>(0.0)],
    }];
    let s3_nodal_b = [NodalLoad {
        node: 2,
        force: [t::<T>(0.0), t::<T>(-6.0), t::<T>(1.5)],
    }];
    let s3_member = [MemberLoad {
        member: 1,
        fef: ok(fef_uniform(t::<T>(6.0), t::<T>(4.0))),
    }];
    let (disp_a3, react_a3) = solve(&s3_nodal, &[]);
    let (ub3, rb3) = solve(&s3_nodal_b, &s3_member);
    let first_disp_scaled: Vec<f64> = disp_first.iter().map(|x| 3.0 * x).collect();
    let first_react_scaled: Vec<f64> = react_first.iter().map(|x| 3.0 * x).collect();
    let second_disp_scaled: Vec<f64> = disp_second.iter().map(|x| 3.0 * x).collect();
    let second_react_scaled: Vec<f64> = react_second.iter().map(|x| 3.0 * x).collect();
    close_vec(
        &ub3,
        &second_disp_scaled,
        rel,
        "disp scales with the loads (case B)",
    );
    close_vec(
        &rb3,
        &second_react_scaled,
        rel,
        "react scales with the loads (case B)",
    );
    close_vec(
        &disp_a3,
        &first_disp_scaled,
        rel,
        "disp of case A is its own 3x-load solve",
    );
    close_vec(
        &react_a3,
        &first_react_scaled,
        rel,
        "react of case A is its own 3x-load solve",
    );
}

#[test]
fn frame_solve_linearity_f64() {
    // Relative tolerance of the row for f64.
    frame_linearity::<f64>(1e-12);
}

#[test]
fn frame_solve_linearity_f32() {
    // Relative tolerance of the row for f32.
    frame_linearity::<f32>(1e-4);
}

// ---------------------------------------------------------------------------------------------
// Identity 6: local_load and projected_load of a horizontal member return the input components.

fn horizontal_projection<T: Float>() {
    let e = eps::<T>();
    let (qx, qy) = (2.0_f64, -3.0_f64);
    let start = [t::<T>(0.0), t::<T>(0.0)];
    let end = [t::<T>(4.0), t::<T>(0.0)];
    let loc = f6_pair(ok(local_load(t::<T>(qx), t::<T>(qy), start, end)));
    check(
        loc[0],
        qx,
        qx.abs(),
        e,
        "local_load of a horizontal member: qx",
    );
    check(
        loc[1],
        qy,
        qy.abs(),
        e,
        "local_load of a horizontal member: qy",
    );
    // The projected load of a horizontal member has no projection reduction: [0, qy].
    let proj = f6_pair(ok(projected_load(t::<T>(qy), start, end)));
    check(
        proj[0],
        0.0,
        0.0,
        e,
        "projected_load of a horizontal member: axial component",
    );
    check(
        proj[1],
        qy,
        qy.abs(),
        e,
        "projected_load of a horizontal member: transverse component",
    );
}

/// Converts a two-component vector to `f64`, exactly.
fn f6_pair<T: Float>(v: [T; 2]) -> [f64; 2] {
    v.map(T::to_f64)
}

#[test]
fn horizontal_projection_f64() {
    horizontal_projection::<f64>();
}

#[test]
fn horizontal_projection_f32() {
    horizontal_projection::<f32>();
}
