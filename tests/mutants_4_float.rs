//! Boundary tests for `f32::from_f64` near the 3 mutants that the older tests did not catch
//! in `src/float.rs`. All 3 are equivalent (see `docs/mutants/4-float.md`); these tests pin
//! the visible bits at each place: the hidden bit of the significand and the sign bit.
//! The reference is the exact decimal value of the input, rounded by the standard `f32` parser.

use ricemath_frame::Float;

fn same_bits(v: f64) {
    let got = f32::from_f64(v);
    // The exact decimal expansion of `v` (an f64 has at most 767 significant digits), parsed
    // with the correctly rounded parser of the standard library.
    let want: f32 = format!("{v:.800e}").parse().unwrap();
    if want.is_nan() {
        assert!(got.is_nan(), "{v:e}: expected NaN, got {got:e}");
        assert_eq!(
            got.is_sign_negative(),
            v.is_sign_negative(),
            "{v:e}: NaN sign"
        );
    } else {
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "{v:e} ({:#018x})",
            v.to_bits()
        );
    }
}

#[test]
fn sign_bit_is_kept_in_every_exponent_range() {
    let values = [
        0.0_f64,
        f64::MIN_POSITIVE,
        2.0_f64.powi(-150),
        2.0_f64.powi(-149),
        1.5 * 2.0_f64.powi(-149),
        2.0_f64.powi(-127),
        f64::from(f32::MIN_POSITIVE),
        1.0,
        f64::from(f32::MAX),
        2.0_f64.powi(128),
        f64::INFINITY,
        f64::MAX,
    ];
    for v in values {
        same_bits(v);
        same_bits(-v);
    }
    assert_eq!(f32::from_f64(-0.0).to_bits(), 0x8000_0000);
    assert_eq!(f32::from_f64(f64::NEG_INFINITY).to_bits(), 0xff80_0000);
    assert_eq!(f32::from_f64(-1.0).to_bits(), 0xbf80_0000);
}

#[test]
fn hidden_bit_with_all_fraction_bits_set_and_clear() {
    // Every fraction bit set or clear, in the subnormal and the normal f32 ranges, so a
    // change to how the hidden bit joins the fraction would show in the result bits.
    let fraction_mask = (1_u64 << 52) - 1;
    for exponent in [873_u64, 880, 896, 897, 1023, 1150] {
        for fraction in [0, 1, fraction_mask, fraction_mask >> 1, 1 << 51, 1 << 28] {
            let v = f64::from_bits((exponent << 52) | fraction);
            same_bits(v);
            same_bits(-v);
        }
    }
}

#[test]
fn rounding_carry_from_largest_finite_reaches_infinity_with_sign() {
    let just_below_inf = f64::from(f32::MAX) + 2.0_f64.powi(103);
    assert_eq!(f32::from_f64(just_below_inf).to_bits(), 0x7f80_0000);
    assert_eq!(f32::from_f64(-just_below_inf).to_bits(), 0xff80_0000);
}

#[test]
fn deterministic_bit_sweep_matches_exact_decimal_parse() {
    // A fixed linear congruential walk over the f64 bit patterns.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..20_000 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        same_bits(f64::from_bits(state));
        // Fold the exponent into the f32 range so most draws exercise the rounding paths.
        let folded = (state & !(0x7ff_u64 << 52)) | ((860 + (state >> 52) % 300) << 52);
        same_bits(f64::from_bits(folded));
    }
}
