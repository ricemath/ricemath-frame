//! Inclined (skew) roller supports of a plane frame, by rotating the dofs of one node.
//!
//! Local `x` runs along the surface with direction cosines `(cos, sin)`; local `y` is normal.
//! `T = [[c, s, 0], [-s, c, 0], [0, 0, 1]]`, `K' = T K T^T`. [`inclined_restrain`] fixes local
//! `y` by elimination (zero row and column, unit diagonal, zero load). Node `i` owns indices
//! `3 i..3 i + 3` of the dense row-major system.
//! No citation locator is given: no source text was read for this module.

use crate::band::{get, set};
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uncertain::Limit;

fn check_axes<T: Float>(cos: T, sin: T) -> Result<(), Error> {
    let norm = cos * cos + sin * sin;
    let tol = T::from_f64(64.0) * T::EPSILON;
    if !(cos.is_finite() && sin.is_finite() && (norm - T::ONE).abs() <= tol) {
        return Err(invalid("cos", "cos^2 + sin^2 must be 1 within 64 eps"));
    }
    Ok(())
}

/// Applies `T` (or `T^T` when `back`) to the translation pair at `at`.
fn rot2<T: Float>(v: &mut [T], at: usize, cos: T, sin: T, back: bool) {
    let (x, y) = (get(v, at), get(v, at + 1));
    let s = if back { T::ZERO - sin } else { sin };
    set(v, at, cos * x + s * y);
    set(v, at + 1, cos * y - s * x);
}

/// The rotation matrix `T` of a node for a surface with direction cosines `(cos, sin)`.
///
/// # Usage
/// Units: none. Valid range: finite, `cos^2 + sin^2 = 1` within `64 eps`.
/// # Errors
/// [`Error::InvalidInput`] `cos` when the range is violated.
/// # Examples
/// ```
/// use ricemath_frame::inclined::inclined_rotation;
/// let t = inclined_rotation(0.6_f64, 0.8).unwrap();
/// assert_eq!(t[0], [0.6, 0.8, 0.0]);
/// assert_eq!(t[1], [-0.8, 0.6, 0.0]);
/// ```
/// # See also
/// - [`inclined_restrain`]: applies it to a system.
///
/// # References
/// - Method: `docs/methods/inclined.md`, section `inclined_rotation`.
/// - Kind: definition.
pub fn inclined_rotation<T: Float>(cos: T, sin: T) -> Result<[[T; 3]; 3], Error> {
    check_axes(cos, sin)?;
    let (z, o) = (T::ZERO, T::ONE);
    Ok([[cos, sin, z], [z - sin, cos, z], [z, z, o]])
}

/// Rotates node `node` of the dense symmetric system `k` (`n x n`, both triangles) and `f`
/// (`n = f.len()`, a multiple of 3) to the inclined axes and fixes the local `y` dof.
///
/// Call after assembly, solve with [`crate::linalg::ldlt_solve`], then [`inclined_restore`].
/// # Usage
/// Units: those of `k` and `f`.
/// # Errors
/// [`Error::InvalidInput`]: `cos` for a non-unit pair; `k` when `k.len() < n * n`; `node` when
/// `3 * node + 3 > n`.
/// # Examples
/// ```
/// use ricemath_frame::inclined::{inclined_restore, inclined_restrain};
/// use ricemath_frame::linalg::ldlt_solve;
/// let mut k = [10.0_f64, 0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 5.0];
/// let mut f = [7.0_f64, 0.0, 0.0];
/// inclined_restrain(&mut k, &mut f, 0, 0.6, 0.8).unwrap();
/// ldlt_solve(&mut k, &mut f).unwrap();
/// inclined_restore(&mut f, 0, 0.6, 0.8).unwrap();
/// assert!((f[0] - 0.6 * 4.2 / 16.4).abs() < 1e-12);
/// ```
/// # See also
/// - [`inclined_rotation`]: the matrix `T`.
///
/// # References
/// - Method: `docs/methods/inclined.md`, section `inclined_restrain`.
/// - Kind: derived.
pub fn inclined_restrain<T: Float>(
    k: &mut [T],
    f: &mut [T],
    node: usize,
    cos: T,
    sin: T,
) -> Result<(), Error> {
    check_axes(cos, sin)?;
    let n = f.len();
    if k.len() < n.saturating_mul(n) {
        return Err(invalid("k", "must hold at least n * n values"));
    }
    let at = node.saturating_mul(3);
    if at.saturating_add(3) > n {
        return Err(invalid("node", "must be a node of the system"));
    }
    if !f.iter().all(|v| v.is_finite()) {
        return Err(invalid("f", "must be finite"));
    }
    if !k.iter().take(n.saturating_mul(n)).all(|v| v.is_finite()) {
        return Err(invalid("k", "must be finite"));
    }
    for j in 0..n {
        let (x, y) = (get(k, at * n + j), get(k, (at + 1) * n + j));
        set(k, at * n + j, cos * x + sin * y);
        set(k, (at + 1) * n + j, cos * y - sin * x);
    }
    for i in 0..n {
        rot2(k, i * n + at, cos, sin, false);
    }
    rot2(f, at, cos, sin, false);
    for i in 0..n {
        set(k, i * n + at + 1, T::ZERO);
        set(k, (at + 1) * n + i, T::ZERO);
    }
    set(k, (at + 1) * (n + 1), T::ONE);
    set(f, at + 1, T::ZERO);
    Ok(())
}

/// Rotates the local values of node `node` in `v` back to global axes (`v = T^T v'`).
///
/// # Usage
/// Use on the displacements after a solve of a system made by [`inclined_restrain`]. Units:
/// those of `v`.
/// # Errors
/// [`Error::InvalidInput`]: `cos` for a non-unit pair; `node` when `3 * node + 3 > v.len()`.
/// # Examples
/// ```
/// use ricemath_frame::inclined::inclined_restore;
/// let mut v = [1.0_f64, 0.0, 0.0];
/// inclined_restore(&mut v, 0, 0.6, 0.8).unwrap();
/// assert_eq!(v, [0.6, 0.8, 0.0]);
/// ```
/// # See also
/// - [`inclined_restrain`]: the forward rotation.
///
/// # References
/// - Method: `docs/methods/inclined.md`, section `inclined_restore`.
/// - Kind: derived.
pub fn inclined_restore<T: Float>(v: &mut [T], node: usize, cos: T, sin: T) -> Result<(), Error> {
    check_axes(cos, sin)?;
    if node.saturating_mul(3).saturating_add(3) > v.len() {
        return Err(invalid("node", "must be a node of the system"));
    }
    if !v.iter().all(|x| x.is_finite()) {
        return Err(invalid("v", "must be finite"));
    }
    rot2(v, 3 * node, cos, sin, true);
    Ok(())
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::inclined", plain = inclined_rotation, u = inclined_rotation_u, propagate = inclined_rotation_propagate,
    inputs = [cos, sin], n = 2, m = 9,
    limits = |_: &[f64; 2]| [Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 3]; 3], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(0.6_f64, 0.0).unwrap(), Measured::new(0.8_f64, 0.0).unwrap()", args = "0.6_f64, 0.8_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

#[rustfmt::skip]
#[path = "generated/inclined.rs"]
mod forms;
pub use forms::*;
