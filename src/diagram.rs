//! Results along a member: the section forces and the displacements at a station `x`.
//!
//! The tests are in `tests/diagram.rs` and the specification is in `spec/diagram.yaml`.
//!
//! The station `x` is the distance from the start node along the local axis `x`. The member
//! carries a uniform transverse load `w` (along local `y`) and a uniform axial load `n`
//! (along local `x`) over its whole length; other loads are later work.
//!
//! - `section_forces` gives `[N, V, M]`: `N` the axial force (tension positive), `V` the
//!   shear force and `M` the bending moment in the beam convention (`V = V1 + w x` and
//!   `dM/dx = V`; `M` positive when the side of the local axis `-y` is in tension), from the
//!   start end forces `q[0..3] = [N1, V1, M1]` of `frame::member_end_forces` (the values
//!   `q[3..6]` are not used).
//! - `section_deflection` gives `[u, v]`: the displacements along the local axes `x` and
//!   `y`, from the local end displacements `d = [u1, v1, theta1, u2, v2, theta2]` (Hermite
//!   interpolation) plus the deflection of a fixed-fixed beam under `w`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn section_forces<T: Float>(q: [T; 6], w: T, n: T, l: T, x: T) -> Result<[T; 3], Error>
//! pub fn section_deflection<T: Float>(d: [T; 6], e: T, i: T, w: T, l: T, x: T)
//!     -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/diagram.yaml` | `section_forces`, `section_deflection` | `values.tsv section_forces`, `section_deflection` |
//!
//! Input rules (checked first, in this order; `crate::error`): `section_forces`: every value
//! of `q` finite (`q`); `w`, `n` finite (`w`, `n`); `l` finite and greater than 0 (`l`); `x`
//! finite and `0 <= x <= l` (`x`). `section_deflection`: every value of `d` finite (`d`);
//! `e`, `i` finite and greater than 0 (`e`, `i`); `w` finite (`w`); `l` (`l`); `x` (`x`). A
//! result that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `section_forces` and `section_deflection`):
//!
//! ```text
//! section_forces: [-(N1 + n * x), V1 + w * x, x * (V1 + w * x / 2) - M1]
//! section_deflection (xi = x / l, eta = (l - x) / l):
//!   u = u1 * eta + u2 * xi
//!   N1 = eta * eta * (1 + 2 * xi);  N2 = l * (xi * (eta * eta))
//!   N3 = xi * xi * (3 - 2 * xi);    N4 = -(l * (xi * xi * eta))
//!   t = x * (l - x); part = w / (24 * e) / i * (t * t)
//!   v = N1 * v1 + N2 * theta1 + N3 * v2 + N4 * theta2 + part  (added in this order)
//! ```

use crate::error::{Error, check_finite, check_positive, invalid, values};
use crate::float::Float;
use crate::uncertain::Limit;

