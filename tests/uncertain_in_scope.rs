//! Given/When/Then tests of the `_u` and `_propagate` forms of the 17 in-scope functions that had
//! none: values, derivatives (central differences of the plain function), correlation, near_limit.

use ricemath_frame::Release;
use ricemath_frame::diagram::{
    LinearLoad, section_deflection, section_deflection_couple, section_deflection_linear,
    section_deflection_point, section_forces, section_forces_couple, section_forces_linear,
    section_forces_point,
};
use ricemath_frame::diagram::{
    section_deflection_couple_propagate, section_deflection_linear_propagate,
    section_deflection_point_propagate, section_deflection_propagate,
    section_forces_couple_propagate, section_forces_linear_propagate,
    section_forces_point_propagate, section_forces_propagate, section_forces_u,
};
use ricemath_frame::element::{
    frame_global_geometric_stiffness, frame_global_geometric_stiffness_propagate,
    frame_global_stiffness, frame_global_stiffness_propagate, truss_global_stiffness,
    truss_global_stiffness_propagate,
};
use ricemath_frame::frame3d::{Section3, global_stiffness, global_stiffness_propagate};
use ricemath_frame::projection::{
    local_load, local_load_propagate, projected_load, projected_load_propagate,
};
use ricemath_frame::release::{
    released_fixed_end, released_fixed_end_propagate, spring_fixed_end, spring_fixed_end_propagate,
    timoshenko_global_stiffness, timoshenko_global_stiffness_propagate,
};
use ricemath_frame::uncertain::{Measured, WarningKind};

const F6: [f64; 6] = [0.0, -10.0, -13.3, 0.0, -10.0, 13.3];
const Q: [f64; 6] = [1.0, 2.0, -3.0, -1.0, 4.0, 5.0];
const D: [f64; 6] = [0.0, 0.001, 0.002, 0.0, 0.003, -0.002];

fn flat2<const R: usize, const C: usize>(m: [[f64; C]; R]) -> Vec<f64> {
    m.iter().flatten().copied().collect()
}

fn arr<const N: usize>(x: &[f64]) -> [f64; N] {
    x.try_into().unwrap()
}

/// Checks one function: the gradient against central differences, the std_dev against
/// sqrt(g C g^T) with the identity and with an equicorrelation matrix.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    plain: impl Fn(&[f64]) -> Vec<f64>,
    prop: impl Fn(
        [f64; N],
        [f64; N],
        Option<&[[f64; N]; N]>,
    ) -> ricemath_frame::uncertain::PropagatedMany<f64, M, N>,
) {
    let s: [f64; N] = x.map(|v| 0.01 * (v.abs() + 0.1));
    let base = plain(&x);
    assert_eq!(base.len(), M, "{name}");
    let mut corr = [[0.5; N]; N];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let p0 = prop(x, s, None);
    let p1 = prop(x, s, Some(&corr));
    for o in 0..M {
        let scale = p0.gradient[o].iter().fold(0.0_f64, |a, g| a.max(g.abs()));
        for i in 0..N {
            let h = if x[i] == 0.0 { 1e-6 } else { 1e-6 * x[i].abs() };
            let (mut up, mut dn) = (x, x);
            up[i] += h;
            dn[i] -= h;
            let fd = (plain(&up)[o] - plain(&dn)[o]) / (2.0 * h);
            let g = p0.gradient[o][i];
            assert!(
                (g - fd).abs() <= 1e-5 * scale + 1e-9,
                "{name} out {o} in {i}: {g} vs {fd}"
            );
        }
        let (mut v0, mut v1) = (0.0, 0.0);
        for i in 0..N {
            for j in 0..N {
                let t = p0.gradient[o][i] * p0.gradient[o][j] * s[i] * s[j];
                v1 += t * corr[i][j];
                if i == j {
                    v0 += t;
                }
            }
        }
        let (a, b) = (p0.outputs[o].unwrap(), p1.outputs[o].unwrap());
        assert_eq!(a.value.to_bits(), base[o].to_bits(), "{name} value {o}");
        let tol = |w: f64| 1e-9 * w.abs() + 1e-12;
        assert!(
            (a.std_dev - v0.sqrt()).abs() <= tol(v0.sqrt()),
            "{name} {o}"
        );
        assert!(
            (b.std_dev - v1.max(0.0).sqrt()).abs() <= tol(v1.sqrt()),
            "{name} {o}"
        );
    }
}

