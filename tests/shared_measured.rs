//! The measured-value types are the shared ones of `ricemath-core`.

use ricemath_frame::inclined::inclined_rotation_u;
use ricemath_frame::uncertain::{Fraction, UncertainError};

#[test]
fn shared_measured_goes_into_u_function() {
    let a = num_core::measured::Measured::new(0.6_f64, 0.0).unwrap();
    let b = num_core::measured::Measured::exact(0.8_f64);
    assert!(inclined_rotation_u(a, b).is_ok());
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let f = Fraction::new(1, 2).unwrap();
    let m = num_core::measured::Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value(), 0.5);
    assert_eq!(m.std_dev(), 0.0);
}

fn convert(sd: f64) -> Result<(), UncertainError> {
    num_core::measured::Measured::new(1.0_f64, sd)?;
    Ok(())
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    let e = convert(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
