//! Given the derivations of docs/methods, check one input of each function group against its formula.
use ricemath_frame::diagram::{
    LinearLoad, section_deflection_couple, section_deflection_linear, section_deflection_point,
    section_forces_couple, section_forces_linear, section_forces_point,
};
use ricemath_frame::frame::{frame_solve_p_delta, frame_solve_prescribed, frame_solve_with_axial};
use ricemath_frame::frame3d::{
    Frame3, Member3, NodalLoad3, Section3, Support3, combine, global_stiffness, local_stiffness,
    member_end_forces, rotation, solve, solve_p_delta_gs,
};
use ricemath_frame::release::{
    spring_fixed_end, spring_local_stiffness, timoshenko_global_stiffness,
    timoshenko_local_stiffness,
};
use ricemath_frame::truss::{bar_forces_imposed, truss_solve_imposed};
use ricemath_frame::{
    Bar, Frame, Member, NodalLoad, Release, Support, Truss, fef_couple, fef_linear, fef_point,
    work_len,
};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} against {b}");
}

const Q: [f64; 6] = [2.0, 4.0, 3.0, 0.0, 0.0, 0.0];

#[test]
fn section_forces_obey_equilibrium_of_the_left_part() {
    // Given a cut at x, when the load is added, then N, V and M follow the left free body.
    let h = 1e-4;
    let (p, a, l) = (3.0, 1.0, 4.0);
    let at = |x: f64| section_forces_point(Q, p, a, l, x).unwrap();
    let [n, v, m] = at(2.0);
    close(n, -Q[0], 1e-14);
    close(v, Q[1] + p, 1e-14);
    close(m, 2.0 * Q[1] - Q[2] + p * (2.0 - a), 1e-14);
    // dM/dx = V by central differences on both sides of the load.
    for x in [0.5, 2.5] {
        close((at(x + h)[2] - at(x - h)[2]) / (2.0 * h), at(x)[1], 1e-8);
    }
    // Linear load: V' = w(x) and M' = V inside [a, b]; the resultant is exact after b.
    let (w1, w2, b) = (2.0, 5.0, 3.0);
    let lin = |x: f64| section_forces_linear(Q, w1, w2, a, b, l, x).unwrap();
    let x = 2.0;
    close(
        (lin(x + h)[1] - lin(x - h)[1]) / (2.0 * h),
        w1 + (w2 - w1) * (x - a) / (b - a),
        1e-8,
    );
    close((lin(x + h)[2] - lin(x - h)[2]) / (2.0 * h), lin(x)[1], 1e-8);
    close(lin(3.5)[1], Q[1] + (w1 + w2) * (b - a) * 0.5, 1e-13);
    // Couple: M jumps by -m after a, N and V do not change.
    let m0 = 7.0;
    let c = |x: f64| section_forces_couple(Q, m0, a, l, x).unwrap();
    close(c(2.0)[2] - c(0.5)[2], Q[1] * 1.5 - m0, 1e-13);
    close(c(2.0)[1], Q[1], 1e-14);
}

#[test]
fn section_deflection_obeys_the_beam_equation() {
    // Given zero end displacements, when v'' is taken by central differences, it is M / (E I).
    let (e, i, l, a, h) = (2.0, 3.0, 4.0, 1.5, 1e-3);
    let d = [0.0; 6];
    let second = |f: &dyn Fn(f64) -> f64, x: f64| (f(x + h) - 2.0 * f(x) + f(x - h)) / (h * h);
    let qp = fef_point(3.0, a, l).unwrap();
    let vp = |x: f64| section_deflection_point(d, e, i, 3.0, a, l, x).unwrap()[1];
    let qc = fef_couple(5.0, a, l).unwrap();
    let vc = |x: f64| section_deflection_couple(d, e, i, 5.0, a, l, x).unwrap()[1];
    let load = LinearLoad {
        w1: 2.0,
        w2: 4.0,
        a: 1.0,
        b: 3.0,
    };
    let ql = fef_linear(2.0, 4.0, 1.0, 3.0, l).unwrap();
    let vl = |x: f64| section_deflection_linear(d, e, i, load, l, x).unwrap()[1];
    for x in [0.7, 2.0, 3.4] {
        let mp = section_forces_point(qp, 3.0, a, l, x).unwrap()[2];
        close(second(&vp, x), mp / (e * i), 1e-5);
        let mc = section_forces_couple(qc, 5.0, a, l, x).unwrap()[2];
        close(second(&vc, x), mc / (e * i), 1e-5);
        let ml = section_forces_linear(ql, 2.0, 4.0, 1.0, 3.0, l, x).unwrap()[2];
        close(second(&vl, x), ml / (e * i), 1e-5);
    }
    // The member is held at both ends, so v(0) = v(l) = 0.
    close(vp(l), 0.0, 1e-12);
}

