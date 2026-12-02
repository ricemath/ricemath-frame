//! Timoshenko stiffness behavior tests.
mod common;
use ricemath_frame::release::{timoshenko_global_stiffness, timoshenko_local_stiffness};
use ricemath_frame::{Error, Float};
fn check<T: Float>() {
    let k = timoshenko_local_stiffness(
        T::from_f64(200.0),
        T::from_f64(80.0),
        T::from_f64(2.0),
        T::from_f64(1.5),
        T::from_f64(3.0),
        T::from_f64(4.0),
    )
    .unwrap();
    for r in 0..6 {
        for s in 0..6 {
            assert!((k[r][s] - k[s][r]).abs().to_f64() < 1e-4);
        }
    }
    let rigid = timoshenko_local_stiffness(200.0, 1.0e30, 2.0, 1.5, 3.0, 4.0).unwrap();
    let eb = ricemath_frame::element::frame_local_stiffness(200.0, 2.0, 3.0, 4.0).unwrap();
    for r in 0..6 {
        for s in 0..6 {
            assert!((rigid[r][s] - eb[r][s]).abs() < 1e-10);
        }
    }
    let g = timoshenko_global_stiffness(200.0_f64, 80.0, 2.0, 1.5, 3.0, [0.0, 0.0], [0.0, 4.0])
        .unwrap();
    assert!(g[0][0] > 0.0);
}
#[test]
fn f64_and_f32_properties() {
    check::<f64>();
    check::<f32>();
}
#[test]
fn errors_name_inputs() {
    assert!(matches!(
        timoshenko_local_stiffness(0.0_f64, 1.0, 1.0, 1.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
}