/// Tells you the axial force, shear force and moment at one place along a member. Use it to
/// find the place where the moment is largest.
///
/// The section forces `[N, V, M]` at station `x` in local axes.
///
/// From start end forces `[N1, V1, M1]`, the result is
/// `[-(N1 + n*x), V1 + w*x, x*(V1 + w*x/2) - M1]`.
/// The other end forces are unused but must be finite.
/// Input rules, in order: `q`, `w`, `n` finite; `l` finite and positive;
/// `x` finite with `0 <= x <= l`.
///
/// # Usage
///
/// Use for `[N, V, M]` at a station; use `section_deflection` for displacements.
/// `q` is `[N1, V1, M1, ..]` from `member_end_forces`; `w`, `n` are force per length
/// (local `y`, `x`); `0 <= x <= l`, in one consistent unit set (kN, m). `f32` and `f64` work.
/// Give the same `w` as in the member load; other load types are not covered.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `q`, `w` or `n`, for `l` not finite and positive,
/// or for `x` outside `[0, l]`. [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::section_forces;
/// // Simply supported, l = 4 m, w = -10 kN/m: M = 20 kN m at midspan.
/// let q = [0.0_f64, 20.0, 0.0, 0.0, 20.0, 0.0];
/// let [n, v, m] = section_forces(q, -10.0, 0.0, 4.0, 2.0).unwrap();
/// assert_eq!([n, v, m], [0.0, 0.0, 20.0]);
/// ```
///
/// # How it fits
///
/// Take `q` from [`member_end_forces`](crate::member_end_forces). Use
/// [`section_deflection`] for how far the member bends at the same
/// place. The method is the [bending moment](https://en.wikipedia.org/wiki/Bending_moment).
///
/// # See also
///
/// - [`section_deflection`]: displacements at the station.
/// - [`member_end_forces`](crate::member_end_forces): gives `q`.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_forces.
/// - Kind: derived.
pub fn section_forces<T: Float>(q: [T; 6], w: T, n: T, l: T, x: T) -> Result<[T; 3], Error> {
    check_finite("q", &q)?;
    check_finite("w", &[w])?;
    check_finite("n", &[n])?;
    check_positive("l", l)?;
    if !x.is_finite() || x < T::ZERO || x > l {
        return Err(invalid("x", "must be finite and between 0 and l"));
    }
    values([
        -(q[0] + n * x),
        q[1] + w * x,
        x * (q[1] + w * x / T::TWO) - q[2],
    ])
}

/// Tells you how far a member bends at one place along its length. Use it to check the sag of
/// a beam.
///
/// The local displacements `[u, v]` at station `x`.
///
/// With `xi = x/l`, `eta = (l-x)/l`, axial displacement is `u1*eta + u2*xi`.
/// Transverse displacement is the Hermite interpolation of `[v1, theta1, v2, theta2]`
/// with weights `[eta²*(1+2*xi), l*xi*eta², xi²*(3-2*xi), -l*xi²*eta]`,
/// plus the uniform-load term `w*(x*(l-x))²/(24*e*i)`.
/// Input rules, in order: `d` finite; `e`, `i` finite and positive; `w` finite;
/// `l` finite and positive; `x` finite with `0 <= x <= l`.
///
/// # Usage
///
/// Use for `[u, v]` at a station; use `section_forces` for `[N, V, M]`.
/// `d` is in local axes (not the global `disp` of a rotated member); `e > 0`, `i > 0`,
/// `w` force per length, `l > 0`, `0 <= x <= l`, in one consistent unit set (kN, m).
/// Only a uniform `w` adds to the end displacements. `f32` and `f64` work.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `d` or `w`, for `e`, `i` or `l` not finite and
/// positive, or for `x` outside `[0, l]`. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::section_deflection;
/// // Fixed-fixed, l = 4 m, EI = 16000 kN m^2, w = -10 kN/m: v = w l^4 / (384 EI).
/// let [u, v] = section_deflection([0.0_f64; 6], 2.0e8, 8.0e-5, -10.0, 4.0, 2.0).unwrap();
/// assert_eq!(u, 0.0);
/// assert!((v + 2560.0 / 6_144_000.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The six end movements `d` are in the local axes of the member; take them from the `disp` of
/// [`frame_solve`](crate::frame_solve) and turn them to those axes. Use
/// [`section_forces`] for forces at the same place. The method is the
/// [Hermite interpolation](https://en.wikipedia.org/wiki/Hermite_interpolation).
///
/// # See also
///
/// - [`section_forces`]: forces at the station.
/// - [`frame_solve`](crate::frame_solve): global nodal displacements, to rotate into `d`.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_deflection.
/// - Kind: derived.
pub fn section_deflection<T: Float>(
    d: [T; 6],
    e: T,
    i: T,
    w: T,
    l: T,
    x: T,
) -> Result<[T; 2], Error> {
    check_finite("d", &d)?;
    check_positive("e", e)?;
    check_positive("i", i)?;
    check_finite("w", &[w])?;
    check_positive("l", l)?;
    if !x.is_finite() || x < T::ZERO || x > l {
        return Err(invalid("x", "must be finite and between 0 and l"));
    }
    let xi = x / l;
    let eta = (l - x) / l;
    let u = d[0] * eta + d[3] * xi;
    let n1 = eta * eta * (T::ONE + T::TWO * xi);
    let n2 = l * (xi * (eta * eta));
    let n3 = xi * xi * (T::from_f64(3.0) - T::TWO * xi);
    let n4 = -(l * (xi * xi * eta));
    let t = x * (l - x);
    let part = w / (T::from_f64(24.0) * e) / i * (t * t);
    let v = n1 * d[1] + n2 * d[2] + n3 * d[4] + n4 * d[5] + part;
    values([u, v])
}

