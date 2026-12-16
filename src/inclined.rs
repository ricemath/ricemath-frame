//! Inclined (skew) roller supports of a plane frame, by rotating the three degrees of freedom of
//! one node.
//!
//! A roller on an inclined surface restrains the displacement normal to the surface. The node
//! axes are rotated so that local `x` runs along the surface with direction cosines
//! `(cos, sin)` and local `y` is normal to it (`y = (-sin, cos)`). The rotation of a node vector
//! `(ux, uy, rz)` is `T = [[c, s, 0], [-s, c, 0], [0, 0, 1]]`. A matrix becomes `T K T^T`. The
//! support then fixes the local `y` degree of freedom, which [`inclined_restrain`] does by
//! elimination (zero row and column, unit diagonal, zero load). The direction cosines are the
//! input, so the module needs no trigonometric function.
//!
//! The vectors and the dense `n x n` row-major matrix use the dof order of the plane frame:
//! node `i` owns indices `3 i`, `3 i + 1`, `3 i + 2`. No citation locator is given: no source
//! text was read for this module.

use crate::error::{Error, invalid};
use crate::float::Float;

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

fn set<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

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
///
/// Use to build your own transformation. Units: none. Valid range: finite values with
/// `cos^2 + sin^2 = 1` within `64 eps`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `cos` when the range is violated.
///
/// # Examples
///
/// ```
/// use ricemath_frame::inclined::inclined_rotation;
/// let t = inclined_rotation(0.6_f64, 0.8).unwrap();
/// assert_eq!(t[0], [0.6, 0.8, 0.0]);
/// assert_eq!(t[1], [-0.8, 0.6, 0.0]);
/// ```
///
/// # See also
///
/// - [`inclined_restrain`]: applies it to a system.
pub fn inclined_rotation<T: Float>(cos: T, sin: T) -> Result<[[T; 3]; 3], Error> {
    check_axes(cos, sin)?;
    let z = T::ZERO;
    Ok([[cos, sin, z], [z - sin, cos, z], [z, z, T::ONE]])
}

/// Rotates node `node` of the dense system `k` (`n x n`) and the vector `f` to the inclined
/// axes (`K' = T K T^T`, `f' = T f`) and fixes the local `y` degree of freedom.
///
/// # Usage
///
/// Call it after assembly and before [`crate::linalg::ldlt_solve`]. Solve, then call
/// [`inclined_restore`] on the result to get global displacements. `k` must be the full
/// symmetric matrix (both triangles). Units: those of `k` and `f`. `n = f.len()`, a multiple
/// of 3.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `cos` when `(cos, sin)` is not a unit pair; `k` when
/// `k.len() < n * n`; `node` when `3 * node + 3 > n`.
///
/// # Examples
///
/// ```
/// use ricemath_frame::inclined::{inclined_restore, inclined_restrain};
/// use ricemath_frame::linalg::ldlt_solve;
/// // One node, spring kx = 10 along x, ky = 20 along y, rotation spring 5, load 7 along x.
/// let mut k = [10.0_f64, 0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 5.0];
/// let mut f = [7.0_f64, 0.0, 0.0];
/// inclined_restrain(&mut k, &mut f, 0, 0.6, 0.8).unwrap();
/// ldlt_solve(&mut k, &mut f).unwrap();
/// inclined_restore(&mut f, 0, 0.6, 0.8).unwrap();
/// assert!((f[0] - 0.6 * 4.2 / 16.4).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`inclined_restore`]: back to global axes.
/// - [`inclined_rotation`]: the matrix `T`.
pub fn inclined_restrain<T: Float>(
    k: &mut [T],
    f: &mut [T],
    node: usize,
    cos: T,
    sin: T,
) -> Result<(), Error> {
    check_axes(cos, sin)?;
    let n = f.len();
    if k.len() < n * n {
        return Err(invalid("k", "must hold at least n * n values"));
    }
    let at = 3 * node;
    if at + 3 > n {
        return Err(invalid("node", "must be a node of the system"));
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
    let fixed = at + 1;
    for i in 0..n {
        set(k, i * n + fixed, T::ZERO);
        set(k, fixed * n + i, T::ZERO);
    }
    set(k, fixed * n + fixed, T::ONE);
    set(f, fixed, T::ZERO);
    Ok(())
}

/// Rotates the local values of node `node` in `v` back to global axes (`v = T^T v'`).
///
/// # Usage
///
/// Use on the displacement vector after the solve of a system made by [`inclined_restrain`].
/// Units: those of `v`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `cos` for a pair that is not a unit pair; `node` when
/// `3 * node + 3 > v.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_frame::inclined::inclined_restore;
/// let mut v = [1.0_f64, 0.0, 0.0];
/// inclined_restore(&mut v, 0, 0.6, 0.8).unwrap();
/// assert_eq!(v, [0.6, -0.8, 0.0]);
/// ```
///
/// # See also
///
/// - [`inclined_restrain`]: the forward rotation.
pub fn inclined_restore<T: Float>(v: &mut [T], node: usize, cos: T, sin: T) -> Result<(), Error> {
    check_axes(cos, sin)?;
    if 3 * node + 3 > v.len() {
        return Err(invalid("node", "must be a node of the system"));
    }
    rot2(v, 3 * node, cos, sin, true);
    Ok(())
}
