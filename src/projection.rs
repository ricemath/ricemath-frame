//! The local components of a distributed load that the caller gives in global axes.
//!
//! The specification is in `spec/projection.yaml` and `spec/thermal.yaml`, and the tests are in `tests/thermal.rs`. Nothing else is in this file yet.
//!
//! The result `[wx, wy]` is a load per length of the member along the local axes `x` and `y`
//! (the input of `fixed_end::fef_uniform` and `varying::fef_axial_uniform`). `local_load`
//! takes a load per member length in global axes; `projected_load` takes a vertical load per
//! horizontal projected length (snow or a roof load on a rafter), which is `qy * |c|` per
//! member length.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn local_load<T: Float>(qx: T, qy: T, start: [T; 2], end: [T; 2]) -> Result<[T; 2], Error>
//! pub fn projected_load<T: Float>(qy: T, start: [T; 2], end: [T; 2]) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/projection.yaml` | `local_load`, `projected_load` | `values.tsv local_load`, `projected_load` |
//!
//! Input rules (checked first, in this order; `crate::error`): `qx` and `qy` finite (`qx`,
//! `qy`); `start` and `end` finite and `end` not equal to `start` (`start`, `end`: use
//! `crate::element::direction`, which checks them and gives `(c, s, l)`). A result that is
//! not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `local_load` and `projected_load`):
//!
//! ```text
//! (c, s, _) = crate::element::direction(start, end)
//! local_load: [c * qx + s * qy, c * qy - s * qx]
//! projected_load: w = qy * |c|; [s * w, c * w]
//! ```

use crate::element::direction;
use crate::error::{Error, check_finite, values};
use crate::float::Float;
use crate::uncertain::Limit;

/// Turns a load that you know in global directions into the directions along and across a
/// member. Use it before the `fef_` functions, when a load does not follow the member.
///
/// Rotates a global load per member length into local axes.
///
/// # Usage
///
/// Use for a distributed load given in global axes per member length; use
/// [`projected_load`] when the vertical load is per horizontal projected length.
/// `qx` and `qy` are finite force/length components; `start` and `end` are finite,
/// distinct coordinates in the same length unit. The result is local force/length.
/// Local `x` points from start to end; do not swap global and local components.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `qx`, `qy`, `start`, or `end`, or coincident
/// end points, checked in that order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::local_load;
/// let w = local_load(2.0_f64, -3.0, [0.0, 0.0], [0.0, 4.0]).unwrap();
/// assert_eq!(w[0].to_bits(), (-3.0_f64).to_bits());
/// assert_eq!(w[1].to_bits(), (-2.0_f64).to_bits());
/// ```
///
/// # How it fits
///
/// Call it before the `fef_` functions: give the second number (across) to
/// [`fef_uniform`](crate::fef_uniform) and the first number (along) to
/// [`fef_axial_uniform`](crate::fef_axial_uniform). For a vertical load that is given for each
/// horizontal length use [`projected_load`]. The method is the
/// [direction cosines](https://en.wikipedia.org/wiki/Direction_cosine).
///
/// # See also
///
/// [`projected_load`] accounts for horizontal projection; [`crate::fef_uniform`]
/// and [`crate::fef_axial_uniform`] turn the local components into fixed-end forces.
///
/// # References
/// - Method: `docs/methods/projection.md`, section `local_load`.
/// - Kind: derived.
pub fn local_load<T: Float>(qx: T, qy: T, start: [T; 2], end: [T; 2]) -> Result<[T; 2], Error> {
    check_finite("qx", &[qx])?;
    check_finite("qy", &[qy])?;
    let (c, s, _) = direction(start, end)?;
    values([c * qx + s * qy, c * qy - s * qx])
}

/// Turns a vertical load that is given for each horizontal length into a load for each member
/// length. Use it for snow on a sloping roof rafter.
///
/// Converts a vertical load per horizontal projected length into local components.
///
/// # Usage
///
/// Use for a vertical load per horizontal projected length, such as a rafter load;
/// use [`local_load`] if the load is already per member length.
/// `qy` is finite force/horizontal length, positive upward; `start` and `end` are
/// finite, distinct coordinates in the same length unit. The result is local force/length.
/// Do not apply the projection twice; a vertical member receives zero projected load.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `qy`, `start`, or `end`, or coincident end
/// points, checked in that order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::projected_load;
/// let w = projected_load(-10.0_f64, [0.0, 0.0], [4.0, 0.0]).unwrap();
/// assert_eq!(w[1], -10.0); // Horizontal member: no projection reduction.
/// ```
///
/// # How it fits
///
/// Use it instead of [`local_load`] when the load is for each horizontal
/// length. Give the second number (across) to [`fef_uniform`](crate::fef_uniform) and the first
/// (along) to [`fef_axial_uniform`](crate::fef_axial_uniform). The method is the [direction
/// cosines](https://en.wikipedia.org/wiki/Direction_cosine).
///
/// # See also
///
/// [`local_load`] rotates loads per member length; [`crate::fef_uniform`] and
/// [`crate::fef_axial_uniform`] use the resulting transverse and axial components.
///
/// # References
/// - Method: `docs/methods/projection.md`, section `projected_load`.
/// - Kind: derived.
pub fn projected_load<T: Float>(qy: T, start: [T; 2], end: [T; 2]) -> Result<[T; 2], Error> {
    check_finite("qy", &[qy])?;
    let (c, s, _) = direction(start, end)?;
    let w = qy * c.abs();
    values([s * w, c * w])
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn local_load_flat<D: Float>(v: [D; 6]) -> Result<[D; 2], Error> {
    let [qx, qy, s0, s1, t0, t1] = v;
    local_load(qx, qy, [s0, s1], [t0, t1])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::projection", plain = local_load, call = local_load_flat, u = local_load_u, propagate = local_load_propagate,
    inputs = [qx, qy, s0, s1, t0, t1], n = 6, m = 2,
    limits = |&[_qx, _qy, _s0, _s1, _t0, _t1]: &[f64; 6]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [crate::uncertain::Field<T>; 2], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(-2.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "1.0_f64, -2.0_f64, [0.0_f64, 0.0_f64], [3.0_f64, 4.0_f64]", args = "1.0_f64, -2.0_f64, 0.0_f64, 0.0_f64, 3.0_f64, 4.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn projected_load_flat<D: Float>(v: [D; 5]) -> Result<[D; 2], Error> {
    let [qy, s0, s1, t0, t1] = v;
    projected_load(qy, [s0, s1], [t0, t1])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::projection", plain = projected_load, call = projected_load_flat, u = projected_load_u, propagate = projected_load_propagate,
    inputs = [qy, s0, s1, t0, t1], n = 5, m = 2,
    limits = |&[_qy, _s0, _s1, _t0, _t1]: &[f64; 5]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [crate::uncertain::Field<T>; 2], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(-2.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "-2.0_f64, [0.0_f64, 0.0_f64], [3.0_f64, 4.0_f64]", args = "-2.0_f64, 0.0_f64, 0.0_f64, 3.0_f64, 4.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

#[rustfmt::skip]
#[path = "generated/projection.rs"]
mod forms;
pub use forms::*;
