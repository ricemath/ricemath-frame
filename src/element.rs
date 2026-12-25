//! Element stiffness matrices: the plane frame element and the truss bar.
//!
//! This module is the model for the functions: the input checks, the method in a stated order of operations, the docs and the tests (`tests/element.rs`).
//!
//! The frame element is the Euler-Bernoulli beam-column with the end vector
//! `[u1, v1, theta1, u2, v2, theta2]` in local axes and the end forces `[N1, V1, M1, N2, V2,
//! M2]` (the forces and moments on the member at its ends). Shear deformation is not in
//! release 0.1.
//!
//! Method (the float mirror `tools/oracle/mirror.py` measured the fixture tolerances for it):
//!
//! ```text
//! axial = e * (a / l);  flex1 = e * (i / l);  flex2 = flex1 / l;  flex3 = flex2 / l
//! p = axial;  q = 12 * flex3;  g = 6 * flex2;  h = 4 * flex1;  h2 = 2 * flex1
//! direction: dx = x2 - x1, dy = y2 - y1, l = hypot(dx, dy), c = dx / l, s = dy / l
//! global frame entries: xx = c*c*p + s*s*q, xy = c*s*(p - q), yy = s*s*p + c*c*q,
//!                       sg = s * g, cg = c * g
//! truss: p = e * (a / l); entries p * (c * c), p * (c * s), p * (s * s)
//! ```
//!
//! The divisions by `l` one at a time keep `l^3` out of the method: `12 E I / l^3` has a
//! value in `f32` also where `l^3` overflows. `hypot` keeps `dx^2 + dy^2` out of it.

use crate::error::{Error, check_positive, invalid, values};
use crate::float::Float;
use crate::uncertain::Limit;

/// `[p, q, g, h, h2] = [EA/l, 12EI/l^3, 6EI/l^2, 4EI/l, 2EI/l]` in the order of the module
/// doc (no checks).
pub(crate) fn parts<T: Float>(e: T, a: T, i: T, l: T) -> [T; 5] {
    let axial = e * (a / l);
    let flex1 = e * (i / l);
    let flex2 = flex1 / l;
    let flex3 = flex2 / l;
    [
        axial,
        T::from_f64(12.0) * flex3,
        T::from_f64(6.0) * flex2,
        T::from_f64(4.0) * flex1,
        T::TWO * flex1,
    ]
}

/// The 6x6 local stiffness from [`parts`] (no checks).
pub(crate) fn local_matrix<T: Float>(parts: [T; 5]) -> [[T; 6]; 6] {
    let [p, q, g, h, h2] = parts;
    let z = T::ZERO;
    [
        [p, z, z, -p, z, z],
        [z, q, g, z, -q, g],
        [z, g, h, z, -g, h2],
        [-p, z, z, p, z, z],
        [z, -q, -g, z, q, -g],
        [z, g, h2, z, -g, h],
    ]
}

/// Checks the end points and returns `(c, s, l)` of the element from `start` to `end`.
///
/// Errors: `InvalidInput` `start` or `end` (not finite), `end` (the same point as `start`).
pub(crate) fn direction<T: Float>(start: [T; 2], end: [T; 2]) -> Result<(T, T, T), Error> {
    if !start.iter().all(|v| v.is_finite()) {
        return Err(invalid("start", "must be finite"));
    }
    if !end.iter().all(|v| v.is_finite()) {
        return Err(invalid("end", "must be finite"));
    }
    let [x1, y1] = start;
    let [x2, y2] = end;
    let (dx, dy) = (x2 - x1, y2 - y1);
    let l = dx.hypot(dy);
    let has_length = l > T::ZERO;
    if has_length {
        Ok((dx / l, dy / l, l))
    } else {
        Err(invalid("end", "must differ from start"))
    }
}

/// Checks `e`, `a` and `i` (finite and greater than 0, in this order).
fn check_section<T: Float>(e: T, a: T, i: T) -> Result<(), Error> {
    check_positive("e", e)?;
    check_positive("a", a)?;
    check_positive("i", i)
}