/// The section forces `[N, V, M]` at station `x` of a member with a point load `p` at `a`.
///
/// From start end forces `[N1, V1, M1]`: `N = -N1`, `V = V1 + R` and `M = x*V1 - M1 + Mw`.
/// The load `p` at `a` gives `R = p` and `Mw = p*(x - a)` when `x > a`, else both are 0
/// (at `x = a` the station is left of the load).
/// Input rules, in order: `q`, `p` finite; `a` finite and not negative; `l` finite, positive
/// and not less than `a`; `x` finite with `0 <= x <= l`.
///
/// # Usage
///
/// Use local member end forces and a transverse point load to evaluate a station.
/// At the load station, the returned shear is the value on the start side.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`q`, `p`, `a`, `l`, `x`).
/// [`Error::NoValue`] means a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::diagram::section_forces_point;
/// let q = [2.0_f64, 4.0, 3.0, 0.0, 0.0, 0.0];
/// let [n, v, m] = section_forces_point(q, 3.0, 1.0, 4.0, 2.0).unwrap();
/// assert_eq!(n.to_bits(), (-2.0_f64).to_bits());
/// assert_eq!(v.to_bits(), 7.0_f64.to_bits());
/// assert_eq!(m.to_bits(), 8.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`section_forces_linear`]: related member calculations.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_forces_point.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn section_forces_point<T: Float>(q: [T; 6], p: T, a: T, l: T, x: T) -> Result<[T; 3], Error> {
    check_finite("q", &q)?;
    check_finite("p", &[p])?;
    if !a.is_finite() || a < T::ZERO {
        return Err(invalid("a", "must be finite and not negative"));
    }
    if !l.is_finite() || l <= T::ZERO || l < a {
        return Err(invalid("l", "must be finite, positive and not less than a"));
    }
    if !x.is_finite() || x < T::ZERO || x > l {
        return Err(invalid("x", "must be finite and between 0 and l"));
    }
    let (r, mw) = if x > a {
        (p, p * (x - a))
    } else {
        (T::ZERO, T::ZERO)
    };
    values([-q[0], q[1] + r, x * q[1] - q[2] + mw])
}

