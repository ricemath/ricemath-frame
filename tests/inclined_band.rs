//! Given inclined supports and banded storage, check against closed-form references.
//! The references are derived by hand in each test (no fixture file): the free-direction
//! spring balance for the inclined roller, and the closed form `x_i = i (n + 1 - i) / 2` of the
//! tridiagonal system `[-1, 2, -1] x = 1`.
use ricemath_frame::Error;
use ricemath_frame::band::{band_from_dense, band_ldlt_solve, half_bandwidth};
use ricemath_frame::inclined::{inclined_restore, inclined_restrain, inclined_rotation};
use ricemath_frame::linalg::ldlt_solve;

#[test]
fn inclined_roller_on_springs_moves_along_the_surface() {
    let (c, s) = (0.6_f64, 0.8_f64);
    let (kx, ky, kr, p) = (10.0_f64, 20.0, 5.0, 7.0);
    let mut k = [kx, 0.0, 0.0, 0.0, ky, 0.0, 0.0, 0.0, kr];
    let mut f = [p, 0.0, 0.0];
    inclined_restrain(&mut k, &mut f, 0, c, s).unwrap();
    ldlt_solve(&mut k, &mut f).unwrap();
    inclined_restore(&mut f, 0, c, s).unwrap();
    // Balance along the surface: p c = d (kx c^2 + ky s^2); u = d (c, s).
    let d = p * c / (kx * c * c + ky * s * s);
    assert!((f[0] - d * c).abs() < 1e-14);
    assert!((f[1] - d * s).abs() < 1e-14);
    assert_eq!(f[2], 0.0);
}

#[test]
fn horizontal_surface_fixes_only_the_vertical_dof_of_that_node() {
    let mut k = [0.0_f64; 36];
    for i in 0..6_u32 {
        k[i as usize * 6 + i as usize] = 2.0 + f64::from(i);
    }
    let mut f = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    inclined_restrain(&mut k, &mut f, 1, 1.0, 0.0).unwrap();
    assert_eq!(f, [1.0, 2.0, 3.0, 4.0, 0.0, 6.0]);
    assert_eq!(k[4 * 6 + 4], 1.0);
    assert_eq!(k[3 * 6 + 3], 5.0);
}

#[test]
fn rotation_matrix_and_input_errors() {
    let t = inclined_rotation(0.6_f64, 0.8).unwrap();
    assert_eq!(t, [[0.6, 0.8, 0.0], [-0.8, 0.6, 0.0], [0.0, 0.0, 1.0]]);
    assert!(matches!(
        inclined_rotation(1.0_f64, 1.0),
        Err(Error::InvalidInput { name: "cos", .. })
    ));
    let mut k = [1.0_f64; 9];
    let mut f = [0.0_f64; 3];
    assert!(matches!(
        inclined_restrain(&mut k, &mut f, 1, 1.0, 0.0),
        Err(Error::InvalidInput { name: "node", .. })
    ));
    assert!(matches!(
        inclined_restrain(&mut k[..4], &mut f, 0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        inclined_restore(&mut f, 2, 1.0, 0.0),
        Err(Error::InvalidInput { name: "node", .. })
    ));
}

#[test]
fn tridiagonal_band_matches_closed_form() {
    let n = 6;
    let mut band = vec![0.0_f64; n * 2];
    for i in 0..n {
        band[i * 2] = 2.0;
        if i > 0 {
            band[i * 2 + 1] = -1.0;
        }
    }
    let mut b = vec![1.0_f64; n];
    band_ldlt_solve(&mut band, 1, &mut b).unwrap();
    for (i, x) in b.iter().enumerate() {
        let m = f64::from(u32::try_from(i + 1).unwrap());
        let want = m * (f64::from(u32::try_from(n).unwrap()) + 1.0 - m) / 2.0;
        assert!((x - want).abs() < 1e-13, "{i} {x}");
    }
}

#[test]
fn pentadiagonal_band_recovers_a_chosen_solution() {
    let n = 9;
    let mut a = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..n {
            a[i * n + j] = match i.abs_diff(j) {
                0 => 6.0,
                1 => -2.0,
                2 => 0.5,
                _ => 0.0,
            };
        }
    }
    let x: Vec<f64> = (0..n)
        .map(|i| f64::from(u32::try_from(i).unwrap()) - 3.5)
        .collect();
    let mut b: Vec<f64> = (0..n)
        .map(|i| (0..n).map(|j| a[i * n + j] * x[j]).sum())
        .collect();
    let bw = half_bandwidth(&a, n).unwrap();
    assert_eq!(bw, 2);
    let mut band = vec![0.0_f64; n * (bw + 1)];
    band_from_dense(&a, n, bw, &mut band).unwrap();
    band_ldlt_solve(&mut band, bw, &mut b).unwrap();
    for (got, want) in b.iter().zip(&x) {
        assert!((got - want).abs() < 1e-12);
    }
}

#[test]
fn band_reports_mechanism_and_short_slices_and_f32() {
    let mut band = [1.0_f64, 0.0, 1.0, 1.0];
    let mut b = [1.0_f64, 1.0];
    assert_eq!(
        band_ldlt_solve(&mut band, 1, &mut b),
        Err(Error::Unstable { dof: 1 })
    );
    let mut band = [1.0_f64; 3];
    assert!(matches!(
        band_ldlt_solve(&mut band, 1, &mut b),
        Err(Error::InvalidInput { name: "band", .. })
    ));
    assert!(matches!(
        half_bandwidth(&[1.0_f64; 3], 2),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    let mut out = [0.0_f64; 3];
    assert!(matches!(
        band_from_dense(&[1.0_f64; 4], 2, 1, &mut out),
        Err(Error::InvalidInput { name: "band", .. })
    ));
    let mut band = [2.0_f32, 0.0, 2.0, -1.0];
    let mut b = [1.0_f32, 1.0];
    band_ldlt_solve(&mut band, 1, &mut b).unwrap();
    assert!((b[0] - 1.0).abs() < 1e-6 && (b[1] - 1.0).abs() < 1e-6);
}
