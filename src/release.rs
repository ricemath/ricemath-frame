//! Member end releases (hinges): the condensed local stiffness and fixed-end forces.
//!
//! The specification is in `spec/release.yaml` and the tests are in `tests/release.rs`.
//!
//! A released end carries no moment. Static condensation removes the rotation of a released
//! end from the element: the condensed matrix and fixed-end vector have 0 in the row and the
//! column of that rotation.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn released_local_stiffness<T: Float>(e: T, a: T, i: T, l: T, release: Release)
//!     -> Result<[[T; 6]; 6], Error>
//! pub fn released_fixed_end<T: Float>(l: T, fef: [T; 6], release: Release)
//!     -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/release.yaml` | `released_local_stiffness`, `released_fixed_end` | `values.tsv released_local_stiffness`, `released_fixed_end` |
//!
//! Input rules (checked first, in this order; `crate::error`): `released_local_stiffness`:
//! `e`, `a`, `i`, `l` finite and greater than 0 (names `e`, `a`, `i`, `l`).
//! `released_fixed_end`: `l` finite and greater than 0 (`l`); every value of `fef` finite
//! (`fef`). A result entry that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `released` and `released_fef`):
//!
//! ```text
//! released_local_stiffness:
//!   k = crate::element::local_matrix(crate::element::parts(e, a, i, l))
//!   the indices r: Neither none; Start 2; End 5; Both 2, then 5
//!   for each r: from a copy c of k: k[x][y] = c[x][y] - c[x][r] * (c[r][y] / c[r][r])
//!               for all x, y; then row r and column r of k are set to 0
//! released_fixed_end (three_half = 3 / (2 * l), inv = 1 / l):
//!   start vector [0, three_half, 1, 0, -three_half, 0.5]
//!   end vector   [0, three_half, 0.5, 0, -three_half, 1]
//!   both vector  [0, inv, 0, 0, -inv, 1]
//!   Neither: fef unchanged; Start: (start vector, r = 2); End: (end vector, r = 5);
//!   Both: (start vector, r = 2), then (both vector, r = 5)
//!   each step: fr = f[r]; f[j] = f[j] - vector[j] * fr for all j; then f[r] = 0
//! ```
//!
//! The release enum is `crate::model::Release` (`Neither`, `Start`, `End`, `Both`).

use crate::element::{local_matrix, parts};
use crate::error::{Error, check_finite, check_positive, values};
use crate::float::Float;
use crate::model::Release;
use crate::uncertain::Limit;

/// Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that
/// is pinned to its neighbour.
///
/// The local stiffness with released end rotations removed by static condensation.
///
/// # Usage
///
/// Use for a frame member with a moment hinge; use [`crate::frame_local_stiffness`]
/// for a member without releases. `release` selects neither, start, end, or both rotations.
/// `e` (force/length²), `a` (length²), `i` (length⁴), and `l` (length) must be finite
/// and positive, in consistent units. The matrix uses `[u1, v1, theta1, u2, v2, theta2]`.
/// A hinge removes moment stiffness, not translation; condense loads with
/// [`released_fixed_end`] using the same release.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `e`, `a`, `i`, or `l`,
/// checked in that order. [`Error::NoValue`] for a nonfinite matrix entry.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Release, released_local_stiffness};
/// let k = released_local_stiffness(8.0_f64, 2.0, 1.0, 2.0, Release::Start).unwrap();
/// assert_eq!(k[1][1], 3.0); // Exact binary inputs and result.
/// assert_eq!(k[2][2].to_bits(), 0);
/// ```
///
/// # How it fits
///
/// Use it instead of [`frame_local_stiffness`](crate::frame_local_stiffness) for a member with
/// a hinge. Use [`released_fixed_end`] for the loads of the same
/// member; [`frame_solve`](crate::frame_solve) does both for you. The method is the [static
/// condensation](https://en.wikipedia.org/wiki/Guyan_reduction).
///
/// # See also
///
/// [`crate::frame_local_stiffness`] gives the unreleased matrix;
/// [`released_fixed_end`] condenses loads; [`crate::frame_solve`] assembles released members.
///
/// # References
/// - Method: docs/methods/release.md, section released_local_stiffness.
/// - Kind: derived.
pub fn released_local_stiffness<T: Float>(
    e: T,
    a: T,
    i: T,
    l: T,
    release: Release,
) -> Result<[[T; 6]; 6], Error> {
    check_positive("e", e)?;
    check_positive("a", a)?;
    check_positive("i", i)?;
    check_positive("l", l)?;
    let mut k = local_matrix(parts(e, a, i, l));
    if matches!(release, Release::Start | Release::Both) {
        let pivot = k[2];
        let column = k.map(|row| row[2]);
        condense(&mut k, pivot, column, pivot[2], 2);
    }
    if matches!(release, Release::End | Release::Both) {
        let pivot = k[5];
        let column = k.map(|row| row[5]);
        condense(&mut k, pivot, column, pivot[5], 5);
    }
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

/// Local plane-frame stiffness including shear deformation.
///
/// Inputs must be finite and positive, checked in signature order. The matrix uses
/// `[u1, v1, theta1, u2, v2, theta2]` with the same signs as the Euler-Bernoulli matrix.
///
/// # Usage
///
/// Use for a shear-deformable frame member in local axes. Keep all properties and length
/// in consistent units.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first nonpositive or nonfinite input. [`Error::NoValue`]
/// means a matrix entry is not finite in the result type.
///
/// # Examples
///
/// ```
/// let k = ricemath_frame::release::timoshenko_local_stiffness(200.0_f64, 80.0, 2.0, 1.5, 3.0, 4.0).unwrap();
/// assert_eq!(k[0][0], 100.0);
/// ```
///
/// # See also
///
/// [`timoshenko_global_stiffness`] rotates this matrix to global axes.
///
/// # References
/// - Method: docs/methods/release.md, section timoshenko_local_stiffness.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn timoshenko_local_stiffness<T: Float>(
    e: T,
    g: T,
    a: T,
    a_shear: T,
    i: T,
    l: T,
) -> Result<[[T; 6]; 6], Error> {
    check_positive("e", e)?;
    check_positive("g", g)?;
    check_positive("a", a)?;
    check_positive("a_shear", a_shear)?;
    check_positive("i", i)?;
    check_positive("l", l)?;
    let axial = e * (a / l);
    let phi = (T::from_f64(12.0) * e * i / g) / a_shear / l / l;
    let d = T::ONE / (T::ONE + phi);
    let ei = e * (i / l);
    let q = T::from_f64(12.0) * ei / l / l * d;
    let r = T::from_f64(6.0) * ei / l * d;
    let h = (T::from_f64(4.0) + phi) * ei * d;
    let j = (T::from_f64(2.0) - phi) * ei * d;
    let z = T::ZERO;
    let k = [
        [axial, z, z, -axial, z, z],
        [z, q, r, z, -q, r],
        [z, r, h, z, -r, j],
        [-axial, z, z, axial, z, z],
        [z, -q, -r, z, q, -r],
        [z, r, j, z, -r, h],
    ];
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

/// Global plane-frame stiffness including shear deformation.
///
/// # Usage
///
/// Supply positive finite section properties and distinct finite end points in global axes.
///
/// # Errors
///
/// [`Error::InvalidInput`] names an invalid property or point. [`Error::NoValue`] means
/// an output entry is not finite.
///
/// # Examples
///
/// ```
/// let k = ricemath_frame::release::timoshenko_global_stiffness(200.0_f64, 80.0, 2.0, 1.5, 3.0, [0.0,0.0], [4.0,0.0]).unwrap();
/// assert!(k[0][0] > 0.0);
/// ```
///
/// # See also
///
/// [`timoshenko_local_stiffness`] gives the local matrix.
///
/// # References
/// - Method: docs/methods/release.md, section timoshenko_global_stiffness.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn timoshenko_global_stiffness<T: Float>(
    e: T,
    g: T,
    a: T,
    a_shear: T,
    i: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[[T; 6]; 6], Error> {
    check_positive("e", e)?;
    check_positive("g", g)?;
    check_positive("a", a)?;
    check_positive("a_shear", a_shear)?;
    check_positive("i", i)?;
    let (c, s, l) = crate::element::direction(start, end)?;
    let axial = e * (a / l);
    let phi = (T::from_f64(12.0) * e * i / g) / a_shear / l / l;
    let d = T::ONE / (T::ONE + phi);
    let ei = e * (i / l);
    let q = T::from_f64(12.0) * ei / l / l * d;
    let g_local = T::from_f64(6.0) * ei / l * d;
    let h = (T::from_f64(4.0) + phi) * ei * d;
    let h2 = (T::from_f64(2.0) - phi) * ei * d;
    let (cc, ss, cs) = (c * c, s * s, c * s);
    let xx = cc * axial + ss * q;
    let xy = cs * (axial - q);
    let yy = ss * axial + cc * q;
    let (sg, cg) = (s * g_local, c * g_local);
    let out = [
        [xx, xy, -sg, -xx, -xy, -sg],
        [xy, yy, cg, -xy, -yy, cg],
        [-sg, cg, h, sg, -cg, h2],
        [-xx, -xy, sg, xx, xy, sg],
        [-xy, -yy, -cg, xy, yy, -cg],
        [-sg, cg, h2, sg, -cg, h],
    ];
    for row in &out {
        values(*row)?;
    }
    Ok(out)
}

/// Condenses from copied pivot entries; every other entry still holds its original value.
fn condense<T: Float>(k: &mut [[T; 6]; 6], pivot: [T; 6], column: [T; 6], diagonal: T, r: usize) {
    for (x, (row, cxr)) in k.iter_mut().zip(column).enumerate() {
        for (y, (entry, cry)) in row.iter_mut().zip(pivot).enumerate() {
            let value = *entry - cxr * (cry / diagonal);
            *entry = if x == r || y == r { T::ZERO } else { value };
        }
    }
}

/// Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_`
/// functions, for a member with a hinge.
///
/// The fixed-end forces with zero moment at each released end.
///
/// # Usage
///
/// Use to condense an unreleased load vector for a hinged frame member; use
/// [`released_local_stiffness`] for its matching stiffness. `l` is finite, positive length;
/// all `fef` entries must be finite, ordered `[N1, V1, M1, N2, V2, M2]` in local axes.
/// Use consistent force and force×length units. `release` selects the hinged ends.
/// Do not condense a vector twice. When using [`crate::frame_solve`], supply unreleased
/// member loads: that solver applies the member releases itself.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `l`, then nonfinite `fef`
/// entries. [`Error::NoValue`] for a nonfinite result entry.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Release, released_fixed_end};
/// let f = released_fixed_end(2.0_f64, [0.0, 0.0, 4.0, 0.0, 0.0, 0.0], Release::Start).unwrap();
/// assert_eq!(f, [0.0, -3.0, 0.0, 0.0, 3.0, -2.0]); // Exact binary values.
/// ```
///
/// # How it fits
///
/// Call it once on the result of a `fef_` function such as [`fef_uniform`](crate::fef_uniform).
/// The matching stiffness is [`released_local_stiffness`]. Do
/// not apply it twice. The method is the [static
/// condensation](https://en.wikipedia.org/wiki/Guyan_reduction).
///
/// # See also
///
/// [`released_local_stiffness`] condenses stiffness; [`crate::fef_uniform`] creates
/// unreleased transverse load forces; [`crate::frame_solve`] applies releases automatically.
///
/// # References
/// - Method: docs/methods/release.md, section released_fixed_end.
/// - Kind: derived.
pub fn released_fixed_end<T: Float>(l: T, fef: [T; 6], release: Release) -> Result<[T; 6], Error> {
    check_positive("l", l)?;
    check_finite("fef", &fef)?;
    let mut f = fef;
    let three_half = T::from_f64(3.0) / (T::TWO * l);
    let inv = T::ONE / l;
    if matches!(release, Release::Start | Release::Both) {
        let fr = f[2];
        let ratio = [T::ZERO, three_half, T::ONE, T::ZERO, -three_half, T::HALF];
        for (entry, factor) in f.iter_mut().zip(ratio) {
            *entry = *entry - factor * fr;
        }
        f[2] = T::ZERO;
    }
    if matches!(release, Release::End | Release::Both) {
        let ratio = if matches!(release, Release::Both) {
            [T::ZERO, inv, T::ZERO, T::ZERO, -inv, T::ONE]
        } else {
            [T::ZERO, three_half, T::HALF, T::ZERO, -three_half, T::ONE]
        };
        let fr = f[5];
        for (entry, factor) in f.iter_mut().zip(ratio) {
            *entry = *entry - factor * fr;
        }
        f[5] = T::ZERO;
    }
    values(f)
}

/// Local stiffness `K - Kb (kr + S)^-1 Kb^T`, with `Kb = K[:, [2,5]]`, `S = diag(k1,k2)`.
/// Here `kr = c [[4,2],[2,4]]`, `c = EI/l`; determinant `(4c+k1)(4c+k2)-4c^2 > 0`.
/// Normalize by the diagonal product: `t = 1-(2c/(4c+k1))(2c/(4c+k2))`, avoiding overflow.
/// # Usage
///
/// Supply elastic properties, length and nonnegative end rotational stiffnesses.
/// Zero rotational stiffness gives a hinge; use consistent units for all inputs.
///
/// # Errors
/// Checks finite positive `e`, `a`, `i`, `l`, then finite nonnegative `k1`, `k2`.
/// [`Error::InvalidInput`] names the first bad argument; nonfinite results give [`Error::NoValue`].
/// # Examples
/// ```
/// ricemath_frame::release::spring_local_stiffness(8.0_f64, 2.0, 1.0, 1.0, 8.0, 8000.0).unwrap();
/// ```
///
/// # See also
///
/// - [`spring_fixed_end`]: related member calculations.
///
/// # References
/// - Method: docs/methods/release.md, section spring_local_stiffness.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn spring_local_stiffness<T: Float>(
    e: T,
    a: T,
    i: T,
    l: T,
    k1: T,
    k2: T,
) -> Result<[[T; 6]; 6], Error> {
    check_positive("e", e)?;
    check_positive("a", a)?;
    check_positive("i", i)?;
    check_positive("l", l)?;
    let [p, q, r] = spring_inverse(e * (i / l), k1, k2)?;
    let original = local_matrix(parts(e, a, i, l));
    let mut out = original;
    for (x, (row, left)) in out.iter_mut().zip(original).enumerate() {
        for (y, (entry, right)) in row.iter_mut().zip(original).enumerate() {
            let (b, d) = if x <= y { (left, right) } else { (right, left) };
            *entry = *entry - (b[2] * (p * d[2] + q * d[5]) + b[5] * (q * d[2] + r * d[5]));
        }
        values(*row)?;
    }
    Ok(out)
}
/// Fixed-end forces `f - Kb (kr + S)^-1 f_r`, using [`spring_local_stiffness`]'s inverse.
/// # Usage
///
/// Supply the unreleased local fixed-end forces and the end rotational stiffnesses.
/// Use the same properties and springs as in [`spring_local_stiffness`].
///
/// # Errors
/// Checks finite positive `e`, `i`, `l`, then finite nonnegative `k1`, `k2`,
/// then finite `fef`. First bad input gives [`Error::InvalidInput`]; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// ricemath_frame::release::spring_fixed_end(8.0_f64, 1.0, 1.0, 0.0, 0.0, [0.0; 6]).unwrap();
/// ```
///
/// # See also
///
/// - [`spring_local_stiffness`]: related member calculations.
///
/// # References
/// - Method: docs/methods/release.md, section spring_fixed_end.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn spring_fixed_end<T: Float>(
    e: T,
    i: T,
    l: T,
    k1: T,
    k2: T,
    fef: [T; 6],
) -> Result<[T; 6], Error> {
    check_positive("e", e)?;
    check_positive("i", i)?;
    check_positive("l", l)?;
    let [p, q, r] = spring_inverse(e * (i / l), k1, k2)?;
    check_finite("fef", &fef)?;
    let (u, v) = (p * fef[2] + q * fef[5], q * fef[2] + r * fef[5]);
    let k = local_matrix(parts(e, T::ONE, i, l));
    let mut out = fef;
    for (entry, row) in out.iter_mut().zip(k) {
        *entry = *entry - (row[2] * u + row[5] * v);
    }
    values(out)
}
fn spring_inverse<T: Float>(c: T, k1: T, k2: T) -> Result<[T; 3], Error> {
    for (name, k) in [("k1", k1), ("k2", k2)] {
        if !k.is_finite() || k < T::ZERO {
            return Err(crate::error::invalid(
                name,
                "must be finite and nonnegative",
            ));
        }
    }
    let h = T::TWO * c;
    let (a, d) = (T::TWO * h + k1, T::TWO * h + k2);
    let t = T::ONE - (h / a) * (h / d);
    Ok([(T::ONE / a) / t, -((h / a) / d) / t, (T::ONE / d) / t])
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::release", plain = released_local_stiffness, u = released_local_stiffness_u, propagate = released_local_stiffness_propagate,
    inputs = [e, a, i, l], n = 4, m = 36,
    limits = |_: &[f64; 4]| [Limit::POSITIVE; 4], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "200.0_f64, 0.01_f64, 0.0002_f64, 4.0_f64", eargs = ", Release::Start",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [release: Release], uses = "use ricemath_frame::Release;",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::release", plain = timoshenko_local_stiffness, u = timoshenko_local_stiffness_u, propagate = timoshenko_local_stiffness_propagate,
    inputs = [e, g, a, a_shear, i, l], n = 6, m = 36,
    limits = |_: &[f64; 6]| [Limit::POSITIVE; 6], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(80.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.005_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "200.0_f64, 80.0_f64, 0.01_f64, 0.005_f64, 0.0002_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::release", plain = spring_local_stiffness, u = spring_local_stiffness_u, propagate = spring_local_stiffness_propagate,
    inputs = [e, a, i, l, k1, k2], n = 6, m = 36,
    limits = |_: &[f64; 6]| [Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(1000.0_f64, 0.01).unwrap(), Measured::new(2000.0_f64, 0.01).unwrap()", args = "200.0_f64, 0.01_f64, 0.0002_f64, 4.0_f64, 1000.0_f64, 2000.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn timoshenko_global_stiffness_flat<D: Float>(v: [D; 9]) -> Result<[[D; 6]; 6], Error> {
    let [e, g, a, a_shear, i, s0, s1, t0, t1] = v;
    timoshenko_global_stiffness(e, g, a, a_shear, i, [s0, s1], [t0, t1])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::release", plain = timoshenko_global_stiffness, call = timoshenko_global_stiffness_flat, u = timoshenko_global_stiffness_u, propagate = timoshenko_global_stiffness_propagate,
    inputs = [e, g, a, a_shear, i, s0, s1, t0, t1], n = 9, m = 36,
    limits = |&[_e, _g, _a, _a_shear, _i, _s0, _s1, _t0, _t1]: &[f64; 9]| [Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(80.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.005_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "200.0_f64, 80.0_f64, 0.01_f64, 0.005_f64, 0.0002_f64, [0.0_f64, 0.0_f64], [3.0_f64, 4.0_f64]", args = "200.0_f64, 80.0_f64, 0.01_f64, 0.005_f64, 0.0002_f64, 0.0_f64, 0.0_f64, 3.0_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn released_fixed_end_flat<D: Float>(v: [D; 7], release: Release) -> Result<[D; 6], Error> {
    let [l, f0, f1, f2, f3, f4, f5] = v;
    released_fixed_end(l, [f0, f1, f2, f3, f4, f5], release)
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::release", plain = released_fixed_end, call = released_fixed_end_flat, u = released_fixed_end_u, propagate = released_fixed_end_propagate,
    inputs = [l, f0, f1, f2, f3, f4, f5], n = 7, m = 6,
    limits = |&[_l, _f0, _f1, _f2, _f3, _f4, _f5]: &[f64; 7]| [Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(-13.3_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(13.3_f64, 0.01).unwrap()", pargs = "4.0_f64, [0.0_f64, -10.0_f64, -13.3_f64, 0.0_f64, -10.0_f64, 13.3_f64]", args = "4.0_f64, 0.0_f64, -10.0_f64, -13.3_f64, 0.0_f64, -10.0_f64, 13.3_f64", eargs = ", Release::Start",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [release: Release], uses = "use ricemath_frame::Release;",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn spring_fixed_end_flat<D: Float>(v: [D; 11]) -> Result<[D; 6], Error> {
    let [e, i, l, k1, k2, f0, f1, f2, f3, f4, f5] = v;
    spring_fixed_end(e, i, l, k1, k2, [f0, f1, f2, f3, f4, f5])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::release", plain = spring_fixed_end, call = spring_fixed_end_flat, u = spring_fixed_end_u, propagate = spring_fixed_end_propagate,
    inputs = [e, i, l, k1, k2, f0, f1, f2, f3, f4, f5], n = 11, m = 6,
    limits = |&[_e, _i, _l, _k1, _k2, _f0, _f1, _f2, _f3, _f4, _f5]: &[f64; 11]| [Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [crate::uncertain::Field<T>; 6], flat = crate::shape::flat_vec, shape = |p| Ok(crate::shape::shape_vec(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(1000.0_f64, 0.01).unwrap(), Measured::new(2000.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(-13.3_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(13.3_f64, 0.01).unwrap()", pargs = "200.0_f64, 0.0002_f64, 4.0_f64, 1000.0_f64, 2000.0_f64, [0.0_f64, -10.0_f64, -13.3_f64, 0.0_f64, -10.0_f64, 13.3_f64]", args = "200.0_f64, 0.0002_f64, 4.0_f64, 1000.0_f64, 2000.0_f64, 0.0_f64, -10.0_f64, -13.3_f64, 0.0_f64, -10.0_f64, 13.3_f64", eargs = "",
    peek = "u[0].unwrap().value.to_bits() == plain[0].to_bits()", extra = [], uses = "",
}