/// The section forces `[N, V, M]` at station `x` of a member with a partial linear load.
///
/// The load goes from `w1` at `a` to `w2` at `b`. From start end forces `[N1, V1, M1]`:
/// `N = -N1`, `V = V1 + R` and `M = x*V1 - M1 + Mw`. With `t = min(x, b) - a` (0 when
/// `x <= a`) and `wx = w1 + (w2 - w1)*t/(b - a)`: `R = t*(w1 + wx)/2` and
/// `Mw = t*t*(2*w1 + wx)/6 + (x - a - t)*R`.
/// Input rules, in order: `q`, `w1`, `w2` finite; `a` finite and not negative; `b` finite and
/// greater than `a`; `l` finite, positive and not less than `b`; `x` finite with `0 <= x <= l`.
///
/// # Usage
///
/// Use local member end forces and a load varying from `w1` at `a` to `w2` at `b`.
/// Evaluate any station from the start to the end of the member.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`q`, `w1`, `w2`, `a`, `b`, `l`,
/// `x`). [`Error::NoValue`] means a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::diagram::section_forces_linear;
/// let q = [2.0_f64, 4.0, 3.0, 0.0, 0.0, 0.0];
/// let [n, v, m] = section_forces_linear(q, 2.0, 2.0, 0.0, 2.0, 4.0, 2.0).unwrap();
/// assert_eq!(n.to_bits(), (-2.0_f64).to_bits());
/// assert_eq!(v.to_bits(), 8.0_f64.to_bits());
/// assert_eq!(m.to_bits(), 9.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`section_forces_point`]: related member calculations.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_forces_linear.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn section_forces_linear<T: Float>(
    q: [T; 6],
    w1: T,
    w2: T,
    a: T,
    b: T,
    l: T,
    x: T,
) -> Result<[T; 3], Error> {
    check_finite("q", &q)?;
    check_finite("w1", &[w1])?;
    check_finite("w2", &[w2])?;
    if !a.is_finite() || a < T::ZERO {
        return Err(invalid("a", "must be finite and not negative"));
    }
    if !b.is_finite() || b <= a {
        return Err(invalid("b", "must be finite and greater than a"));
    }
    if !l.is_finite() || l <= T::ZERO || l < b {
        return Err(invalid("l", "must be finite, positive and not less than b"));
    }
    if !x.is_finite() || x < T::ZERO || x > l {
        return Err(invalid("x", "must be finite and between 0 and l"));
    }
    let t = if x <= a {
        T::ZERO
    } else if x < b {
        x - a
    } else {
        b - a
    };
    let wx = w1 + (w2 - w1) * t / (b - a);
    let r = t * (w1 + wx) / T::TWO;
    let mw = t * t * (T::TWO * w1 + wx) / T::from_f64(6.0) + (x - a - t) * r;
    values([-q[0], q[1] + r, x * q[1] - q[2] + mw])
}

/// Check the displacement and rigidity arguments before the member load.
fn deflection_inputs<T: Float>(d: [T; 6], e: T, i: T) -> Result<(), Error> {
    check_finite("d", &d)?;
    check_positive("e", e)?;
    check_positive("i", i)
}

/// Double integral of the unloaded start-end moment, with zero start displacement and slope.
fn moment_integral<T: Float>(q: [T; 6], x: T) -> T {
    x * x * (-q[2] / T::TWO + q[1] * x / T::from_f64(6.0))
}

/// Positive part of a distance past a load boundary.
fn past<T: Float>(x: T, a: T) -> T {
    if x > a { x - a } else { T::ZERO }
}

/// The local section forces `[N, V, M]` under a counterclockwise couple `m` at `a`.
///
/// # Usage
///
/// Use local end forces `q`, finite `m`, positive length `l`, and stations `a`, `x` in `[0,l]`.
/// The result is `[-q[0], q[1], x*q[1]-q[2]-m*(x>a)]`; at `a` the left value applies.
/// Both `f32` and `f64` work; forces, lengths and rigidity use one consistent unit system.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order `q, m, l, a, x`.
/// [`Error::NoValue`] for a nonfinite calculation result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::diagram::section_forces_couple;
/// let v = section_forces_couple([0.0_f64; 6], 3.0, 1.0, 4.0, 2.0).unwrap();
/// assert_eq!(v, [0.0, 0.0, -3.0]);
/// ```
///
/// # See also
///
/// [`section_deflection`] and [`section_forces`] give the full-span uniform-load results.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_forces_couple.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn section_forces_couple<T: Float>(q: [T; 6], m: T, a: T, l: T, x: T) -> Result<[T; 3], Error> {
    check_finite("q", &q)?;
    check_finite("m", &[m])?;
    check_positive("l", l)?;
    if !a.is_finite() || a < T::ZERO || a > l {
        return Err(invalid("a", "must be finite and between 0 and l"));
    }
    let mut v = section_forces(q, T::ZERO, T::ZERO, l, x)?;
    if x > a {
        v[2] = v[2] - m;
    }
    values(v)
}