#[test]
fn frame3d_stiffness_entries_follow_the_beam_formulas() {
    let (e, g, ar, iy, iz, j, l) = (210e6, 80e6, 0.01, 2e-5, 8e-5, 1e-5, 3.0);
    let k = local_stiffness(e, g, ar, iy, iz, j, l).unwrap();
    close(k[0][0], e * ar / l, 1e-13);
    close(k[0][6], -e * ar / l, 1e-13);
    close(k[3][3], g * j / l, 1e-13);
    close(k[1][1], 12.0 * e * iz / l.powi(3), 1e-13);
    close(k[1][5], 6.0 * e * iz / (l * l), 1e-13);
    close(k[5][5], 4.0 * e * iz / l, 1e-13);
    close(k[5][11], 2.0 * e * iz / l, 1e-13);
    close(k[2][4], -6.0 * e * iy / (l * l), 1e-13);
    close(k[4][4], 4.0 * e * iy / l, 1e-13);
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / n)
}

#[test]
fn rotation_rows_are_x_then_z_cross_x_then_x_cross_up() {
    let (s, en, up) = ([1.0, 2.0, 3.0], [1.0, 5.0, 7.0], [1.0, 1.0, 0.0]);
    let r = rotation(s, en, up).unwrap();
    let x = unit([en[0] - s[0], en[1] - s[1], en[2] - s[2]]);
    let z = unit(cross(x, up));
    let y = cross(z, x);
    for (row, want) in r.iter().zip([x, y, z]) {
        for (a, b) in row.iter().zip(want) {
            close(*a, b, 1e-14);
        }
    }
    assert!(rotation(s, en, [0.0, 6.0, 8.0]).is_err());
}

#[test]
fn global_stiffness_does_equal_work_with_local() {
    // Given a tilted member, u^T Kg u equals (T u)^T k (T u) for a global displacement u.
    let sec = Section3 {
        e: 210e6,
        g: 80e6,
        area: 0.01,
        iy: 2e-5,
        iz: 8e-5,
        j: 1e-5,
    };
    let (s, en, up) = ([0.0; 3], [1.0, 2.0, 2.0], [0.0, 0.0, 1.0]);
    let kg = global_stiffness(sec, s, en, up).unwrap();
    let kl = local_stiffness(sec.e, sec.g, sec.area, sec.iy, sec.iz, sec.j, 3.0).unwrap();
    let r = rotation(s, en, up).unwrap();
    let u: Vec<f64> = (0..12)
        .map(|n| 1e-3 * (1.0 + 0.37 * f64::from(u8::try_from(n).unwrap()).sin()))
        .collect();
    let ul: Vec<f64> = (0..12)
        .map(|n| (0..3).map(|c| r[n % 3][c] * u[n - n % 3 + c]).sum())
        .collect();
    let work = |k: &[[f64; 12]; 12], v: &[f64]| -> f64 {
        (0..12)
            .map(|a| (0..12).map(|b| v[a] * k[a][b] * v[b]).sum::<f64>())
            .sum()
    };
    close(work(&kg, &u), work(&kl, &ul), 1e-12);
}

type Model3 = (
    Vec<[f64; 3]>,
    Vec<Member3<f64>>,
    Vec<Support3<f64>>,
    Vec<NodalLoad3<f64>>,
);

fn cantilever3(load: [f64; 6]) -> Model3 {
    let m = Member3 {
        start: 0,
        end: 1,
        e: 210e6,
        g: 80e6,
        area: 0.01,
        iy: 2e-5,
        iz: 8e-5,
        j: 1e-5,
        up: [0.0, 1.0, 0.0],
        release: [false; 12],
    };
    (
        vec![[0.0; 3], [3.0, 0.0, 0.0]],
        vec![m],
        vec![Support3 {
            node: 0,
            fixed: [true; 6],
            spring: [0.0; 6],
        }],
        vec![NodalLoad3 { node: 1, load }],
    )
}