// Given each real gap, when its _propagate form runs at a correlated point, then values, derivatives
// and the correlation-aware std_dev agree with the plain function.
#[test]
fn plane_element_matrices() {
    check::<7, 36>(
        "frame_global_stiffness",
        [200.0, 0.01, 0.0002, 0.0, 0.0, 3.0, 4.0],
        |x| flat2(frame_global_stiffness(x[0], x[1], x[2], [x[3], x[4]], [x[5], x[6]]).unwrap()),
        |v, s, c| frame_global_stiffness_propagate(v, s, c).unwrap(),
    );
    check::<6, 16>(
        "truss_global_stiffness",
        [200.0, 0.01, 0.0, 0.0, 3.0, 4.0],
        |x| flat2(truss_global_stiffness(x[0], x[1], [x[2], x[3]], [x[4], x[5]]).unwrap()),
        |v, s, c| truss_global_stiffness_propagate(v, s, c).unwrap(),
    );
    check::<5, 36>(
        "frame_global_geometric_stiffness",
        [-10.0, 0.0, 0.0, 3.0, 4.0],
        |x| flat2(frame_global_geometric_stiffness(x[0], [x[1], x[2]], [x[3], x[4]]).unwrap()),
        |v, s, c| frame_global_geometric_stiffness_propagate(v, s, c).unwrap(),
    );
    check::<9, 36>(
        "timoshenko_global_stiffness",
        [200.0, 80.0, 0.01, 0.005, 0.0002, 0.0, 0.0, 3.0, 4.0],
        |x| {
            flat2(
                timoshenko_global_stiffness(
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    x[4],
                    [x[5], x[6]],
                    [x[7], x[8]],
                )
                .unwrap(),
            )
        },
        |v, s, c| timoshenko_global_stiffness_propagate(v, s, c).unwrap(),
    );
}

#[test]
fn space_element_matrix() {
    check::<15, 144>(
        "global_stiffness",
        [
            200.0, 80.0, 0.01, 0.0002, 0.0003, 0.0001, 0.0, 0.0, 0.0, 0.0, 4.0, 0.0, 1.0, 0.0, 0.0,
        ],
        |x| {
            let sec = Section3 {
                e: x[0],
                g: x[1],
                area: x[2],
                iy: x[3],
                iz: x[4],
                j: x[5],
            };
            flat2(
                global_stiffness(
                    sec,
                    [x[6], x[7], x[8]],
                    [x[9], x[10], x[11]],
                    [x[12], x[13], x[14]],
                )
                .unwrap(),
            )
        },
        |v, s, c| global_stiffness_propagate(v, s, c).unwrap(),
    );
}

#[test]
fn loads_and_fixed_end_forces() {
    check::<6, 2>(
        "local_load",
        [1.0, -2.0, 0.0, 0.0, 3.0, 4.0],
        |x| {
            local_load(x[0], x[1], [x[2], x[3]], [x[4], x[5]])
                .unwrap()
                .to_vec()
        },
        |v, s, c| local_load_propagate(v, s, c).unwrap(),
    );
    check::<5, 2>(
        "projected_load",
        [-2.0, 0.0, 0.0, 3.0, 4.0],
        |x| {
            projected_load(x[0], [x[1], x[2]], [x[3], x[4]])
                .unwrap()
                .to_vec()
        },
        |v, s, c| projected_load_propagate(v, s, c).unwrap(),
    );
    for release in [Release::Start, Release::End, Release::Both] {
        check::<7, 6>(
            "released_fixed_end",
            [4.0, F6[0], F6[1], F6[2], F6[3], F6[4], F6[5]],
            |x| {
                released_fixed_end(x[0], arr(&x[1..]), release)
                    .unwrap()
                    .to_vec()
            },
            |v, s, c| released_fixed_end_propagate(v, s, c, release).unwrap(),
        );
    }
    check::<11, 6>(
        "spring_fixed_end",
        [
            200.0, 0.0002, 4.0, 1000.0, 2000.0, F6[0], F6[1], F6[2], F6[3], F6[4], F6[5],
        ],
        |x| {
            spring_fixed_end(x[0], x[1], x[2], x[3], x[4], arr(&x[5..]))
                .unwrap()
                .to_vec()
        },
        |v, s, c| spring_fixed_end_propagate(v, s, c).unwrap(),
    );
}

