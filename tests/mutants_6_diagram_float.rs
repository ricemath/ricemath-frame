//! Boundary tests for the 8 mutants in `src/diagram.rs`, `src/float.rs` and `src/frame.rs`
//! that `docs/mutants/6-diagram-float.md` lists as equivalent. Each test pins the code fact that
//! makes a mutant equal to the real code, with reference values from exact mathematics.

use ricemath_frame::Float;
use ricemath_frame::diagram::{
    section_deflection, section_deflection_couple, section_deflection_point, section_forces_linear,
};

#[test]
fn linear_load_at_end_station_gives_exact_resultant_and_moment() {
    // Given a uniform 2 on [1, 3] of a member of length 4 and zero end forces, when x == b,
    // then V is the resultant 2 * 2 = 4 and M is 4 times the lever arm 3 - 2 = 1, exactly.
    let v = section_forces_linear([0.0_f64; 6], 2.0, 2.0, 1.0, 3.0, 4.0, 3.0).unwrap();
    assert_eq!(v[0].to_bits(), (-0.0_f64).to_bits());
    assert_eq!(v[1].to_bits(), 4.0_f64.to_bits());
    assert_eq!(v[2].to_bits(), 4.0_f64.to_bits());
    // Given a triangle 0 to 6 on [0, 3] of a member of length 3, when x == b == l, then
    // V = 6 * 3 / 2 = 9 and M = 9 * (3 - 2) = 9 (centroid at 2), exactly.
    let t = section_forces_linear([0.0_f64; 6], 0.0, 6.0, 0.0, 3.0, 3.0, 3.0).unwrap();
    assert_eq!(t[1].to_bits(), 9.0_f64.to_bits());
    assert_eq!(t[2].to_bits(), 9.0_f64.to_bits());
}

#[test]
fn deflection_at_start_matches_unloaded_member_bits() {
    // Given extreme loads, stiffness and signed-zero displacements, when x == 0, then the
    // point and couple results have the bits of the unloaded member (no load term at x == 0).
    let ds = [
        [-0.0_f64; 6],
        [0.0, -0.0, -0.0, 0.0, -0.0, -0.0],
        [0.0, -2.5, 0.5, 0.0, 1.0, -1.0],
    ];
    for d in ds {
        for (e, i) in [(1.0e-300_f64, 1.0e-300), (2.0, 3.0), (1.0e300, 1.0e300)] {
            let plain = section_deflection(d, e, i, 0.0, 4.0, 0.0).unwrap();
            assert_ne!(plain[1].to_bits(), (-0.0_f64).to_bits());
            for p in [1.0e300_f64, -7.0, -0.0] {
                for a in [0.0_f64, 2.0, 4.0] {
                    let v = section_deflection_point(d, e, i, p, a, 4.0, 0.0).unwrap();
                    let c = section_deflection_couple(d, e, i, p, a, 4.0, 0.0).unwrap();
                    for r in [v, c] {
                        assert_eq!(r[0].to_bits(), plain[0].to_bits(), "u p={p} a={a}");
                        assert_eq!(r[1].to_bits(), plain[1].to_bits(), "v p={p} a={a}");
                    }
                }
            }
        }
    }
}

#[test]
fn f32_conversion_of_exact_powers_of_two_has_exact_bits() {
    // Given exact powers of two at the subnormal, normal and overflow limits, when they are
    // converted to f32, then the bits are the exact IEEE 754 encodings, for both signs.
    let cases = [
        (libm::ldexp(1.0, -149), 0x0000_0001_u32),
        (libm::ldexp(1.0, -127), 0x0040_0000),
        (libm::ldexp(1.0, -126), 0x0080_0000),
        (1.0, 0x3f80_0000),
        (libm::ldexp(1.0, 127), 0x7f00_0000),
        (libm::ldexp(1.0, 128), 0x7f80_0000),
    ];
    for (x, bits) in cases {
        assert_eq!(<f32 as Float>::from_f64(x).to_bits(), bits, "{x:e}");
        assert_eq!(
            <f32 as Float>::from_f64(-x).to_bits(),
            bits | 0x8000_0000,
            "{x:e}"
        );
    }
}
