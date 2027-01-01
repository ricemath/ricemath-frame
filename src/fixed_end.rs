//! Fixed-end forces of transverse member loads: uniform, partial uniform, point load, couple.
//!
//! The tests are in `tests/fixed_end.rs` and the specification is in `spec/fixed_end.yaml`.
//!
//! The result `[N1, V1, M1, N2, V2, M2]` is in local axes: the forces and moments that the
//! two fixed ends apply to the member (the `fef` of `crate::model::MemberLoad`). A load is
//! positive in the direction of the local axis `y`; a couple is counterclockwise positive;
//! `a` and `b` are distances from the start node. With the Hermite shape functions `N1..N4`
//! of the transverse displacement (`v1, theta1, v2, theta2`), the fixed-end forces are minus
//! the work-equivalent end loads: `V1 = -int w N1`, `M1 = -int w N2`, `V2 = -int w N3`,
//! `M2 = -int w N4` (a couple uses the derivatives `N'`).
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fef_uniform<T: Float>(w: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_partial_uniform<T: Float>(w: T, a: T, b: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_couple<T: Float>(m: T, a: T, l: T) -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/fixed_end.yaml` | the four functions | `values.tsv fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple` |
//!
//! Input rules (checked first, in this order; `crate::error`): the load value (`w`, `p` or
//! `m`) finite; `l` finite and greater than 0 (`l`); `a` finite and at least 0 (`a`); for a
//! point load or a couple `a <= l` (`a`); for a partial load `b` finite, `a < b <= l` (`b`).
//! A result that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! shape(xi, eta) with eta = (l - x) / l (not 1 - xi):
//!   N1 = eta * eta * (1 + 2 * xi);  N2 = l * (xi * (eta * eta))
//!   N3 = xi * xi * (3 - 2 * xi);    N4 = -(l * (xi * xi * eta))
//! fef_uniform: wl = w * l; v = -wl / 2; m = wl * l / 12; [0, v, -m, 0, v, m]
//! fef_partial_uniform: three-point Gauss-Legendre on [a, b] (exact for this cubic):
//!   half = (b - a) / 2; mid = a + half; r0 = sqrt(0.6) (T::from_f64(0.6).sqrt()); r = r0 * half
//!   points (x, weight) in this order: (mid - r, 5/9), (mid, 8/9), (mid + r, 5/9)
//!   acc[k] = acc[k] + weight * (w * N_k(x / l, (l - x) / l)); then acc[k] = half * acc[k]
//!   result [0, -acc[0], -acc[1], 0, -acc[2], -acc[3]]
//! fef_point (xi = a / l, eta = (l - a) / l): [0, -(p*N1), -(p*N2), 0, -(p*N3), -(p*N4)]
//! fef_couple: d1 = -(6 * (xi * eta)) / l; d2 = eta * (1 - 3 * xi); d3 = 6 * (xi * eta) / l;
//!   d4 = xi * (3 * xi - 2); result [0, -(m*d1), -(m*d2), 0, -(m*d3), -(m*d4)]
//! ```
//!
//! The factored forms keep their digits when the load is near an end: the expanded form
//! `1 - 3 xi^2 + 2 xi^3` loses them, and fixture rows reject it (`PLAN.md`, hard cases).

use crate::error::{Error, check_finite, check_positive, invalid, values};
use crate::float::Float;
use crate::uncertain::Limit;

/// The four factored Hermite shape functions at `xi = x/l`, `eta = (l-x)/l`.
fn shape<T: Float>(xi: T, eta: T, l: T) -> [T; 4] {
    [
        eta * eta * (T::ONE + T::TWO * xi),
        l * (xi * (eta * eta)),
        xi * xi * (T::from_f64(3.0) - T::TWO * xi),
        -(l * (xi * xi * eta)),
    ]
}

/// Integrates `w N` over `[a, b]`, in the stated three-point Gauss-Legendre order.
fn gauss<T: Float>(w: T, a: T, b: T, l: T) -> [T; 4] {
    let half = (b - a) / T::TWO;
    let mid = a + half;
    let r = T::from_f64(0.6).sqrt() * half;
    let outer = T::from_f64(5.0) / T::from_f64(9.0);
    let inner = T::from_f64(8.0) / T::from_f64(9.0);
    let mut acc = [T::ZERO; 4];
    for (x, weight) in [(mid - r, outer), (mid, inner), (mid + r, outer)] {
        for (sum, n) in acc.iter_mut().zip(shape(x / l, (l - x) / l, l)) {
            *sum = *sum + weight * (w * n);
        }
    }
    acc.map(|sum| half * sum)
}

/// Checks the start distance after the load and length checks.
fn check_position<T: Float>(a: T, l: T) -> Result<(), Error> {
    if a.is_finite() && a >= T::ZERO && a <= l {
        Ok(())
    } else {
        Err(invalid("a", "must be finite and between 0 and l"))
    }
}

/// Tells you the end forces of a beam that carries an even load along its whole length. Use
/// it for the weight of a floor on a beam.
///
/// Fixed-end forces for a uniform transverse load over the whole member.
///
/// Returns `[0, -wl/2, -wl²/12, 0, -wl/2, wl²/12]`.
/// Input rules, in order: `w` finite; `l` finite and greater than zero.
///
/// # Usage
///
/// Use for a load on the whole member; use `fef_partial_uniform` for part of it.
/// `w` is force per length along local `y` (negative is down on a horizontal member);
/// `l > 0`, in one consistent unit set (kN, m). `f32` and `f64` work.
/// Do not give a total load as `w`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `w`, or `l` not finite and positive.
/// [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_uniform;
/// let v = fef_uniform(-10.0_f64, 4.0).unwrap();
/// assert_eq!(v[1], 20.0); // -w l / 2
/// assert!((v[2] - 40.0 / 3.0).abs() < 1e-12); // -w l^2 / 12
/// ```
///
/// # How it fits
///
/// Use [`fef_partial_uniform`] when the load covers only a part,
/// and [`fef_linear`](crate::fef_linear) when it grows or falls along the member. Put the
/// result in a member load of [`frame_solve`](crate::frame_solve), and call
/// [`released_fixed_end`](crate::released_fixed_end) first for a member with a hinge.
/// [`fef_uniform_batch`](crate::fef_uniform_batch) does many members at once. The method is the
/// [fixed end moment](https://en.wikipedia.org/wiki/Fixed_end_moment).
///
/// # See also
///
/// - [`fef_partial_uniform`]: uniform load on `[a, b]`.
/// - [`fef_linear`](crate::fef_linear): linearly varying load.
/// - [`fef_axial_uniform`](crate::fef_axial_uniform): load along the axis.
///
/// # References
/// - Method: `docs/methods/fixed_end.md`, section `fef_uniform`.
/// - Kind: derived.
pub fn fef_uniform<T: Float>(w: T, l: T) -> Result<[T; 6], Error> {
    check_finite("w", &[w])?;
    check_positive("l", l)?;
    let wl = w * l;
    let v = -wl / T::TWO;
    let m = wl * l / T::from_f64(12.0);
    values([T::ZERO, v, -m, T::ZERO, v, m])
}

/// Tells you the end forces of a beam when an even load covers only a part of it. Use it for
/// a stack of goods on a part of a beam.
///
/// Fixed-end forces for a uniform transverse load on `[a, b]`.
///
/// Returns minus the integrals of `w [N1, N2, N3, N4]`, with zero axial entries.
/// Three-point Gauss-Legendre quadrature integrates these cubics exactly in real arithmetic.
/// Input rules, in order: `w` finite; `l` finite and positive; `a` finite in `[0, l]`;
/// `b` finite with `a < b <= l`.
///
/// # Usage
///
/// Use for a uniform load on `[a, b]`; use `fef_uniform` for the whole member.
/// `w` is force per length along local `y`; `l > 0`; `0 <= a < b <= l`,
/// in one consistent unit set (kN, m). `f32` and `f64` work.
/// `b` is a distance from the start node, not the loaded length.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `w`, `l` not finite and positive, `a` outside
/// `[0, l]`, or `b` not in `(a, l]`. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_partial_uniform;
/// // Left half of a 4 m member.
/// let v = fef_partial_uniform(-10.0_f64, 0.0, 2.0, 4.0).unwrap();
/// assert!((v[1] - 16.25).abs() < 1e-12 && (v[4] - 3.75).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// It is the general form of [`fef_uniform`]; for `a = 0` and `b = l` the
/// two agree. For a load that changes along the member use [`fef_linear`](crate::fef_linear).
/// The method is the [Gauss–Legendre
/// quadrature](https://en.wikipedia.org/wiki/Gaussian_quadrature).
///
/// # See also
///
/// - [`fef_uniform`]: uniform load on the whole member.
/// - [`fef_point`]: transverse point load.
/// - [`fef_linear`](crate::fef_linear): linearly varying load.
///
/// # References
/// - Method: `docs/methods/fixed_end.md`, section `fef_partial_uniform`.
/// - Kind: derived.
pub fn fef_partial_uniform<T: Float>(w: T, a: T, b: T, l: T) -> Result<[T; 6], Error> {
    check_finite("w", &[w])?;
    check_positive("l", l)?;
    check_position(a, l)?;
    if !b.is_finite() || b <= a || b > l {
        return Err(invalid("b", "must be finite with a < b <= l"));
    }
    let [v1, m1, v2, m2] = gauss(w, a, b, l);
    values([T::ZERO, -v1, -m1, T::ZERO, -v2, -m2])
}

/// Tells you the end forces of a beam that carries one force at one place. Use it for a
/// machine that stands on a beam.
///
/// Fixed-end forces for a transverse point load `p` at distance `a`.
///
/// Returns `[0, -p N1, -p N2, 0, -p N3, -p N4]` using the factored Hermite functions.
/// Input rules, in order: `p` finite; `l` finite and positive; `a` finite in `[0, l]`.
///
/// # Usage
///
/// Use for a transverse force at one point; use `fef_couple` for a moment there.
/// `p` is a force along local `y` (negative is down on a horizontal member); `l > 0`;
/// `0 <= a <= l` from the start node, in one consistent unit set (kN, m).
/// An axial force needs `fef_axial_point`. `f32` and `f64` work.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `p`, `l` not finite and positive, or `a` outside
/// `[0, l]`. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_point;
/// let v = fef_point(-8.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(v, [0.0, 4.0, 4.0, 0.0, 4.0, -4.0]);
/// ```
///
/// # How it fits
///
/// Use [`fef_couple`] for a moment at a place,
/// [`fef_axial_point`](crate::fef_axial_point) for a force along the beam, and
/// [`fef_uniform`] for a load that spreads. A force on a node is a nodal
/// load of [`frame_solve`](crate::frame_solve), not a member load. The method is the [Hermite
/// interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation).
///
/// # See also
///
/// - [`fef_couple`]: applied couple.
/// - [`fef_uniform`]: uniform load on the whole member.
/// - [`fef_axial_point`](crate::fef_axial_point): force along the axis.
///
/// # References
/// - Method: `docs/methods/fixed_end.md`, section `fef_point`.
/// - Kind: derived.
pub fn fef_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error> {
    check_finite("p", &[p])?;
    check_positive("l", l)?;
    check_position(a, l)?;
    let [n1, n2, n3, n4] = shape(a / l, (l - a) / l, l);
    values([T::ZERO, -(p * n1), -(p * n2), T::ZERO, -(p * n3), -(p * n4)])
}

/// Tells you the end forces of a beam that carries one turning force at one place. Use it for
/// a bracket that pushes a moment into a beam.
///
/// Fixed-end forces for a counterclockwise couple `m` at distance `a`.
///
/// Returns `[0, -m d1, -m d2, 0, -m d3, -m d4]`, where, for `xi = a/l`,
/// `eta = (l-a)/l`, the shape derivatives are `[-6 xi eta/l, eta (1-3 xi),
/// 6 xi eta/l, xi (3 xi-2)]`.
/// Input rules, in order: `m` finite; `l` finite and positive; `a` finite in `[0, l]`.
///
/// # Usage
///
/// Use for a moment applied on the member; use `fef_point` for a force.
/// `m` is counterclockwise positive (force times length); `l > 0`; `0 <= a <= l`
/// from the start node, in one consistent unit set (kN, m). `f32` and `f64` work.
/// A moment at a node is a nodal load, not a member load.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `m`, `l` not finite and positive, or `a` outside
/// `[0, l]`. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::fef_couple;
/// let v = fef_couple(8.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(v, [0.0, 3.0, 2.0, 0.0, -3.0, 2.0]);
/// ```
///
/// # How it fits
///
/// Use [`fef_point`] for a force at a place. A moment that acts on a node,
/// and not on the member, is a nodal load of [`frame_solve`](crate::frame_solve). The method is
/// the [Hermite interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation).
///
/// # See also
///
/// - [`fef_point`]: transverse point load.
/// - [`NodalLoad`](crate::NodalLoad): a moment on a node.
///
/// # References
/// - Method: `docs/methods/fixed_end.md`, section `fef_couple`.
/// - Kind: derived.
pub fn fef_couple<T: Float>(m: T, a: T, l: T) -> Result<[T; 6], Error> {
    check_finite("m", &[m])?;
    check_positive("l", l)?;
    check_position(a, l)?;
    let xi = a / l;
    let eta = (l - a) / l;
    let d1 = -(T::from_f64(6.0) * (xi * eta)) / l;
    // (l - 2a) - a and (2a - l) - (l - a) are exact where 1 - 3 xi or 3 xi - 2 cancel.
    let d2 = eta * (((l - T::TWO * a) - a) / l);
    let d3 = T::from_f64(6.0) * (xi * eta) / l;
    let d4 = xi * (((T::TWO * a - l) + (a - l)) / l);
    values([T::ZERO, -(m * d1), -(m * d2), T::ZERO, -(m * d3), -(m * d4)])
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::fixed_end", plain = fef_uniform, u = fef_uniform_u, propagate = fef_uniform_propagate,
    inputs = [w, l], n = 2, m = 6,
    limits = |_: &[f64; 2]| [Limit::NONE, Limit::POSITIVE], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "-10.0_f64, 4.0_f64", eargs = "",
    peek = "u[1].unwrap().value.to_bits() == plain[1].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::fixed_end", plain = fef_partial_uniform, u = fef_partial_uniform_u, propagate = fef_partial_uniform_propagate,
    inputs = [w, a, b, l], n = 4, m = 6,
    limits = |&[_w, a, b, l]: &[f64; 4]| [Limit::NONE, Limit::between(0.0, false, b, true), Limit::between(a, true, l, false), Limit { lo: Some((b, false)), hi: None }], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "-10.0_f64, 0.0_f64, 2.0_f64, 4.0_f64", eargs = "",
    peek = "u[1].unwrap().value.to_bits() == plain[1].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::fixed_end", plain = fef_point, u = fef_point_u, propagate = fef_point_propagate,
    inputs = [p, a, l], n = 3, m = 6,
    limits = |&[_x, a, l]: &[f64; 3]| [Limit::NONE, Limit::between(0.0, false, l, false), Limit { lo: Some((a, a <= 0.0)), hi: None }], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(10.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap()", args = "10.0_f64, 1.5_f64, 5.0_f64", eargs = "",
    peek = "u[1].unwrap().value.to_bits() == plain[1].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::fixed_end", plain = fef_couple, u = fef_couple_u, propagate = fef_couple_propagate,
    inputs = [m, a, l], n = 3, m = 6,
    limits = |&[_x, a, l]: &[f64; 3]| [Limit::NONE, Limit::between(0.0, false, l, false), Limit { lo: Some((a, a <= 0.0)), hi: None }], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(7.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap()", args = "7.0_f64, 1.5_f64, 5.0_f64", eargs = "",
    peek = "u[1].unwrap().value.to_bits() == plain[1].to_bits()", extra = [], uses = "",
}

#[rustfmt::skip]
#[path = "generated/fixed_end.rs"]
mod forms;
pub use forms::*;
