//! Fixed-end forces of a linearly varying transverse load and of axial member loads.
//!
//! The specification is in `spec/varying.yaml` and the tests are in `tests/varying.rs`.
//!
//! The result `[N1, V1, M1, N2, V2, M2]` is in local axes, as in the module `fixed_end`: the
//! forces and moments that the two fixed ends apply to the member. A transverse load is
//! positive along the local axis `y`, an axial load along the local axis `x`; `a` and `b` are
//! distances from the start node.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fef_linear<T: Float>(w1: T, w2: T, a: T, b: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_axial_uniform<T: Float>(n: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_axial_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/varying.yaml` | the three functions | `values.tsv fef_linear`, `fef_axial_uniform`, `fef_axial_point` |
//!
//! Input rules (checked first, in this order; `crate::error`): `fef_linear`: `w1`, `w2`
//! finite (`w1`, `w2`); `l` finite and greater than 0 (`l`); `a` finite and at least 0 (`a`);
//! `b` finite and `a < b <= l` (`b`). `fef_axial_uniform`: `n` finite (`n`); `l` (`l`).
//! `fef_axial_point`: `p` finite (`p`); `l` (`l`); `a` finite and `0 <= a <= l` (`a`). A
//! result that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `fef_linear`, `fef_axial_uniform`,
//! `fef_axial_point`):
//!
//! ```text
//! fef_linear: the load is w1 at x = a and w2 at x = b (linear between). Three-point
//!   Gauss-Legendre on [a, b] (exact for this quartic):
//!   half = (b - a) / 2; mid = a + half; r0 = T::from_f64(0.6).sqrt(); r = r0 * half
//!   points (x, weight, t) in this order: (mid - r, 5/9, -r0), (mid, 8/9, 0), (mid + r, 5/9, r0)
//!   load = (w1 + w2) / 2 + (w2 - w1) / 2 * t
//!   shape with xi = x / l, eta = (l - x) / l:
//!     N1 = eta * eta * (1 + 2 * xi);  N2 = l * (xi * (eta * eta))
//!     N3 = xi * xi * (3 - 2 * xi);    N4 = -(l * (xi * xi * eta))
//!   acc[k] = acc[k] + weight * (load * N_k); then acc[k] = half * acc[k]
//!   result [0, -acc[0], -acc[1], 0, -acc[2], -acc[3]]
//! fef_axial_uniform: v = -(n * l) / 2; [v, 0, 0, v, 0, 0]
//! fef_axial_point: [-(p * ((l - a) / l)), 0, 0, -(p * (a / l)), 0, 0]
//! ```

use crate::error::{Error, check_finite, check_positive, invalid, values};
use crate::float::Float;
use crate::uncertain::Limit;

/// `v` is finite.
fn finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, &[v])
}

/// `v` is finite and at least 0.
fn non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// `b` is finite and `a < b <= l`.
fn span_end<T: Float>(a: T, b: T, l: T) -> Result<(), Error> {
    if b.is_finite() && a < b && b <= l {
        Ok(())
    } else {
        Err(invalid("b", "must be finite, with a < b <= l"))
    }
}

/// `a` is finite and `0 <= a <= l`.
fn on_member<T: Float>(a: T, l: T) -> Result<(), Error> {
    if a.is_finite() && a >= T::ZERO && a <= l {
        Ok(())
    } else {
        Err(invalid("a", "must be finite, with 0 <= a <= l"))
    }
}

/// Factored Hermite shape functions at `xi`, with `eta = (l - x) / l`.
///
/// `N1 = eta * eta * (1 + 2 xi)`, `N2 = l * (xi * (eta * eta))`,
/// `N3 = xi * xi * (3 - 2 xi)`, `N4 = -(l * (xi * xi * eta))`.
fn shapes<T: Float>(xi: T, eta: T, l: T) -> [T; 4] {
    let two = T::TWO;
    let three = T::from_f64(3.0);
    [
        (eta * eta) * (T::ONE + two * xi),
        l * (xi * (eta * eta)),
        (xi * xi) * (three - two * xi),
        -(l * ((xi * xi) * eta)),
    ]
}

/// One Gauss sample added into the four shape integrals: `acc + weight * (load * N)`.
fn add_sample<T: Float>(acc: [T; 4], weight: T, load: T, shape: [T; 4]) -> [T; 4] {
    let [a, b, c, d] = acc;
    let [p, q, r, s] = shape;
    [
        a + weight * (load * p),
        b + weight * (load * q),
        c + weight * (load * r),
        d + weight * (load * s),
    ]
}

