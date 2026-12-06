//! Boundary tests for the code near the 8 mutants that the older tests did not catch in
//! `src/diagram.rs`, `src/float.rs` and `src/frame.rs`. All 8 are equivalent (see
//! `docs/mutants/3-diagram-float.md`); these tests pin the visible behaviour at each boundary.

use ricemath_frame::Float;
use ricemath_frame::diagram::{
    section_deflection_couple, section_deflection_point, section_forces_linear,
};

#[test]
fn linear_load_station_at_end_of_load_matches_station_just_inside() {
    let q = [2.0_f64, 4.0, 3.0, 0.0, 0.0, 0.0];
    let at_b = section_forces_linear(q, 2.0, 2.0, 0.0, 2.0, 4.0, 2.0).unwrap();
    assert_eq!(at_b[0].to_bits(), (-2.0_f64).to_bits());
    assert_eq!(at_b[1].to_bits(), 8.0_f64.to_bits());
    assert_eq!(at_b[2].to_bits(), 9.0_f64.to_bits());
    let at_a = section_forces_linear(q, 2.0, 2.0, 1.0, 2.0, 4.0, 1.0).unwrap();
    assert_eq!(at_a[1].to_bits(), 4.0_f64.to_bits());
}

#[test]
fn deflection_at_member_start_is_the_end_displacement() {
    let d = [0.0_f64, 1.5, 0.25, 0.0, 0.0, 0.0];
    let p = section_deflection_point(d, 2.0, 3.0, 5.0, 1.0, 4.0, 0.0).unwrap();
    assert_eq!(p[1].to_bits(), 1.5_f64.to_bits());
    let c = section_deflection_couple(d, 2.0, 3.0, -5.0, 1.0, 4.0, 0.0).unwrap();
    assert_eq!(c[1].to_bits(), 1.5_f64.to_bits());
}

#[test]
fn f32_conversion_rounds_to_nearest_even_at_boundaries() {
    let half_ulp = 2.0_f64.powi(-24);
    assert_eq!(f32::from_f64(1.0 + half_ulp).to_bits(), 1.0_f32.to_bits());
    assert_eq!(
        f32::from_f64(1.0 + 3.0 * half_ulp).to_bits(),
        (1.0_f32 + 2.0_f32.powi(-22)).to_bits()
    );
    assert_eq!(f32::from_f64(2.0_f64.powi(-149)).to_bits(), 1);
    assert_eq!(f32::from_f64(2.0_f64.powi(-150)).to_bits(), 0);
    assert_eq!(f32::from_f64(-2.0_f64.powi(-149)).to_bits(), 0x8000_0001);
    assert_eq!(
        f32::from_f64(f64::from(f32::MAX)).to_bits(),
        f32::MAX.to_bits()
    );
    assert_eq!(f32::from_f64(f64::MAX).to_bits(), f32::INFINITY.to_bits());
    assert_eq!(f32::from_f64(-1.0).to_bits(), (-1.0_f32).to_bits());
    assert_eq!(
        f32::from_f64(f64::NEG_INFINITY).to_bits(),
        f32::NEG_INFINITY.to_bits()
    );
    assert!(f32::from_f64(f64::NAN).is_nan());
}
