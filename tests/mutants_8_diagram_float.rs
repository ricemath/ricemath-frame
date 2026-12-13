//! Tests that kill mutants in the diagram, float and frame modules.

use ricemath_frame::Float;
use ricemath_frame::diagram::{
    section_deflection, section_deflection_couple, section_deflection_point,
};

#[test]
fn f64_nan_to_f32_keeps_quiet_bit_and_payload() {
    for (hi, want) in [
        (0x7ff8_0000_0000_0000_u64, 0x7fc0_0000_u32),
        (0x7ffc_0000_0000_0000, 0x7fe0_0000),
        (0x7ff0_0000_2000_0000, 0x7fc0_0001),
        (0xfff8_0000_0000_0000, 0xffc0_0000),
    ] {
        let got = <f32 as Float>::from_f64(f64::from_bits(hi)).to_bits();
        assert_eq!(got, want, "{hi:#x}");
    }
}

#[test]
fn deflection_at_zero_keeps_base_sign_of_zero() {
    let l = 4.0_f64;
    for d in [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [-0.0, -0.0, -0.0, -0.0, -0.0, -0.0],
        [0.0, 0.0, -0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, -0.0],
    ] {
        let base = section_deflection(d, 200.0, 2.0, 0.0, l, 0.0).unwrap();
        for s in [3.0, -3.0] {
            let p = section_deflection_point(d, 200.0, 2.0, s, 1.0, l, 0.0).unwrap();
            let c = section_deflection_couple(d, 200.0, 2.0, s, 1.0, l, 0.0).unwrap();
            for k in 0..2 {
                assert_eq!(p[k].to_bits(), base[k].to_bits(), "{d:?} {s} point {k}");
                assert_eq!(c[k].to_bits(), base[k].to_bits(), "{d:?} {s} couple {k}");
            }
        }
    }
}
