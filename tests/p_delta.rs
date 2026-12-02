//! Given a cantilever, second-order solves preserve the linear limit and stiffen in tension.
use ricemath_frame::frame::{frame_solve_p_delta, frame_solve_with_axial};
use ricemath_frame::{Error, Float, Frame, Member, NodalLoad, Release, Support, frame_solve};

fn column<T: Float>() {
    let nodes: Vec<_> = (0..=8).map(|i| [T::ZERO, T::from_f64(f64::from(i))]).collect();
    let members: Vec<_> = (0..8).map(|i| Member { start: i, end: i + 1,
        e: T::from_f64(1000.0), area: T::ONE, inertia: T::ONE, release: Release::Neither }).collect();
    let supports = [Support { node: 0, fix: [true; 3], spring: [T::ZERO; 3] }];
    let loads = [NodalLoad { node: 8, force: [T::ONE, T::from_f64(-20.0), T::ZERO] }];
    let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
    let (mut w, mut d, mut r) = (vec![T::ZERO; 756], vec![T::ZERO; 27], vec![T::ZERO; 27]);
    frame_solve(&frame, &mut w, &mut d, &mut r).unwrap();
    let linear = (d.clone(), r.clone());
    frame_solve_with_axial(&frame, &[T::ZERO; 8], &mut w, &mut d, &mut r).unwrap();
    for (a, b) in d.iter().chain(&r).zip(linear.0.iter().chain(&linear.1)) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
    frame_solve_with_axial(&frame, &[T::from_f64(20.0); 8], &mut w, &mut d, &mut r).unwrap();
    assert!(d[24] < linear.0[24]);
    let mut axial = [T::from_f64(999.0); 8];
    let count = frame_solve_p_delta(&frame, 50, T::from_f64(1e-5), &mut axial, &mut w, &mut d, &mut r).unwrap();
    assert!((2..=50).contains(&count));
    let u = 8.0 * (20.0_f64 / 1000.0).sqrt();
    let exact = 512.0 / 3000.0 * 3.0 * (u.tan() - u) / u.powi(3);
    assert!((d[24].to_f64() / exact - 1.0).abs() < 0.01);
    assert!(axial.iter().all(|a| (a.to_f64() + 20.0).abs() < 0.001));
    assert!(matches!(frame_solve_p_delta(&frame, 1, T::from_f64(1e-5), &mut axial, &mut w, &mut d, &mut r), Err(Error::NoValue { .. })));
}
#[test]
fn linear_limit_closed_form_and_tension() { column::<f64>(); column::<f32>(); }