/// The local displacements `[u, v]` under a transverse point load `p` at `a`.
///
/// # Usage
///
/// Use local end displacements `d`, positive `e`, `i`, `l`, finite `p`, and `a`, `x` in `[0,l]`.
/// Adds the double integral of the fixed-end moment divided by `e*i` to Hermite interpolation.
/// Both `f32` and `f64` work; forces, lengths and rigidity use one consistent unit system.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order `d, e, i, p, l, a, x`.
/// [`Error::NoValue`] for a nonfinite calculation result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::diagram::section_deflection_point;
/// let v = section_deflection_point([0.0_f64; 6], 1.0, 1.0, 3.0, 2.0, 4.0, 2.0).unwrap();
/// assert!((v[1] - 1.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`section_deflection`] and [`section_forces`] give the full-span uniform-load results.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_deflection_point.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn section_deflection_point<T: Float>(
    d: [T; 6],
    e: T,
    i: T,
    p: T,
    a: T,
    l: T,
    x: T,
) -> Result<[T; 2], Error> {
    deflection_inputs(d, e, i)?;
    let q = crate::fixed_end::fef_point(p, a, l)?;
    let mut v = section_deflection(d, e, i, T::ZERO, l, x)?;
    if x > T::ZERO && x < l {
        let z = past(x, a);
        v[1] = v[1] + (moment_integral(q, x) + p * z * z * z / T::from_f64(6.0)) / e / i;
    }
    values(v)
}

/// The local displacements `[u, v]` under a counterclockwise couple `m` at `a`.
///
/// # Usage
///
/// Use local end displacements `d`, positive `e`, `i`, `l`, finite `m`, and `a`, `x` in `[0,l]`.
/// Integrates the fixed-end moment with its jump `-m` strictly after `a`, then adds Hermite interpolation.
/// Both `f32` and `f64` work; forces, lengths and rigidity use one consistent unit system.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order `d, e, i, m, l, a, x`.
/// [`Error::NoValue`] for a nonfinite calculation result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::diagram::section_deflection_couple;
/// let v = section_deflection_couple([0.0_f64; 6], 1.0, 1.0, 3.0, 2.0, 4.0, 0.0).unwrap();
/// assert_eq!(v, [0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`section_deflection`] and [`section_forces`] give the full-span uniform-load results.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_deflection_couple.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn section_deflection_couple<T: Float>(
    d: [T; 6],
    e: T,
    i: T,
    m: T,
    a: T,
    l: T,
    x: T,
) -> Result<[T; 2], Error> {
    deflection_inputs(d, e, i)?;
    let q = crate::fixed_end::fef_couple(m, a, l)?;
    let mut v = section_deflection(d, e, i, T::ZERO, l, x)?;
    if x > T::ZERO && x < l {
        let z = past(x, a);
        v[1] = v[1] + (moment_integral(q, x) - m * z * z / T::TWO) / e / i;
    }
    values(v)
}

/// A transverse load varying linearly between two stations in local member axes.
///
/// [`section_deflection_linear`] checks these fields before evaluating the displacement.
#[derive(Clone, Copy, Debug)]
pub struct LinearLoad<T> {
    /// Load intensity along local `y` at the start station `a` (finite).
    pub w1: T,
    /// Load intensity along local `y` at the end station `b` (finite).
    pub w2: T,
    /// Start station measured from the member start, with `0 <= a < b`.
    pub a: T,
    /// End station measured from the member start, with `b <= l`.
    pub b: T,
}

