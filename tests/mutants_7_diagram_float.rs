//! Boundary tests for the deflection correction at the start of a member.

use ricemath_frame::diagram::{
    section_deflection, section_deflection_couple, section_deflection_point,
};

const D: [f64; 6] = [0.0, 0.25, -0.5, 0.0, 0.75, 0.125];

#[test]
fn point_load_deflection_at_start_equals_end_value_bits() {
    // Given a load inside the member, when the station is exactly 0, then the result is the
    // plain end-value interpolation, bit for bit.
    let v = section_deflection_point(D, 2.0, 3.0, 1.5, 1.0, 2.0, 0.0).unwrap();
    let r = section_deflection(D, 2.0, 3.0, 0.0, 2.0, 0.0).unwrap();
    assert_eq!(v[0].to_bits(), r[0].to_bits());
    assert_eq!(v[1].to_bits(), r[1].to_bits());
}

#[test]
fn couple_deflection_at_start_equals_end_value_bits() {
    // Same boundary for the couple case.
    let v = section_deflection_couple(D, 2.0, 3.0, 1.5, 1.0, 2.0, 0.0).unwrap();
    let r = section_deflection(D, 2.0, 3.0, 0.0, 2.0, 0.0).unwrap();
    assert_eq!(v[0].to_bits(), r[0].to_bits());
    assert_eq!(v[1].to_bits(), r[1].to_bits());
}