#[test]
fn section_functions_with_a_seam() {
    let with = |head: &[f64], tail: &[f64]| [head, tail].concat();
    check::<10, 3>(
        "section_forces",
        with(&Q, &[2.0, 1.0, 5.0, 1.5]).try_into().unwrap(),
        |x| {
            section_forces(arr(&x[..6]), x[6], x[7], x[8], x[9])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_forces_propagate(v, s, c).unwrap(),
    );
    check::<11, 2>(
        "section_deflection",
        with(&D, &[200.0, 0.0002, 2.0, 5.0, 1.5])
            .try_into()
            .unwrap(),
        |x| {
            section_deflection(arr(&x[..6]), x[6], x[7], x[8], x[9], x[10])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_deflection_propagate(v, s, c).unwrap(),
    );
    check::<10, 3>(
        "section_forces_point",
        with(&Q, &[10.0, 1.5, 5.0, 3.0]).try_into().unwrap(),
        |x| {
            section_forces_point(arr(&x[..6]), x[6], x[7], x[8], x[9])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_forces_point_propagate(v, s, c).unwrap(),
    );
    check::<10, 3>(
        "section_forces_couple",
        with(&Q, &[7.0, 1.5, 5.0, 3.0]).try_into().unwrap(),
        |x| {
            section_forces_couple(arr(&x[..6]), x[6], x[7], x[8], x[9])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_forces_couple_propagate(v, s, c).unwrap(),
    );
    check::<12, 3>(
        "section_forces_linear",
        with(&Q, &[2.0, 6.0, 1.0, 3.0, 5.0, 4.0])
            .try_into()
            .unwrap(),
        |x| {
            section_forces_linear(arr(&x[..6]), x[6], x[7], x[8], x[9], x[10], x[11])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_forces_linear_propagate(v, s, c).unwrap(),
    );
    check::<12, 2>(
        "section_deflection_point",
        with(&D, &[200.0, 0.0002, 10.0, 1.5, 5.0, 3.0])
            .try_into()
            .unwrap(),
        |x| {
            section_deflection_point(arr(&x[..6]), x[6], x[7], x[8], x[9], x[10], x[11])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_deflection_point_propagate(v, s, c).unwrap(),
    );
    check::<12, 2>(
        "section_deflection_couple",
        with(&D, &[200.0, 0.0002, 7.0, 1.5, 5.0, 3.0])
            .try_into()
            .unwrap(),
        |x| {
            section_deflection_couple(arr(&x[..6]), x[6], x[7], x[8], x[9], x[10], x[11])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_deflection_couple_propagate(v, s, c).unwrap(),
    );
    check::<14, 2>(
        "section_deflection_linear",
        with(&D, &[200.0, 0.0002, 2.0, 6.0, 1.0, 3.0, 5.0, 4.0])
            .try_into()
            .unwrap(),
        |x| {
            let load = LinearLoad {
                w1: x[8],
                w2: x[9],
                a: x[10],
                b: x[11],
            };
            section_deflection_linear(arr(&x[..6]), x[6], x[7], load, x[12], x[13])
                .unwrap()
                .to_vec()
        },
        |v, s, c| section_deflection_linear_propagate(v, s, c).unwrap(),
    );
}

// Given a station within 2 std_dev of the end of the member, when run, then near_limit names x.
#[test]
fn near_limit_at_the_end_of_the_member() {
    let q = Q.map(|v| Measured::new(v, 0.0).unwrap());
    let m = |v, s| Measured::new(v, s).unwrap();
    let u = section_forces_u(
        q[0],
        q[1],
        q[2],
        q[3],
        q[4],
        q[5],
        m(2.0, 0.0),
        m(1.0, 0.0),
        m(5.0, 0.0),
        m(4.9, 0.1),
    )
    .unwrap();
    let w = u[1].unwrap().warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "x"));
    let far = section_forces_u(
        q[0],
        q[1],
        q[2],
        q[3],
        q[4],
        q[5],
        m(2.0, 0.0),
        m(1.0, 0.0),
        m(5.0, 0.0),
        m(2.0, 0.1),
    )
    .unwrap();
    assert!(far[1].unwrap().warning.is_none());
}

// Given a station outside the member, when run, then the plain error comes back.
#[test]
fn station_outside_is_an_error() {
    let q = Q.map(|v| Measured::new(v, 0.0).unwrap());
    let m = |v, s| Measured::new(v, s).unwrap();
    let r = section_forces_u(
        q[0],
        q[1],
        q[2],
        q[3],
        q[4],
        q[5],
        m(2.0, 0.0),
        m(1.0, 0.0),
        m(5.0, 0.0),
        m(6.0, 0.1),
    );
    assert!(r.is_err());
}