/// Three-point Gauss-Legendre on `[a, b]` of the linear load times the shape functions.
fn gauss_load<T: Float>(w1: T, w2: T, a: T, b: T, l: T) -> [T; 4] {
    let half = (b - a) / T::TWO;
    let mid = a + half;
    let r0 = T::from_f64(0.6).sqrt();
    let radius = r0 * half;
    let end_weight = T::from_f64(5.0) / T::from_f64(9.0);
    let mid_weight = T::from_f64(8.0) / T::from_f64(9.0);
    let samples = [
        (mid - radius, end_weight, -r0),
        (mid, mid_weight, T::ZERO),
        (mid + radius, end_weight, r0),
    ];
    let mut acc = [T::ZERO; 4];
    for (x, weight, t) in samples {
        let load = (w1 + w2) / T::TWO + (w2 - w1) / T::TWO * t;
        let shape = shapes(x / l, (l - x) / l, l);
        acc = add_sample(acc, weight, load, shape);
    }
    let [c0, c1, c2, c3] = acc;
    [half * c0, half * c1, half * c2, half * c3]
}

/// Tells you the end forces of a beam that carries a load that grows or falls in a straight
/// line. Use it for the push of soil or water on a wall.
///
/// The fixed-end forces of a transverse load that varies linearly from `w1` at `a` to `w2` at `b`.
///
/// # Usage
///
/// Use for a triangular or trapezoidal transverse load over `[a, b]`; use
/// [`crate::fef_partial_uniform`] for constant intensity over that interval.
/// `w1` and `w2` are finite force/length intensities along local positive `y` at `a`
/// and `b`. Distances `a`, `b`, and `l` use one length unit: finite `l > 0` and
/// `0 <= a < b <= l`. Results use local force and force×length units.
/// Distances are measured from the start, not fractions of the span; a zero-width
/// loaded interval is invalid, even for zero intensity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `w1` or `w2`, nonfinite or nonpositive `l`,
/// nonfinite or negative `a`, or nonfinite `b` or failure of `a < b <= l`, in that order.
/// [`Error::NoValue`] for a nonfinite result entry.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_linear;
/// let f = fef_linear(12.0_f64, 12.0, 0.0, 6.0, 6.0).unwrap();
/// // Uniform-load shear -w*l/2, within the spec's minimum bound multiplier.
/// assert!((f[1] + 36.0).abs() <= 16.0 * f64::EPSILON * 36.0);
/// ```
///
/// # How it fits
///
/// For a constant load on the same length use
/// [`fef_partial_uniform`](crate::fef_partial_uniform). Pass the result as a member load to
/// [`frame_solve`](crate::frame_solve). The method is the [Hermite
/// interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation).
///
/// # See also
///
/// [`crate::fef_partial_uniform`] uses constant intensity over a partial span;
/// [`crate::fef_uniform`] loads the full span uniformly; [`fef_axial_uniform`] loads axially.
///
/// # References
/// - Method: `docs/methods/varying.md`, section `fef_linear`.
/// - Kind: derived.
pub fn fef_linear<T: Float>(w1: T, w2: T, a: T, b: T, l: T) -> Result<[T; 6], Error> {
    finite("w1", w1)?;
    finite("w2", w2)?;
    check_positive("l", l)?;
    non_negative("a", a)?;
    span_end(a, b, l)?;
    let [c0, c1, c2, c3] = gauss_load(w1, w2, a, b, l);
    let z = T::ZERO;
    values([z, -c0, -c1, z, -c2, -c3])
}

/// Tells you the end forces of a beam that carries an even load along its own axis. Use it
/// for friction along a pipe.
///
/// The fixed-end forces of a uniform axial load `n` per unit length.
///
/// # Usage
///
/// Use for a constant axial load over the full member; use [`fef_axial_point`]
/// for a concentrated axial force, or [`crate::fef_uniform`] for a transverse load.
/// `n` is finite force/length along local positive `x`; `l` is finite, positive length.
/// Results use local force and force×length units in one consistent unit system.
/// Do not pass a total force as `n`; a zero load is valid but a zero length is not.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `n`, then nonfinite or nonpositive `l`.
/// [`Error::NoValue`] for a nonfinite result entry.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_axial_uniform;
/// let f = fef_axial_uniform(4.0_f64, 5.0).unwrap();
/// assert_eq!(f[0].to_bits(), (-10.0_f64).to_bits());
/// assert_eq!(f[3].to_bits(), (-10.0_f64).to_bits());
/// assert_eq!(f[1].to_bits(), 0);
/// ```
///
/// # How it fits
///
/// For one axial force at one place use [`fef_axial_point`]. For a load
/// across the beam use [`fef_uniform`](crate::fef_uniform). A heat load along the beam is
/// [`fef_thermal`](crate::fef_thermal).
///
/// # See also
///
/// [`fef_axial_point`] uses a concentrated force; [`crate::fef_uniform`] loads
/// transversely; [`crate::local_load`] resolves global distributed loads into local components.
///
/// # References
/// - Method: `docs/methods/varying.md`, section `fef_axial_uniform`.
/// - Kind: derived.
pub fn fef_axial_uniform<T: Float>(n: T, l: T) -> Result<[T; 6], Error> {
    finite("n", n)?;
    check_positive("l", l)?;
    let v = -(n * l) / T::TWO;
    let z = T::ZERO;
    values([v, z, z, v, z, z])
}