/// The local displacements `[u, v]` under a load varying from `w1` at `a` to `w2` at `b`.
///
/// # Usage
///
/// Use local end displacements `d`, positive `e`, `i`, `l`, finite intensities `w1`, `w2`,
/// supplied in `load`, with `0 <= a < b <= l`, and `x` in `[0,l]`, in consistent units.
/// Adds the double integral of the fixed-end moment divided by `e*i` to Hermite interpolation.
/// Both `f32` and `f64` work; forces, lengths and rigidity use one consistent unit system.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid arguments, checked in order `d, e, i, w1, w2, l, a, b, x`.
/// [`Error::NoValue`] for a nonfinite calculation result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::diagram::{LinearLoad, section_deflection_linear};
/// let load = LinearLoad { w1: 3.0, w2: 4.0, a: 1.0, b: 3.0 };
/// let v = section_deflection_linear([0.0_f64; 6], 1.0, 1.0, load, 4.0, 4.0).unwrap();
/// assert_eq!(v, [0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`section_deflection`] and [`section_forces`] give the full-span uniform-load results.
///
/// # References
/// - Method: docs/methods/diagram.md, section section_deflection_linear.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn section_deflection_linear<T: Float>(
    d: [T; 6],
    e: T,
    i: T,
    load: LinearLoad<T>,
    l: T,
    x: T,
) -> Result<[T; 2], Error> {
    let LinearLoad { w1, w2, a, b } = load;
    deflection_inputs(d, e, i)?;
    let q = crate::varying::fef_linear(w1, w2, a, b, l)?;
    let mut v = section_deflection(d, e, i, T::ZERO, l, x)?;
    if x > T::ZERO && x < l {
        let za = past(x, a);
        let zb = past(x, b);
        let slope = (w2 - w1) / (b - a);
        let load = za * za * za * za * (w1 / T::from_f64(24.0) + slope * za / T::from_f64(120.0))
            - zb * zb * zb * zb * (w2 / T::from_f64(24.0) + slope * zb / T::from_f64(120.0));
        v[1] = v[1] + (moment_integral(q, x) + load) / e / i;
    }
    values(v)
}