/// Tells you how stiff one beam is, in the axes of the beam. Use it when you want the
/// stiffness of a single beam of known length and material.
///
/// The local stiffness matrix of a plane frame element.
///
/// With `p = EA/l`, `q = 12EI/l^3`, `g = 6EI/l^2`, `h = 4EI/l`, `h2 = 2EI/l`:
///
/// ```text
/// [[ p,  0,  0, -p,  0,  0],
///  [ 0,  q,  g,  0, -q,  g],
///  [ 0,  g,  h,  0, -g, h2],
///  [-p,  0,  0,  p,  0,  0],
///  [ 0, -q, -g,  0,  q, -g],
///  [ 0,  g, h2,  0, -g,  h]]
/// ```
///
/// Input rules (in this order): `e`, `a`, `i` and `l` finite and greater than 0.
///
/// # Usage
///
/// Use for a frame element in local axes; use `frame_global_stiffness` for global axes.
/// `e`, `a`, `i`, `l` are positive, in one consistent unit set (kN/m², m², m⁴, m).
/// In `f32` a very short, stiff element can overflow; use `f64` for extreme sizes.
/// Do not mix mm section values with m lengths.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`e`, `a`, `i`, `l`) for a value not finite and positive.
/// [`Error::NoValue`] when an entry is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame_local_stiffness;
/// let k = frame_local_stiffness(2.0e8_f64, 0.004, 8.0e-5, 4.0).unwrap();
/// assert!((k[0][0] - 200_000.0).abs() < 1e-9); // EA / l
/// assert!((k[1][1] - 3_000.0).abs() < 1e-9); // 12 EI / l^3
/// ```
///
/// # How it fits
///
/// Use [`frame_global_stiffness`] when the beam is not along the
/// X axis, and [`released_local_stiffness`](crate::released_local_stiffness) when an end has a
/// hinge. [`frame_solve`](crate::frame_solve) builds these tables for you. The method is the
/// [Euler–Bernoulli beam
/// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory).
///
/// # See also
///
/// - [`frame_global_stiffness`]: same element, global axes.
/// - [`released_local_stiffness`](crate::released_local_stiffness): with end hinges.
///
/// # References
/// - Method: docs/methods/element.md, section frame_local_stiffness.
/// - Kind: derived.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn frame_local_stiffness<T: Float>(e: T, a: T, i: T, l: T) -> Result<[[T; 6]; 6], Error> {
    check_section(e, a, i)?;
    check_positive("l", l)?;
    let k = local_matrix(parts(e, a, i, l));
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

