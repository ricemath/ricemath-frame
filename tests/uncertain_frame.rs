//! Given/When/Then tests of the uncertain forms of the frame functions.

use ricemath_frame::Release;
use ricemath_frame::element::{
    frame_local_geometric_stiffness, frame_local_geometric_stiffness_u, frame_local_stiffness,
    frame_local_stiffness_u,
};
use ricemath_frame::fixed_end::{
    fef_partial_uniform_u, fef_point, fef_point_propagate, fef_point_u, fef_uniform,
    fef_uniform_propagate, fef_uniform_u,
};
use ricemath_frame::frame3d::{
    amplify_p_delta_af, amplify_p_delta_af_u, local_stiffness, local_stiffness_u,
};
use ricemath_frame::inclined::{inclined_rotation, inclined_rotation_u};
use ricemath_frame::release::{released_local_stiffness, released_local_stiffness_u};
use ricemath_frame::uncertain::{Measured, UncertainError, WarningKind};

fn ex(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

// Given any test point, when the _u function runs, then the value has the bits of the plain
// result, and std_dev 0 for every input gives std_dev 0.
#[test]
fn value_bits_and_exact_inputs() {
    let u = frame_local_stiffness_u(ex(200.0), ex(0.01), ex(2e-4), ex(4.0)).unwrap();
    let plain = frame_local_stiffness(200.0_f64, 0.01, 2e-4, 4.0).unwrap();
    for (ur, pr) in u.iter().zip(plain.iter()) {
        for (uf, pf) in ur.iter().zip(pr.iter()) {
            let f = uf.unwrap();
            assert_eq!(f.value.to_bits(), pf.to_bits());
            assert_eq!(f.std_dev, 0.0);
        }
    }
    let g = frame_local_geometric_stiffness_u(ex(-10.0), ex(4.0)).unwrap();
    let pg = frame_local_geometric_stiffness(-10.0_f64, 4.0).unwrap();
    assert_eq!(g[1][1].unwrap().value.to_bits(), pg[1][1].to_bits());
    let r = inclined_rotation_u(ex(0.6), ex(0.8)).unwrap();
    assert_eq!(
        r[0][1].unwrap().value.to_bits(),
        inclined_rotation(0.6_f64, 0.8).unwrap()[0][1].to_bits()
    );
}

// Given fef_uniform, when w and l have std_dev, then the gradient is the exact derivative.
#[test]
fn gradient_is_exact() {
    let p = fef_uniform_propagate([-10.0, 4.0], [0.5, 0.1], None).unwrap();
    // out[1] = -w l / 2, out[2] = -w l^2 / 12
    assert_eq!(p.gradient[1], [-2.0, 5.0]);
    assert_eq!(p.gradient[2], [-16.0 / 12.0, 80.0 / 12.0]);
    let f = p.outputs[1].unwrap();
    let want = ((2.0_f64 * 0.5).powi(2) + (5.0_f64 * 0.1).powi(2)).sqrt();
    assert!((f.std_dev - want).abs() < 1e-12);
}

// Given correlated inputs, when propagated, then the std_dev matches a fixed-seed Monte Carlo run.
#[test]
fn monte_carlo_with_correlation() {
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let p = fef_uniform_propagate([-10.0, 4.0], [0.5, 0.1], Some(&r)).unwrap();
    let got = p.outputs[2].unwrap().std_dev;
    let mut seed = 12345_u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(seed >> 32).unwrap()) / 4_294_967_296.0
    };
    let mut gauss = || {
        let (a, b) = (next().max(1e-300), next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    };
    let (mut s, mut s2, n) = (0.0, 0.0, 200_000);
    for _ in 0..n {
        let (z1, z2) = (gauss(), gauss());
        let w = -10.0 + 0.5 * z1;
        let l = 4.0 + 0.1 * (0.8 * z1 + 0.6 * z2);
        let v = fef_uniform(w, l).unwrap()[2];
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    let mc = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(got >= 0.99 * mc && got <= 1.05 * mc, "{got} {mc}");
}

// Given a nominal point within 2 std_dev of a limit, when run, then near_limit names the input.
#[test]
fn near_limit_names_the_input() {
    let u = fef_partial_uniform_u(m(-10.0, 0.0), m(0.5, 0.3), m(2.0, 0.0), m(4.0, 0.0)).unwrap();
    let w = u[1].unwrap().warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "a"));
    assert_eq!(w.to_string(), "near_limit: a");
    let far = fef_partial_uniform_u(m(-10.0, 0.0), m(1.0, 0.1), m(2.0, 0.0), m(4.0, 0.0)).unwrap();
    assert!(far[1].unwrap().warning.is_none());
    let k = fef_uniform_u(m(1.0, 0.0), m(1.0, 0.6)).unwrap();
    assert_eq!(k[1].unwrap().warning.unwrap().input, "l");
}