#[test]
fn solve_end_forces_and_combine_follow_equilibrium_and_superposition() {
    let (nodes, members, supports, loads) = cantilever3([0.0, -10.0, 0.0, 0.0, 0.0, 0.0]);
    let f = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (mut w, mut d, mut r) = ([0.0; 156], [0.0; 12], [0.0; 12]);
    solve(&f, &mut w, &mut d, &mut r).unwrap();
    close(d[7], -10.0 * 27.0 / (3.0 * 210e6 * 8e-5), 1e-12);
    let mut q = [[0.0; 12]];
    member_end_forces(&f, &d, &mut q).unwrap();
    close(q[0][7], -10.0, 1e-9);
    close(q[0][1], 10.0, 1e-9);
    close(q[0][5] + q[0][11] + 3.0 * q[0][7], 0.0, 1e-9);
    let mut out = [0.0; 12];
    let d2: Vec<f64> = d.iter().map(|v| 2.0 * v).collect();
    combine(&[&d, &d2], &[3.0, -0.5], &mut out).unwrap();
    for (o, v) in out.iter().zip(d) {
        close(*o, 2.0 * v, 1e-14);
    }
}

#[test]
fn p_delta_gs_solves_the_geometric_stiffness_system() {
    let (p, h) = (1000.0, 10.0);
    let (nodes, members, supports, loads) = cantilever3([-p, h, 0.0, 0.0, 0.0, 0.0]);
    let f = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (mut w, mut d, mut r, mut axial) = ([0.0; 156], [0.0; 12], [0.0; 12], [0.0]);
    solve_p_delta_gs(&f, 200, 1e-13, &mut axial, &mut w, &mut d, &mut r).unwrap();
    close(axial[0], -p, 1e-8);
    let (ei, l) = (210e6 * 8e-5, 3.0);
    let fg = axial[0] / (30.0 * l);
    let kvv = 12.0 * ei / l.powi(3) + 36.0 * fg;
    let kvt = -(6.0 * ei / (l * l) + 3.0 * l * fg);
    let ktt = 4.0 * ei / l + 4.0 * l * l * fg;
    close(d[7], h * ktt / (kvv * ktt - kvt * kvt), 1e-8);
}

type Model2 = (
    Vec<[f64; 2]>,
    Vec<Member<f64>>,
    Vec<Support<f64>>,
    Vec<NodalLoad<f64>>,
);

