//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_frame::band::band_ldlt_solve;
use ricemath_frame::frame3d::{combine, rotation};
use ricemath_frame::inclined::inclined_rotation;
use ricemath_frame::linalg::ldlt_solve;
use ricemath_frame::release::{released_local_stiffness, timoshenko_local_stiffness};
use ricemath_frame::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// `got` and `want` agree to `tolerance` of the largest value of `want`.
fn close_all(what: &str, got: &[f64], want: &[f64], tolerance: f64) {
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= tolerance * scale,
            "{what}[{i}]: {g:e}, not {w:e}"
        );
    }
}

#[test]
fn dense_solve_returns_the_solution() {
    law(
        13,
        [
            (1.0, 2.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
        ],
        |[d, p, q, x0, x1]| {
            // A symmetric matrix with a dominant diagonal has a condition number below 10.
            let a = [d + 2.0, p * 0.5, p * 0.5, d + 2.0 + q * 0.5];
            let b = [a[0] * x0 + a[1] * x1, a[2] * x0 + a[3] * x1];
            let (mut m, mut r) = (a, b);
            ldlt_solve(&mut m, &mut r).unwrap();
            close_all("solution", &r, &[x0, x1], 1e-12);
        },
    );
}

#[test]
fn band_solve_equals_dense_solve() {
    law(
        29,
        [
            (2.0, 3.0),
            (-0.5, 0.5),
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
        ],
        |[d, s, r0, r1, r2]| {
            let mut dense = [d, s, 0.0, s, d, s, 0.0, s, d];
            let mut band = [d, 0.0, d, s, d, s];
            let (mut x, mut y) = ([r0, r1, r2], [r0, r1, r2]);
            ldlt_solve(&mut dense, &mut x).unwrap();
            band_ldlt_solve(&mut band, 1, &mut y).unwrap();
            close_all("band", &y, &x, 1e-12);
        },
    );
}

#[test]
fn stiffness_matrices_are_symmetric_and_have_no_force_for_a_rigid_move() {
    law(
        41,
        [(1.0, 300.0), (0.1, 2.0), (0.001, 0.1), (0.5, 8.0)],
        |[e, a, i, l]| {
            let k = frame_local_stiffness(e, a, i, l).unwrap();
            let scale = k[0][0].max(k[1][1]);
            for r in 0..6 {
                for c in 0..6 {
                    assert!(
                        (k[r][c] - k[c][r]).abs() <= 1e-12 * scale,
                        "symmetry {r}{c}"
                    );
                }
                // A move of both ends along the axis, and across it, gives no force.
                let axial = k[r][0] + k[r][3];
                let across = k[r][1] + k[r][4];
                assert!(axial.abs() <= 1e-12 * scale, "axial rigid move, row {r}");
                assert!(across.abs() <= 1e-12 * scale, "lateral rigid move, row {r}");
            }
            let hinged = released_local_stiffness(e, a, i, l, Release::Both).unwrap();
            let shear = timoshenko_local_stiffness(e, e * 0.4, a, a * 0.8, i, l).unwrap();
            for r in 0..6 {
                for c in 0..6 {
                    assert!((hinged[r][c] - hinged[c][r]).abs() <= 1e-12 * scale);
                    assert!((shear[r][c] - shear[c][r]).abs() <= 1e-12 * scale);
                }
            }
        },
    );
}

#[test]
fn fixed_end_forces_scale_with_the_load_and_carry_the_load() {
    law(53, [(-5.0, 5.0), (0.5, 9.0), (0.1, 0.4)], |[w, l, t]| {
        let one = fef_uniform(w, l).unwrap();
        let two = fef_uniform(2.0 * w, l).unwrap();
        for (a, b) in one.iter().zip(&two) {
            assert!(
                (2.0 * a - b).abs() <= 1e-12 * (b.abs() + w.abs()),
                "scale law"
            );
        }
        close(
            "vertical reactions carry the load",
            (one[1] + one[4]).abs(),
            (w * l).abs(),
            1e-12,
        );
        // A load over the whole length is the same load as a linear load with equal ends.
        let linear = fef_linear(w, w, 0.0, l, l).unwrap();
        let partial = fef_partial_uniform(w, 0.0, l, l).unwrap();
        close_all("linear", &linear, &one, 1e-11);
        close_all("partial", &partial, &one, 1e-11);
        // The point load of a part of the length: the reactions carry the load.
        let point = fef_point(w, t * l, l).unwrap();
        close("point load", (point[1] + point[4]).abs(), w.abs(), 1e-12);
    });
}

#[test]
fn thermal_forces_are_linear_in_the_temperature() {
    law(
        61,
        [
            (1.0, 300.0),
            (0.1, 2.0),
            (0.001, 0.1),
            (-30.0, 30.0),
            (-30.0, 30.0),
        ],
        |[e, a, i, dt, g]| {
            let one = fef_thermal(e, a, i, 1.2e-5, dt, g, 0.3).unwrap();
            let two = fef_thermal(e, a, i, 1.2e-5, 2.0 * dt, 2.0 * g, 0.3).unwrap();
            let scale = two.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
            for (x, y) in one.iter().zip(&two) {
                assert!((2.0 * x - y).abs() <= 1e-12 * scale, "scale law");
            }
        },
    );
}

#[test]
fn rotations_are_orthogonal() {
    law(
        67,
        [
            (0.0, core::f64::consts::TAU),
            (-3.0, 3.0),
            (-3.0, 3.0),
            (0.5, 3.0),
            (0.5, 3.0),
        ],
        |[angle, x, y, z, u]| {
            let r = inclined_rotation(angle.cos(), angle.sin()).unwrap();
            for i in 0..3 {
                for j in 0..3 {
                    let dot: f64 = (0..3).map(|k| r[i][k] * r[j][k]).sum();
                    let want = if i == j { 1.0 } else { 0.0 };
                    assert!((dot - want).abs() <= 1e-12, "inclined rotation");
                }
            }
            // The axis x is along the member, the up vector is not parallel to it.
            let r = rotation([0.0; 3], [x + 4.0, y, z], [0.0, u, 1.0]).unwrap();
            for i in 0..3 {
                for j in 0..3 {
                    let dot: f64 = (0..3).map(|k| r[i][k] * r[j][k]).sum();
                    let want = if i == j { 1.0 } else { 0.0 };
                    assert!((dot - want).abs() <= 1e-12, "space rotation");
                }
            }
        },
    );
}

#[test]
fn load_projection_keeps_the_size_of_the_load() {
    law(
        71,
        [(-9.0, 9.0), (-9.0, 9.0), (-4.0, 4.0), (-4.0, 4.0)],
        |[qx, qy, dx, dy]| {
            let (start, end) = ([0.0, 0.0], [dx + 5.0, dy]);
            let local = local_load(qx, qy, start, end).unwrap();
            close(
                "size of the load",
                local[0].hypot(local[1]),
                qx.hypot(qy),
                1e-12,
            );
        },
    );
}

#[test]
fn combination_is_linear() {
    law(
        73,
        [(-9.0, 9.0), (-9.0, 9.0), (-3.0, 3.0), (-3.0, 3.0)],
        |[a, b, f, g]| {
            let mut out = [0.0; 2];
            combine(&[&[a, b], &[b, a]], &[f, g], &mut out).unwrap();
            let scale = (f * a).abs() + (g * b).abs() + (f * b).abs() + (g * a).abs() + 1e-300;
            assert!((out[0] - (f * a + g * b)).abs() <= 1e-12 * scale, "first");
            assert!((out[1] - (f * b + g * a)).abs() <= 1e-12 * scale, "second");
        },
    );
}

#[test]
fn section_forces_scale_with_the_loads() {
    law(
        79,
        [
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (1.0, 8.0),
            (0.0, 1.0),
        ],
        |[a, b, w, n, l, t]| {
            let q = [a, b, 0.0, -a, -b, 0.0];
            let q2 = [2.0 * a, 2.0 * b, 0.0, -2.0 * a, -2.0 * b, 0.0];
            let one = section_forces(q, w, n, l, t * l).unwrap();
            let two = section_forces(q2, 2.0 * w, 2.0 * n, l, t * l).unwrap();
            let scale = two.iter().fold(0.0_f64, |m, v| m.max(v.abs())) + 1e-300;
            for (x, y) in one.iter().zip(&two) {
                assert!((2.0 * x - y).abs() <= 1e-12 * scale, "scale law");
            }
        },
    );
}

#[test]
fn a_cantilever_gives_the_closed_form() {
    law(
        83,
        [
            (10.0, 300.0),
            (0.1, 2.0),
            (0.001, 0.1),
            (0.5, 8.0),
            (0.5, 9.0),
        ],
        |[e, a, i, l, p]| {
            let member = Member {
                start: 0,
                end: 1,
                e,
                area: a,
                inertia: i,
                release: Release::Neither,
            };
            let support = [Support {
                node: 0,
                fix: [true; 3],
                spring: [0.0; 3],
            }];
            let load = [NodalLoad {
                node: 1,
                force: [0.0, p, 0.0],
            }];
            let nodes = [[0.0, 0.0], [l, 0.0]];
            let members = [member];
            let frame = Frame {
                nodes: &nodes,
                members: &members,
                supports: &support,
                loads: &load,
                member_loads: &[],
            };
            let mut work = [0.0; 42];
            let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
            frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
            close(
                "tip deflection",
                disp[4],
                p * l * l * l / (3.0 * e * i),
                1e-9,
            );
            close("tip rotation", disp[5], p * l * l / (2.0 * e * i), 1e-9);
        },
    );
}

#[test]
fn a_bar_gives_the_closed_form() {
    law(
        89,
        [
            (10.0, 300.0),
            (0.1, 2.0),
            (0.001, 0.1),
            (0.5, 8.0),
            (0.5, 9.0),
        ],
        |[e, a, i, l, p]| {
            let nodes = [[0.0, 0.0], [l, 0.0]];
            let bar = [Bar {
                start: 0,
                end: 1,
                e,
                area: a,
            }];
            let fixed = [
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
            let pull = [NodalLoad {
                node: 1,
                force: [p, 0.0, 0.0],
            }];
            let truss = Truss {
                nodes: &nodes,
                bars: &bar,
                supports: &fixed,
                loads: &pull,
            };
            let mut work = [0.0; 20];
            let (mut disp, mut react) = ([0.0; 4], [0.0; 4]);
            truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
            close("bar extension", disp[2], p * l / (e * a), 1e-9);
            let mut force = [0.0];
            bar_forces(&truss, &disp, &mut force).unwrap();
            close("bar force", force[0], p, 1e-9);
        },
    );
}

#[test]
fn the_work_length_follows_its_formula() {
    for n in 0..200 {
        assert_eq!(work_len(n), n * (n + 1));
    }
}