// Given a nominal value outside the range, when run, then the plain error comes back.
#[test]
fn nominal_outside_range_is_an_error() {
    let e = fef_uniform_u(m(1.0, 0.0), m(-1.0, 0.1)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    assert_eq!(
        fef_uniform(1.0, -1.0).unwrap_err().to_string(),
        e.to_string()
    );
}

// Given a single-output function, when p approaches p_cr, then it warns; the value matches plain.
#[test]
fn single_output() {
    let u = amplify_p_delta_af_u(m(2.0, 0.1), m(95.0, 3.0), m(100.0, 0.0)).unwrap();
    assert_eq!(u.warning.unwrap().input, "p");
    assert_eq!(
        u.value.to_bits(),
        amplify_p_delta_af(2.0_f64, 95.0, 100.0).unwrap().to_bits()
    );
}

// Given a bad std_dev or a bad correlation matrix, when run, then an error names it.
#[test]
fn bad_inputs() {
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert_eq!(
        fef_uniform_propagate([1.0, 1.0], [0.1, f64::INFINITY], None).unwrap_err(),
        UncertainError::BadStdDev { input: "l" }
    );
    let bad =
        |r: [[f64; 2]; 2]| fef_uniform_propagate([1.0, 1.0], [0.1, 0.1], Some(&r)).unwrap_err();
    for r in [[[1.0, 0.5], [0.4, 1.0]], [[2.0, 0.0], [0.0, 1.0]]] {
        assert!(matches!(bad(r), UncertainError::BadCorrelation { .. }));
    }
    let r3 = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    let e = fef_point_propagate([1.0, 0.5, 2.0], [0.1; 3], Some(&r3)).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
}

// Given other functions, when run with f32, then the value is the f64 value rounded once.
#[test]
fn matrices_and_f32() {
    let ex = Measured::exact;
    let u = local_stiffness_u(
        ex(200.0),
        ex(80.0),
        ex(0.01),
        ex(2e-4),
        ex(3e-4),
        ex(1e-4),
        m(4.0, 0.1),
    )
    .unwrap();
    let plain = local_stiffness(200.0_f64, 80.0, 0.01, 2e-4, 3e-4, 1e-4, 4.0).unwrap();
    assert_eq!(u[0][0].unwrap().value.to_bits(), plain[0][0].to_bits());
    assert!(u[0][0].unwrap().std_dev > 0.0);
    let r = released_local_stiffness_u(ex(200.0), ex(0.01), ex(2e-4), m(4.0, 0.1), Release::Both)
        .unwrap();
    let pr = released_local_stiffness(200.0_f64, 0.01, 2e-4, 4.0, Release::Both).unwrap();
    assert_eq!(r[1][1].unwrap().value.to_bits(), pr[1][1].to_bits());
    let f = Measured::new(10.0_f32, 0.1).unwrap();
    let pt = fef_point_u(f, Measured::exact(1.5_f32), Measured::exact(5.0_f32)).unwrap();
    let want = fef_point(10.0_f32, 1.5, 5.0).unwrap()[1];
    assert!((pt[1].unwrap().value - want).abs() <= want.abs() * 1e-6);
}
