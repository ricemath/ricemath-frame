//! Tests for the code facts that make the 8 mutants in `src/diagram.rs`, `src/float.rs` and
//! `src/frame.rs` equivalent (see `docs/mutants/5-diagram-float.md`). If one of these facts
//! breaks, the matching mutant can become visible, and a test here fails first.

use ricemath_frame::Float;
use ricemath_frame::diagram::{
    section_deflection, section_deflection_couple, section_deflection_point,
    section_forces_linear,
};

#[test]
fn deflection_at_start_is_positive_zero_for_negative_zero_displacement() {
    // Given end displacements of -0 only, when x is 0, then v is +0 (never -0),
    // so adding a signed zero load term at x == 0 leaves the bits unchanged.
    let d = [-0.0_f64; 6];
    let plain = section_deflection(d, 2.0, 3.0, 0.0, 4.0, 0.0).unwrap();
    assert_eq!(plain[1].to_bits(), 0.0_f64.to_bits());
    for p in [5.0_f64, -5.0] {
        for a in [0.0_f64, 1.0, 4.0] {
            let v = section_deflection_point(d, 2.0, 3.0, p, a, 4.0, 0.0).unwrap();
            assert_eq!(v[1].to_bits(), 0.0_f64.to_bits(), "point p={p} a={a}");
            let c = section_deflection_couple(d, 2.0, 3.0, p, a, 4.0, 0.0).unwrap();
            assert_eq!(c[1].to_bits(), 0.0_f64.to_bits(), "couple m={p} a={a}");
        }
    }
}

#[test]
fn deflection_at_start_keeps_nonzero_end_displacement_bits() {
    // Given a nonzero start displacement, when x is 0, then the load adds nothing to it.
    let d = [0.0_f64, -1.5, 0.25, 0.0, 0.0, 0.0];
    for p in [7.0_f64, -7.0] {
        let v = section_deflection_point(d, 2.0, 3.0, p, 0.0, 4.0, 0.0).unwrap();
        assert_eq!(v[1].to_bits(), (-1.5_f64).to_bits());
        let c = section_deflection_couple(d, 2.0, 3.0, p, 0.0, 4.0, 0.0).unwrap();
        assert_eq!(c[1].to_bits(), (-1.5_f64).to_bits());
    }
}

#[test]
fn linear_load_station_exactly_at_end_of_load_has_full_resultant() {
    // Given w1 = 2, w2 = 6 on [0, 2], when x == b, then the shear has the full resultant
    // (2 + 6) / 2 * 2 = 8 added to V1 = 4, and the result equals the one past b on the
    // same member (no load beyond b).
    let q = [3.0_f64, 4.0, 0.0, 0.0, 0.0, 0.0];
    let at_b = section_forces_linear(q, 2.0, 6.0, 0.0, 2.0, 4.0, 2.0).unwrap();
    assert_eq!(at_b[0].to_bits(), (-3.0_f64).to_bits());
    assert_eq!(at_b[1].to_bits(), 12.0_f64.to_bits());
    let at_end = section_forces_linear(q, 2.0, 6.0, 0.0, 2.0, 4.0, 4.0).unwrap();
    assert_eq!(at_end[1].to_bits(), at_b[1].to_bits());
    let at_l = section_forces_linear(q, 2.0, 6.0, 0.0, 2.0, 2.0, 2.0).unwrap();
    assert_eq!(at_l, at_b);
}

#[test]
fn f32_conversion_sign_bit_is_independent_of_magnitude() {
    // Given each class of value (zero, subnormal, normal, carry to infinity, infinity, NaN),
    // when the sign is flipped, then only bit 31 of the f32 result changes.
    let values = [
        0.0_f64,
        2.0_f64.powi(-149),
        1.0,
        f64::from(f32::MAX),
        f64::from(f32::MAX) * (1.0 + 2.0_f64.powi(-25)),
        f64::INFINITY,
        f64::NAN,
    ];
    for v in values {
        let pos = f32::from_f64(v).to_bits();
        let neg = f32::from_f64(-v).to_bits();
        assert_eq!(pos & 0x8000_0000, 0, "v={v}");
        assert_eq!(neg, pos | 0x8000_0000, "v={v}");
    }
}
