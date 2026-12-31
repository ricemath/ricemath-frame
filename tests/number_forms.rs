//! Number forms preserve plain results and validate exact inputs.

use ricemath_frame::{Error, fef_uniform, fef_uniform_ratio};

// Given integer and ratio loads, when evaluated, then the plain result is preserved bit for bit.
#[test]
fn integer_widths_and_ratios_preserve_plain_bits() {
    let expected = fef_uniform(-3.0_f64, 4.0).unwrap();
    for actual in [
        fef_uniform_ratio(-3_i32, 4_i32).unwrap(),
        fef_uniform_ratio(-3_i64, 4_i64).unwrap(),
        fef_uniform_ratio((-9_i64, 3_i64), (8_i32, 2_i32)).unwrap(),
    ] {
        assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
    }
}

// Given invalid exact inputs, when converted, then the call rejects them before calculation.
#[test]
fn invalid_ratios_and_unrepresentable_integers_are_rejected() {
    assert!(matches!(
        fef_uniform_ratio((1_i64, 0_i64), 4_i32),
        Err(Error::InvalidInput { name: "w", .. })
    ));
    assert!(matches!(
        fef_uniform_ratio(9_007_199_254_740_993_i64, 4_i32),
        Err(Error::InvalidInput { name: "w", .. })
    ));
    assert!(fef_uniform_ratio(1_i32, 0_i32).is_err());
}

// Given rational amplification inputs, when evaluated, then the result is an exact Fraction.
#[test]
fn amplification_has_exact_fraction_output() {
    let result =
        ricemath_frame::frame3d::amplify_p_delta_af_ratio((1_i32, 3_i32), 1_i64, 3_i64).unwrap();
    let expected = ricemath_frame::Fraction::new(1, 2).unwrap();
    assert_eq!(result, expected);
    assert!(ricemath_frame::frame3d::amplify_p_delta_af_ratio(1_i32, 3_i32, 3_i32).is_err());
}
