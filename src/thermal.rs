//! Fixed-end forces of a temperature change: a uniform change and a gradient over the depth.
//!
//! Status: implemented. Row `THERMAL-AND-LOAD-DIRECTION` writes this module, the module
//! `projection` and their test file `tests/thermal.rs`, and sets `status: implemented` in
//! `spec/thermal.yaml` and `spec/projection.yaml`. Nothing else is in this file yet.
//!
//! The result `[N1, V1, M1, N2, V2, M2]` is in local axes: the forces and moments that the
//! two fixed ends apply to a member with a uniform temperature change `dt` (warmer is
//! positive) and a difference `dt_grad = T(top) - T(bottom)` over the depth `depth` (top is
//! the side of the local axis `y`). `alpha` is the coefficient of thermal expansion. A
//! warmer member pushes on its fixed ends; a warmer top side bends it, and the fixed ends
//! hold it straight.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn fef_thermal<T: Float>(e: T, a: T, i: T, alpha: T, dt: T, dt_grad: T, depth: T)
//!     -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/thermal.yaml` | `fef_thermal` | `values.tsv fef_thermal` |
//!
//! Input rules (checked first, in this order; `crate::error`): `e`, `a`, `i` finite and
//! greater than 0 (`e`, `a`, `i`); `alpha`, `dt`, `dt_grad` finite (`alpha`, `dt`,
//! `dt_grad`); `depth` finite and greater than 0 (`depth`). A result that is not finite:
//! `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `fef_thermal`):
//!
//! ```text
//! nn = e * a * (alpha * dt)
//! mm = e * i * (alpha * dt_grad / depth)
//! result [nn, 0, -mm, -nn, 0, mm]
//! ```

use crate::error::{Error, check_finite, check_positive, values};
use crate::float::Float;

/// The local fixed-end forces `[nn, 0, -mm, -nn, 0, mm]` of a thermal load.
///
/// `nn = e * a * (alpha * dt)` and `mm = e * i * (alpha * dt_grad / depth)`.
/// The temperature difference is `dt_grad = T(top) - T(bottom)`.
/// Inputs are checked in signature order: `e`, `a`, `i` finite and positive;
/// `alpha`, `dt`, `dt_grad` finite; `depth` finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// means a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::thermal::fef_thermal;
/// let f = fef_thermal(8.0_f64, 2.0, 4.0, 0.125, 2.0, 4.0, 2.0).unwrap();
/// assert_eq!(f[0].to_bits(), 4.0_f64.to_bits());
/// assert_eq!(f[2].to_bits(), (-8.0_f64).to_bits());
/// ```
pub fn fef_thermal<T: Float>(
    e: T,
    a: T,
    i: T,
    alpha: T,
    dt: T,
    dt_grad: T,
    depth: T,
) -> Result<[T; 6], Error> {
    check_positive("e", e)?;
    check_positive("a", a)?;
    check_positive("i", i)?;
    check_finite("alpha", &[alpha])?;
    check_finite("dt", &[dt])?;
    check_finite("dt_grad", &[dt_grad])?;
    check_positive("depth", depth)?;
    let nn = e * a * (alpha * dt);
    let mm = e * i * (alpha * dt_grad / depth);
    values([nn, T::ZERO, -mm, -nn, T::ZERO, mm])
}