/// Tells you how stiff one beam is, when it lies at any angle in the structure. You give the
/// two end points of the beam.
///
/// The stiffness matrix of a plane frame element in global axes, `T^T k T`.
///
/// `start` and `end` are the coordinates of the end nodes; `c` and `s` are the direction
/// cosines of the local axis `x`. The 3x3 blocks, with the names of the module doc:
///
/// ```text
/// start-start [[xx, xy, -sg], [xy, yy, cg], [-sg, cg, h]]
/// start-end   [[-xx, -xy, -sg], [-xy, -yy, cg], [sg, -cg, h2]]
/// end-end     [[xx, xy, sg], [xy, yy, -cg], [sg, -cg, h]]
/// ```
///
/// and end-start is the transpose of start-end.
///
/// Input rules (in this order): `e`, `a` and `i` finite and greater than 0; `start` and
/// `end` finite; `end` differs from `start`.
///
/// # Usage
///
/// Use to assemble a frame; use `frame_local_stiffness` for local axes.
/// `e`, `a`, `i` are positive; `start`, `end` are different finite points `[x, y]`,
/// all in one consistent unit set (kN, m). It takes points, not a length.
/// In `f32`, end points very close together can give `NoValue`; use `f64` then.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `e`, `a`, `i` not finite and positive, a nonfinite `start` or
/// `end`, or `end` equal to `start`. [`Error::NoValue`] when an entry is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame_global_stiffness;
/// // A vertical member: the axial stiffness is in the y direction.
/// let k = frame_global_stiffness(2.0e8_f64, 0.004, 8.0e-5, [0.0, 0.0], [0.0, 4.0]).unwrap();
/// assert!((k[1][1] - 200_000.0).abs() < 1e-9);
/// assert!((k[0][0] - 3_000.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// It is the global version of [`frame_local_stiffness`]. For a
/// truss bar use [`truss_global_stiffness`]. The method is the
/// [rotation matrix](https://en.wikipedia.org/wiki/Rotation_matrix).
///
/// # See also
///
/// - [`frame_local_stiffness`]: local axes, from a length.
/// - [`truss_global_stiffness`]: pinned bar, no bending.
///
/// # References
/// - Method: docs/methods/element.md, section frame_global_stiffness.
/// - Kind: derived.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn frame_global_stiffness<T: Float>(
    e: T,
    a: T,
    i: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[[T; 6]; 6], Error> {
    check_section(e, a, i)?;
    let (c, s, l) = direction(start, end)?;
    let [p, q, g, h, h2] = parts(e, a, i, l);
    let (cc, ss, cs) = (c * c, s * s, c * s);
    let xx = cc * p + ss * q;
    let xy = cs * (p - q);
    let yy = ss * p + cc * q;
    let (sg, cg) = (s * g, c * g);
    let k = [
        [xx, xy, -sg, -xx, -xy, -sg],
        [xy, yy, cg, -xy, -yy, cg],
        [-sg, cg, h, sg, -cg, h2],
        [-xx, -xy, sg, xx, xy, sg],
        [-xy, -yy, -cg, xy, yy, -cg],
        [-sg, cg, h2, sg, -cg, h],
    ];
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

/// Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or
/// pushes along its length.
///
/// The stiffness matrix of a truss bar in global axes (`[u1, v1, u2, v2]`).
///
/// With `p = EA/l`: `[[cc, cs, -cc, -cs], [cs, ss, -cs, -ss], [-cc, -cs, cc, cs], [-cs,
/// -ss, cs, ss]]` times `p`, each entry computed as `p * (c * c)`, `p * (c * s)` or
/// `p * (s * s)`.
///
/// Input rules (in this order): `e` and `a` finite and greater than 0; `start` and `end`
/// finite; `end` differs from `start`.
///
/// # Usage
///
/// Use for a pinned axial bar; use `frame_global_stiffness` when the member bends.
/// `e`, `a` are positive; `start`, `end` are different finite points `[x, y]`,
/// all in one consistent unit set (kN, m). The order is `[u1, v1, u2, v2]`.
/// `f32` and `f64` work; do not mix mm² areas with m coordinates.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `e` or `a` not finite and positive, a nonfinite `start` or
/// `end`, or `end` equal to `start`. [`Error::NoValue`] when an entry is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::truss_global_stiffness;
/// // A 3-4-5 bar: c = 0.6, s = 0.8, EA / l = 40000 kN/m.
/// let k = truss_global_stiffness(2.0e8_f64, 0.001, [0.0, 0.0], [3.0, 4.0]).unwrap();
/// assert!((k[0][0] - 14_400.0).abs() < 1e-9 && (k[0][1] - 19_200.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// [`truss_solve`](crate::truss_solve) builds this table for each bar. For a beam that bends,
/// use [`frame_global_stiffness`]. The method is the [direction
/// cosines](https://en.wikipedia.org/wiki/Direction_cosine).
///
/// # See also
///
/// - [`frame_global_stiffness`]: adds bending.
/// - [`truss_solve`](crate::truss_solve): solves a whole truss.
///
/// # References
/// - Method: docs/methods/element.md, section truss_global_stiffness.
/// - Kind: derived.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn truss_global_stiffness<T: Float>(
    e: T,
    a: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[[T; 4]; 4], Error> {
    check_positive("e", e)?;
    check_positive("a", a)?;
    let (c, s, l) = direction(start, end)?;
    let p = e * (a / l);
    let (xx, xy, yy) = (p * (c * c), p * (c * s), p * (s * s));
    let k = [
        [xx, xy, -xx, -xy],
        [xy, yy, -xy, -yy],
        [-xx, -xy, xx, xy],
        [-xy, -yy, xy, yy],
    ];
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

/// The consistent local geometric stiffness; `n` is positive in tension.
/// On `(v1, theta1, v2, theta2)`, use `n/(30 l)` times
/// `[[36,3l,-36,3l],[3l,4l²,-3l,-l²],[-36,-3l,36,-3l],[3l,-l²,-3l,4l²]]`.
/// Axial entries are zero. Divide by `l` once; use `l * (n / 30)` for length terms.
/// # Usage
///
/// Supply axial tension `n` and member length `l` in consistent units.
/// The matrix uses local end degrees of freedom `[u1, v1, theta1, u2, v2, theta2]`.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `n`, then nonfinite or nonpositive `l`;
/// [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_frame::element::frame_local_geometric_stiffness;
/// assert!(frame_local_geometric_stiffness(30.0_f64, 2.0).is_ok());
/// ```
///
/// # See also
///
/// - [`frame_global_geometric_stiffness`]: related member calculations.
///
/// # References
/// - Method: docs/methods/element.md, section frame_local_geometric_stiffness.
/// - Kind: derived.
pub fn frame_local_geometric_stiffness<T: Float>(n: T, l: T) -> Result<[[T; 6]; 6], Error> {
    crate::error::check_finite("n", &[n])?;
    check_positive("l", l)?;
    let base = n / T::from_f64(30.0);
    let q = T::from_f64(36.0) * (base / l);
    let g = T::from_f64(3.0) * base;
    let h2 = -(l * base);
    let h = -T::from_f64(4.0) * h2;
    let k = local_matrix([T::ZERO, q, g, h, h2]);
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}
/// The global consistent geometric stiffness, `T^T kg T`; tension `n` positive.
/// End points follow [`frame_global_stiffness`].
/// # Usage
///
/// Supply axial tension `n` and global end coordinates in consistent units.
/// The returned matrix uses global translations and counterclockwise rotations.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite `n`, `start`, `end`, then coincident points;
/// [`Error::NoValue`] for a nonfinite result or unrepresentable length.
/// # Examples
/// ```
/// use ricemath_frame::element::frame_global_geometric_stiffness;
/// assert!(frame_global_geometric_stiffness(30.0_f64, [0.0, 0.0], [0.0, 2.0]).is_ok());
/// ```
///
/// # See also
///
/// - [`frame_local_geometric_stiffness`]: related member calculations.
///
/// # References
/// - Method: docs/methods/element.md, section frame_global_geometric_stiffness.
/// - Kind: derived.
pub fn frame_global_geometric_stiffness<T: Float>(
    n: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[[T; 6]; 6], Error> {
    crate::error::check_finite("n", &[n])?;
    let (c, s, l) = direction(start, end)?;
    values([c, s, l])?;
    let local = frame_local_geometric_stiffness(n, l)?;
    let (q, g, h, h2) = (local[1][1], local[1][2], local[2][2], local[2][5]);
    let (xx, xy, yy) = (s * s * q, -(c * s * q), c * c * q);
    let (sg, cg) = (s * g, c * g);
    let k = [
        [xx, xy, -sg, -xx, -xy, -sg],
        [xy, yy, cg, -xy, -yy, cg],
        [-sg, cg, h, sg, -cg, h2],
        [-xx, -xy, sg, xx, xy, sg],
        [-xy, -yy, -cg, xy, yy, -cg],
        [-sg, cg, h2, sg, -cg, h],
    ];
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::element", plain = frame_local_stiffness, u = frame_local_stiffness_u, propagate = frame_local_stiffness_propagate,
    inputs = [e, a, i, l], n = 4, m = 36,
    limits = |_: &[f64; 4]| [Limit::POSITIVE; 4], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "200.0_f64, 0.01_f64, 0.0002_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::element", plain = frame_local_geometric_stiffness, u = frame_local_geometric_stiffness_u, propagate = frame_local_geometric_stiffness_propagate,
    inputs = [n, l], n = 2, m = 36,
    limits = |_: &[f64; 2]| [Limit::NONE, Limit::POSITIVE], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "-10.0_f64, 4.0_f64", eargs = "",
    peek = "u[1][1].unwrap().value.to_bits() == plain[1][1].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn frame_global_stiffness_flat<D: Float>(v: [D; 7]) -> Result<[[D; 6]; 6], Error> {
    let [e, a, i, s0, s1, t0, t1] = v;
    frame_global_stiffness(e, a, i, [s0, s1], [t0, t1])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::element", plain = frame_global_stiffness, call = frame_global_stiffness_flat, u = frame_global_stiffness_u, propagate = frame_global_stiffness_propagate,
    inputs = [e, a, i, s0, s1, t0, t1], n = 7, m = 36,
    limits = |&[_e, _a, _i, _s0, _s1, _t0, _t1]: &[f64; 7]| [Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "200.0_f64, 0.01_f64, 0.0002_f64, [0.0_f64, 0.0_f64], [3.0_f64, 4.0_f64]", args = "200.0_f64, 0.01_f64, 0.0002_f64, 0.0_f64, 0.0_f64, 3.0_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn truss_global_stiffness_flat<D: Float>(v: [D; 6]) -> Result<[[D; 4]; 4], Error> {
    let [e, a, s0, s1, t0, t1] = v;
    truss_global_stiffness(e, a, [s0, s1], [t0, t1])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::element", plain = truss_global_stiffness, call = truss_global_stiffness_flat, u = truss_global_stiffness_u, propagate = truss_global_stiffness_propagate,
    inputs = [e, a, s0, s1, t0, t1], n = 6, m = 16,
    limits = |&[_e, _a, _s0, _s1, _t0, _t1]: &[f64; 6]| [Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 4]; 4], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "200.0_f64, 0.01_f64, [0.0_f64, 0.0_f64], [3.0_f64, 4.0_f64]", args = "200.0_f64, 0.01_f64, 0.0_f64, 0.0_f64, 3.0_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn frame_global_geometric_stiffness_flat<D: Float>(v: [D; 5]) -> Result<[[D; 6]; 6], Error> {
    let [n, s0, s1, t0, t1] = v;
    frame_global_geometric_stiffness(n, [s0, s1], [t0, t1])
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::element", plain = frame_global_geometric_stiffness, call = frame_global_geometric_stiffness_flat, u = frame_global_geometric_stiffness_u, propagate = frame_global_geometric_stiffness_propagate,
    inputs = [n, s0, s1, t0, t1], n = 5, m = 36,
    limits = |&[_n, _s0, _s1, _t0, _t1]: &[f64; 5]| [Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 6]; 6], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(-10.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", pargs = "-10.0_f64, [0.0_f64, 0.0_f64], [3.0_f64, 4.0_f64]", args = "-10.0_f64, 0.0_f64, 0.0_f64, 3.0_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

#[cfg(test)]
mod tests {
    use super::{direction, frame_global_stiffness, frame_local_stiffness, truss_global_stiffness};
    use crate::error::Error;

    #[test]
    fn direction_checks_the_points() {
        assert_eq!(direction([0.0_f64, 0.0], [3.0, 4.0]), Ok((0.6, 0.8, 5.0)));
        assert!(matches!(
            direction([f64::NAN, 0.0], [1.0, 0.0]),
            Err(Error::InvalidInput { name: "start", .. })
        ));
        assert!(matches!(
            direction([0.0_f32, 0.0], [f32::INFINITY, 0.0]),
            Err(Error::InvalidInput { name: "end", .. })
        ));
        assert!(matches!(
            direction([1.0_f64, 1.0], [1.0, 1.0]),
            Err(Error::InvalidInput { name: "end", .. })
        ));
    }

    #[test]
    fn overflow_is_no_value() {
        assert!(matches!(
            frame_local_stiffness(1e300_f64, 1.0, 1.0, 1e-10),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            frame_global_stiffness(1e38_f32, 1e10, 1.0, [0.0, 0.0], [1e-10, 0.0]),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            truss_global_stiffness(1e300_f64, 1e10, [0.0, 0.0], [1e-10, 0.0]),
            Err(Error::NoValue { .. })
        ));
    }
}