#[cfg(test)]
mod mutants_2_tests {
    #[test]
    fn past_at_signed_zero_returns_positive_zero() {
        // Given equal zero stations, the positive part has a canonical positive zero.
        assert_eq!(super::past(-0.0_f64, 0.0).to_bits(), 0.0_f64.to_bits());
    }
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_forces_flat<D: Float>(v: [D; 10]) -> Result<[D; 3], Error> {
    let [q0, q1, q2, q3, q4, q5, w, n, l, x] = v;
    section_forces([q0, q1, q2, q3, q4, q5], w, n, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_forces, call = section_forces_flat, u = section_forces_u, propagate = section_forces_propagate,
    inputs = [q0, q1, q2, q3, q4, q5, w, n, l, x], n = 10, m = 3,
    limits = |&[_q0, _q1, _q2, _q3, _q4, _q5, _w, _n, l, _x]: &[f64; 10]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 3], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(-3.0_f64, 0.01).unwrap(), Measured::new(-1.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap()", pargs = "[1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64], 2.0_f64, 1.0_f64, 5.0_f64, 1.5_f64", args = "1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64, 2.0_f64, 1.0_f64, 5.0_f64, 1.5_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_deflection_flat<D: Float>(v: [D; 11]) -> Result<[D; 2], Error> {
    let [d0, d1, d2, d3, d4, d5, e, i, w, l, x] = v;
    section_deflection([d0, d1, d2, d3, d4, d5], e, i, w, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_deflection, call = section_deflection_flat, u = section_deflection_u, propagate = section_deflection_propagate,
    inputs = [d0, d1, d2, d3, d4, d5, e, i, w, l, x], n = 11, m = 2,
    limits = |&[_d0, _d1, _d2, _d3, _d4, _d5, _e, _i, _w, l, _x]: &[f64; 11]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 2], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.001_f64, 0.01).unwrap(), Measured::new(0.002_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.003_f64, 0.01).unwrap(), Measured::new(-0.002_f64, 0.01).unwrap(), Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap()", pargs = "[0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64], 200.0_f64, 0.0002_f64, 2.0_f64, 5.0_f64, 1.5_f64", args = "0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64, 200.0_f64, 0.0002_f64, 2.0_f64, 5.0_f64, 1.5_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

/// Seam rule of [`section_forces_point`]: the `V` output jumps by `p` at `x = a`.
fn section_forces_point_seam<T: Float>(
    values: &[T; 10],
    std_dev: &[T; 10],
    correlation: Option<&[[T; 10]; 10]>,
    p: crate::uncertain::PropagatedMany<T, 3, 10>,
) -> crate::uncertain::PropagatedMany<T, 3, 10> {
    let step = values.get(6).copied().unwrap_or(T::ZERO);
    crate::shape::jump_at((7, 9), step, 1, values, std_dev, correlation, p)
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_forces_point_flat<D: Float>(v: [D; 10]) -> Result<[D; 3], Error> {
    let [q0, q1, q2, q3, q4, q5, p, a, l, x] = v;
    section_forces_point([q0, q1, q2, q3, q4, q5], p, a, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_forces_point, call = section_forces_point_flat, u = section_forces_point_u, propagate = section_forces_point_propagate,
    inputs = [q0, q1, q2, q3, q4, q5, p, a, l, x], n = 10, m = 3,
    limits = |&[_q0, _q1, _q2, _q3, _q4, _q5, _p, _a, l, _x]: &[f64; 10]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::between(0.0, false, l, false), Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 3], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(-3.0_f64, 0.01).unwrap(), Measured::new(-1.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(10.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()", pargs = "[1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64], 10.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", args = "1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64, 10.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
    seam = section_forces_point_seam,
}

/// Seam rule of [`section_forces_couple`]: the `M` output jumps by `m` at `x = a`.
fn section_forces_couple_seam<T: Float>(
    values: &[T; 10],
    std_dev: &[T; 10],
    correlation: Option<&[[T; 10]; 10]>,
    p: crate::uncertain::PropagatedMany<T, 3, 10>,
) -> crate::uncertain::PropagatedMany<T, 3, 10> {
    let step = values.get(6).copied().unwrap_or(T::ZERO);
    crate::shape::jump_at((7, 9), step, 2, values, std_dev, correlation, p)
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_forces_couple_flat<D: Float>(v: [D; 10]) -> Result<[D; 3], Error> {
    let [q0, q1, q2, q3, q4, q5, m, a, l, x] = v;
    section_forces_couple([q0, q1, q2, q3, q4, q5], m, a, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_forces_couple, call = section_forces_couple_flat, u = section_forces_couple_u, propagate = section_forces_couple_propagate,
    inputs = [q0, q1, q2, q3, q4, q5, m, a, l, x], n = 10, m = 3,
    limits = |&[_q0, _q1, _q2, _q3, _q4, _q5, _m, _a, l, _x]: &[f64; 10]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::between(0.0, false, l, false), Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 3], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(-3.0_f64, 0.01).unwrap(), Measured::new(-1.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(7.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()", pargs = "[1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64], 7.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", args = "1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64, 7.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
    seam = section_forces_couple_seam,
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_forces_linear_flat<D: Float>(v: [D; 12]) -> Result<[D; 3], Error> {
    let [q0, q1, q2, q3, q4, q5, w1, w2, a, b, l, x] = v;
    section_forces_linear([q0, q1, q2, q3, q4, q5], w1, w2, a, b, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_forces_linear, call = section_forces_linear_flat, u = section_forces_linear_u, propagate = section_forces_linear_propagate,
    inputs = [q0, q1, q2, q3, q4, q5, w1, w2, a, b, l, x], n = 12, m = 3,
    limits = |&[_q0, _q1, _q2, _q3, _q4, _q5, _w1, _w2, a, _b, l, _x]: &[f64; 12]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::between(0.0, false, l, false), Limit::between(a, true, l, false), Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 3], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(-3.0_f64, 0.01).unwrap(), Measured::new(-1.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(6.0_f64, 0.01).unwrap(), Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "[1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64], 2.0_f64, 6.0_f64, 1.0_f64, 3.0_f64, 5.0_f64, 4.0_f64", args = "1.0_f64, 2.0_f64, -3.0_f64, -1.0_f64, 4.0_f64, 5.0_f64, 2.0_f64, 6.0_f64, 1.0_f64, 3.0_f64, 5.0_f64, 4.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_deflection_point_flat<D: Float>(v: [D; 12]) -> Result<[D; 2], Error> {
    let [d0, d1, d2, d3, d4, d5, e, i, p, a, l, x] = v;
    section_deflection_point([d0, d1, d2, d3, d4, d5], e, i, p, a, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_deflection_point, call = section_deflection_point_flat, u = section_deflection_point_u, propagate = section_deflection_point_propagate,
    inputs = [d0, d1, d2, d3, d4, d5, e, i, p, a, l, x], n = 12, m = 2,
    limits = |&[_d0, _d1, _d2, _d3, _d4, _d5, _e, _i, _p, _a, l, _x]: &[f64; 12]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::between(0.0, false, l, false), Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 2], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.001_f64, 0.01).unwrap(), Measured::new(0.002_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.003_f64, 0.01).unwrap(), Measured::new(-0.002_f64, 0.01).unwrap(), Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(10.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()", pargs = "[0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64], 200.0_f64, 0.0002_f64, 10.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", args = "0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64, 200.0_f64, 0.0002_f64, 10.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_deflection_couple_flat<D: Float>(v: [D; 12]) -> Result<[D; 2], Error> {
    let [d0, d1, d2, d3, d4, d5, e, i, m, a, l, x] = v;
    section_deflection_couple([d0, d1, d2, d3, d4, d5], e, i, m, a, l, x)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_deflection_couple, call = section_deflection_couple_flat, u = section_deflection_couple_u, propagate = section_deflection_couple_propagate,
    inputs = [d0, d1, d2, d3, d4, d5, e, i, m, a, l, x], n = 12, m = 2,
    limits = |&[_d0, _d1, _d2, _d3, _d4, _d5, _e, _i, _m, _a, l, _x]: &[f64; 12]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::between(0.0, false, l, false), Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 2], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.001_f64, 0.01).unwrap(), Measured::new(0.002_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.003_f64, 0.01).unwrap(), Measured::new(-0.002_f64, 0.01).unwrap(), Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(7.0_f64, 0.01).unwrap(), Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()", pargs = "[0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64], 200.0_f64, 0.0002_f64, 7.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", args = "0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64, 200.0_f64, 0.0002_f64, 7.0_f64, 1.5_f64, 5.0_f64, 3.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn section_deflection_linear_flat<D: Float>(v: [D; 14]) -> Result<[D; 2], Error> {
    let [d0, d1, d2, d3, d4, d5, e, i, w1, w2, a, b, l, x] = v;
    section_deflection_linear(
        [d0, d1, d2, d3, d4, d5],
        e,
        i,
        LinearLoad { w1, w2, a, b },
        l,
        x,
    )
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::diagram", plain = section_deflection_linear, call = section_deflection_linear_flat, u = section_deflection_linear_u, propagate = section_deflection_linear_propagate,
    inputs = [d0, d1, d2, d3, d4, d5, e, i, w1, w2, a, b, l, x], n = 14, m = 2,
    limits = |&[_d0, _d1, _d2, _d3, _d4, _d5, _e, _i, _w1, _w2, a, _b, l, _x]: &[f64; 14]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::between(0.0, false, l, false), Limit::between(a, true, l, false), Limit::POSITIVE, Limit::between(0.0, false, l, false)], ret = [crate::uncertain::Field<T>; 2], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.001_f64, 0.01).unwrap(), Measured::new(0.002_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.003_f64, 0.01).unwrap(), Measured::new(-0.002_f64, 0.01).unwrap(), Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(6.0_f64, 0.01).unwrap(), Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(5.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "[0.0_f64, 0.001, 0.002, 0.0, 0.003, -0.002], 200.0_f64, 0.0002_f64, ricemath_frame::diagram::LinearLoad { w1: 2.0, w2: 6.0, a: 1.0, b: 3.0 }, 5.0_f64, 4.0_f64", args = "0.0_f64, 0.001_f64, 0.002_f64, 0.0_f64, 0.003_f64, -0.002_f64, 200.0_f64, 0.0002_f64, 2.0_f64, 6.0_f64, 1.0_f64, 3.0_f64, 5.0_f64, 4.0_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}
