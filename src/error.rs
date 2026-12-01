//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature (the elements of a slice in their order,
//! the fields of an element in the order of their declaration), and computes nothing before
//! they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, outside the domain of the function, or a
    /// slice of the wrong length. `name` is the argument (`"l"`, `"a"`) or the slice
    /// (`"members"`, `"supports"`, `"work"`).
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The stiffness matrix of the free degrees of freedom is not positive definite: the
    /// structure is a mechanism, or a support is missing. `dof` is the global degree of
    /// freedom (`dofs_per_node * node + component`) at which the factorisation stopped.
    Unstable {
        /// The global degree of freedom of the failed pivot.
        dof: usize,
    },
    /// The arguments are valid, but a result is not a finite value of the type (an
    /// overflow).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::Unstable { dof } => {
                write!(f, "unstable: the stiffness matrix is singular at dof {dof}")
            }
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that every value of `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Returns `v` when every value is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn values<T: Float, const N: usize>(v: [T; N]) -> Result<[T; N], Error> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "a result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_positive, values};

    #[test]
    fn checks() {
        assert_eq!(check_positive("l", 2.5_f64), Ok(()));
        assert!(matches!(
            check_positive("l", 0.0_f64),
            Err(Error::InvalidInput { name: "l", .. })
        ));
        assert!(check_positive("l", f32::NAN).is_err());
        assert!(check_positive("l", f64::INFINITY).is_err());
        assert!(check_positive("l", -1e-300_f64).is_err());
        assert_eq!(check_finite("q", &[-3.0_f64, 0.0]), Ok(()));
        assert_eq!(check_finite::<f32>("q", &[]), Ok(()));
        assert!(matches!(
            check_finite("q", &[1.0_f64, f64::NEG_INFINITY]),
            Err(Error::InvalidInput { name: "q", .. })
        ));
    }

    #[test]
    fn value_checks() {
        assert_eq!(values([0.5_f64, -2.0]), Ok([0.5, -2.0]));
        assert!(matches!(
            values([1.0_f64, f64::INFINITY]),
            Err(Error::NoValue { .. })
        ));
        assert!(values([f32::NAN]).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "l",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input l: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::Unstable { dof: 4 }.to_string(),
            "unstable: the stiffness matrix is singular at dof 4"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