/// Tells you the end forces of a beam that carries one push or pull along its axis at one place.
///
/// The fixed-end forces of an axial point load `p` at distance `a` from the start.
///
/// # Usage
///
/// Use for a concentrated axial force; use [`fef_axial_uniform`] for a distributed
/// axial load, or [`crate::fef_point`] for a transverse point force.
/// `p` is a finite force along local positive `x`; finite `l > 0` and `0 <= a <= l`
/// are lengths in one unit, measured from the member start. Results use local force
/// and force×length units. `a` is not a span fraction; loads at either end are valid.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `p`, then nonfinite or nonpositive `l`,
/// then nonfinite `a` or `a` outside `[0, l]`. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// // Load 8 at midspan of a member of length 4: each end applies -4.
/// use ricemath_frame::fef_axial_point;
/// let f = fef_axial_point(8.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(f[0].to_bits(), (-4.0_f64).to_bits());
/// assert_eq!(f[3].to_bits(), (-4.0_f64).to_bits());
/// ```
///
/// # How it fits
///
/// For a spread axial load use [`fef_axial_uniform`]. For a force
/// across the beam use [`fef_point`](crate::fef_point).
///
/// # See also
///
/// [`fef_axial_uniform`] uses force per length; [`crate::fef_point`] loads transversely;
/// [`crate::released_fixed_end`] condenses the resulting vector for hinges.
///
/// # References
/// - Method: `docs/methods/varying.md`, section `fef_axial_point`.
/// - Kind: derived.
pub fn fef_axial_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error> {
    finite("p", p)?;
    check_positive("l", l)?;
    on_member(a, l)?;
    let z = T::ZERO;
    values([-(p * ((l - a) / l)), z, z, -(p * (a / l)), z, z])
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::varying", plain = fef_linear, u = fef_linear_u, propagate = fef_linear_propagate,
    inputs = [w1, w2, a, b, l], n = 5, m = 6,
    limits = |&[_w1, _w2, a, b, l]: &[f64; 5]| [Limit::NONE, Limit::NONE, Limit::between(0.0, false, b, true), Limit::between(a, true, l, false), Limit { lo: Some((b, false)), hi: None }], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(6.0_f64, 0.01).unwrap(), Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap()", args = "2.0_f64, 6.0_f64, 1.0_f64, 3.0_f64, 5.0_f64", eargs = "",
    peek = "u[1].unwrap().value.to_bits() == plain[1].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::varying", plain = fef_axial_uniform, u = fef_axial_uniform_u, propagate = fef_axial_uniform_propagate,
    inputs = [n, l], n = 2, m = 6,
    limits = |_: &[f64; 2]| [Limit::NONE, Limit::POSITIVE], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(-4.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap()", args = "-4.0_f64, 5.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::varying", plain = fef_axial_point, u = fef_axial_point_u, propagate = fef_axial_point_propagate,
    inputs = [p, a, l], n = 3, m = 6,
    limits = |&[_x, a, l]: &[f64; 3]| [Limit::NONE, Limit::between(0.0, false, l, false), Limit { lo: Some((a, a <= 0.0)), hi: None }], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(10.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap()", args = "10.0_f64, 1.5_f64, 5.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

#[rustfmt::skip]
#[path = "generated/varying.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::shapes;
    use crate::float::Float;

    fn same<T: Float>(left: T, right: T) -> bool {
        left.to_f64().to_bits() == right.to_f64().to_bits()
    }

    #[test]
    fn shapes_at_midspan_and_the_ends() {
        let l = 4.0_f64;
        let [n1, n2, n3, n4] = shapes(0.5, 0.5, l);
        assert!(same(n1, 0.5));
        assert!(same(n2, 0.5));
        assert!(same(n3, 0.5));
        assert!(same(n4, -0.5));
        let [s1, s2, s3, s4] = shapes(0.0, 1.0, l);
        assert!(same(s1, 1.0));
        assert!(same(s2, 0.0));
        assert!(same(s3, 0.0));
        assert!(same(s4.abs(), 0.0));
        let [e1, e2, e3, e4] = shapes(1.0, 0.0, l);
        assert!(same(e1, 0.0));
        assert!(same(e2, 0.0));
        assert!(same(e3, 1.0));
        assert!(same(e4.abs(), 0.0));
    }
}
