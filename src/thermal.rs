//! Fixed-end forces of a temperature change: a uniform change and a gradient over the depth.
//!
//! The specification is in `spec/thermal.yaml` and `spec/projection.yaml`, and the tests are in `tests/thermal.rs`. Nothing else is in this file yet.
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
use crate::uncertain::Limit;

/// Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when
/// a beam is warmer than the air, or when its top is warmer than its bottom.
///
/// The local fixed-end forces `[nn, 0, -mm, -nn, 0, mm]` of a thermal load.
///
/// # Usage
///
/// Use for restrained uniform temperature change or a temperature difference over depth;
/// use [`crate::fef_axial_uniform`] for a distributed axial force load instead.
/// `e` (force/length²), `a` (length²), `i` (length⁴), and `depth` (length) are finite
/// and positive. `alpha` (inverse temperature), `dt`, and `dt_grad` (temperature changes)
/// are finite; use consistent force, length, and temperature units.
/// `dt_grad` is top minus bottom temperature, not temperature change per length;
/// top is the local positive `y` side. Do not supply absolute temperatures.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `e`, `a`, or `i`, then
/// nonfinite `alpha`, `dt`, or `dt_grad`, then nonfinite or nonpositive `depth`.
/// [`Error::NoValue`] for a nonfinite force or moment.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_thermal;
/// let f = fef_thermal(8.0_f64, 2.0, 4.0, 0.125, 2.0, 4.0, 2.0).unwrap();
/// assert_eq!(f[0].to_bits(), 4.0_f64.to_bits());
/// assert_eq!(f[2].to_bits(), (-8.0_f64).to_bits());
/// ```
///
/// # How it fits
///
/// Use the result as a member load of [`frame_solve`](crate::frame_solve). For a mechanical
/// axial load use [`fef_axial_uniform`](crate::fef_axial_uniform) instead. Use
/// [`released_fixed_end`](crate::released_fixed_end) for a member with a hinge. The method is
/// the [thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion).
///
/// # See also
///
/// [`crate::fef_axial_uniform`] represents mechanical axial loading;
/// [`crate::released_fixed_end`] applies hinges; [`crate::frame_solve`] uses these member loads.
///
/// # References
/// - Method: `docs/methods/thermal.md`, section `fef_thermal`.
/// - Kind: derived.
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

crate::shape::uncertain_fn! {
    module = "ricemath_frame::thermal", plain = fef_thermal, u = fef_thermal_u, propagate = fef_thermal_propagate,
    inputs = [e, a, i, alpha, dt, dt_grad, depth], n = 7, m = 6,
    limits = |_: &[f64; 7]| [Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::POSITIVE], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(0.00001_f64, 0.01).unwrap(), Measured::new(20.0_f64, 0.01).unwrap(), Measured::new(10.0_f64, 0.01).unwrap(), Measured::new(0.3_f64, 0.01).unwrap()", args = "200.0_f64, 0.01_f64, 0.0002_f64, 0.00001_f64, 20.0_f64, 10.0_f64, 0.3_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

#[rustfmt::skip]
#[path = "generated/thermal.rs"]
mod forms;
pub use forms::*;