fn column(load: [f64; 3], fix1: [bool; 3]) -> Model2 {
    let m = Member {
        start: 0,
        end: 1,
        e: 1000.0,
        area: 1.0,
        inertia: 1.0,
        release: Release::Neither,
    };
    let mut s = vec![Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    if fix1 != [false; 3] {
        s.push(Support {
            node: 1,
            fix: fix1,
            spring: [0.0; 3],
        });
    }
    (
        vec![[0.0, 0.0], [4.0, 0.0]],
        vec![m],
        s,
        vec![NodalLoad {
            node: 1,
            force: load,
        }],
    )
}

#[test]
fn frame_second_order_adds_the_geometric_stiffness() {
    let (p, h, ei, l) = (50.0, 1.0, 1000.0, 4.0);
    let (nodes, members, supports, loads) = column([-p, h, 0.0], [false; 3]);
    let f = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let hand = |n: f64| {
        let fg = n / (30.0 * l);
        let kvv = 12.0 * ei / l.powi(3) + 36.0 * fg;
        let kvt = -(6.0 * ei / (l * l) + 3.0 * l * fg);
        let ktt = 4.0 * ei / l + 4.0 * l * l * fg;
        h * ktt / (kvv * ktt - kvt * kvt)
    };
    let (mut w, mut d, mut r) = (vec![0.0; work_len(6)], vec![0.0; 6], vec![0.0; 6]);
    frame_solve_with_axial(&f, &[-p], &mut w, &mut d, &mut r).unwrap();
    close(d[4], hand(-p), 1e-10);
    let mut axial = [0.0];
    frame_solve_p_delta(&f, 200, 1e-13, &mut axial, &mut w, &mut d, &mut r).unwrap();
    close(axial[0], -p, 1e-8);
    close(d[4], hand(axial[0]), 1e-8);
}

#[test]
fn frame_prescribed_translation_moves_to_the_right_side() {
    // Given a clamped member whose far end has a prescribed deflection and free rotation (M = 0).
    let (delta, l) = (0.01, 4.0);
    let (nodes, members, supports, loads) = column([0.0; 3], [false, true, false]);
    let f = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut pre = vec![0.0; 6];
    pre[4] = delta;
    let (mut w, mut d, mut r) = (vec![0.0; work_len(6)], vec![0.0; 6], vec![0.0; 6]);
    frame_solve_prescribed(&f, &pre, &mut w, &mut d, &mut r).unwrap();
    close(d[4], delta, 1e-14);
    close(d[5], 1.5 * delta / l, 1e-12);
}

#[test]
fn timoshenko_adds_the_shear_flexibility() {
    let (e, g, a, asr, i, l) = (200.0, 80.0, 0.01, 0.005, 2e-4, 4.0);
    let k = timoshenko_local_stiffness(e, g, a, asr, i, l).unwrap();
    close(
        1.0 / k[1][1],
        l.powi(3) / (12.0 * e * i) + l / (g * asr),
        1e-12,
    );
    let phi = 12.0 * e * i / (g * asr * l * l);
    close(k[2][2], (4.0 + phi) * e * i / (l * (1.0 + phi)), 1e-12);
    close(k[2][5], (2.0 - phi) * e * i / (l * (1.0 + phi)), 1e-12);
    close(k[1][2], 6.0 * e * i / (l * l * (1.0 + phi)), 1e-12);
    let kg = timoshenko_global_stiffness(e, g, a, asr, i, [0.0, 0.0], [l, 0.0]).unwrap();
    for (x, y) in kg.iter().flatten().zip(k.iter().flatten()) {
        close(*x, *y, 1e-12);
    }
}

#[test]
fn spring_condensation_matches_the_series_formulas() {
    let (e, a, i, l, k1, k2) = (200.0, 0.01, 2e-4, 4.0, 1000.0, 3000.0);
    let c = e * i / l;
    let k = spring_local_stiffness(e, a, i, l, k1, k2).unwrap();
    // M = Kr + S; K'rr = Kr M^-1 S.
    let (m11, m12, m22) = (4.0 * c + k1, 2.0 * c, 4.0 * c + k2);
    let det = m11 * m22 - m12 * m12;
    let inv = [[m22 / det, -m12 / det], [-m12 / det, m11 / det]];
    let kr = [[4.0 * c, 2.0 * c], [2.0 * c, 4.0 * c]];
    let s = [k1, k2];
    for (r, row) in kr.iter().enumerate() {
        for cc in 0..2 {
            let want: f64 = (0..2)
                .map(|m| {
                    (0..2).map(|n| row[n] * inv[n][m]).sum::<f64>()
                        * s[m]
                        * f64::from(u8::from(m == cc))
                })
                .sum();
            close(k[[2, 5][r]][[2, 5][cc]], want, 1e-10);
        }
    }
    // Fixed-end moments at the outer nodes are S M^-1 f_r.
    let fef = [0.0, 5.0, 7.0, 0.0, 5.0, -7.0];
    let out = spring_fixed_end(e, i, l, k1, k2, fef).unwrap();
    let z = [
        inv[0][0] * fef[2] + inv[0][1] * fef[5],
        inv[1][0] * fef[2] + inv[1][1] * fef[5],
    ];
    close(out[2], k1 * z[0], 1e-10);
    close(out[5], k2 * z[1], 1e-10);
}

#[test]
fn imposed_strain_and_settlement_follow_hooke() {
    let (e, area, l, eps) = (1000.0, 2.0, 4.0, 0.001);
    let bars = [Bar {
        start: 0,
        end: 1,
        e,
        area,
    }];
    let nodes = [[0.0, 0.0], [l, 0.0]];
    let free = [
        Support {
            node: 0,
            fix: [true, true, false],
            spring: [0.0; 3],
        },
        Support {
            node: 1,
            fix: [false, true, false],
            spring: [0.0; 3],
        },
    ];
    let t = Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &free,
        loads: &[],
    };
    let (mut w, mut d, mut r, mut out) =
        (vec![0.0; work_len(4)], vec![0.0; 4], vec![0.0; 4], [0.0]);
    truss_solve_imposed(&t, &[eps], &[0.0; 4], &mut w, &mut d, &mut r).unwrap();
    close(d[2], eps * l, 1e-12);
    bar_forces_imposed(&t, &[eps], &d, &mut out).unwrap();
    close(out[0], 0.0, 1e-9);
    // Both ends fixed with a prescribed end shift: N = E A (shift / L - strain).
    let held = [
        Support {
            node: 0,
            fix: [true, true, false],
            spring: [0.0; 3],
        },
        Support {
            node: 1,
            fix: [true, true, false],
            spring: [0.0; 3],
        },
    ];
    let t2 = Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &held,
        loads: &[],
    };
    let shift = 0.002;
    let mut pre = [0.0; 4];
    pre[2] = shift;
    truss_solve_imposed(&t2, &[eps], &pre, &mut w, &mut d, &mut r).unwrap();
    bar_forces_imposed(&t2, &[eps], &d, &mut out).unwrap();
    close(out[0], e * area * (shift / l - eps), 1e-10);
    // The support force balances the bar force.
    close(r[2], out[0], 1e-10);
}
