//! Element stiffness matrices: the plane frame element and the truss bar.
//!
//! Status: implemented (seed). This module is the model for the function rows: the input
//! checks, the method in a stated order of operations, the docs and the tests
//! (`tests/element.rs`).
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
/// # Errors
///
/// [`Error::InvalidInput`] with the name `e`, `a`, `i` or `l`; [`Error::NoValue`] when an
/// entry is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::element::frame_local_stiffness;
/// let k = frame_local_stiffness(2.0e8_f64, 0.004, 8.0e-5, 4.0).unwrap();
/// assert!((k[0][0] - 200_000.0).abs() < 1e-9); // EA / l
/// assert!((k[1][1] - 3_000.0).abs() < 1e-9); // 12 EI / l^3
/// ```
pub fn frame_local_stiffness<T: Float>(e: T, a: T, i: T, l: T) -> Result<[[T; 6]; 6], Error> {
    check_section(e, a, i)?;
    check_positive("l", l)?;
    let k = local_matrix(parts(e, a, i, l));
    for row in &k {
        values(*row)?;
    }
    Ok(k)
}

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
/// # Errors
///
/// [`Error::InvalidInput`] with the name `e`, `a`, `i`, `start` or `end`; [`Error::NoValue`]
/// when an entry is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::element::frame_global_stiffness;
/// // A vertical member: the axial stiffness is in the y direction.
/// let k = frame_global_stiffness(2.0e8_f64, 0.004, 8.0e-5, [0.0, 0.0], [0.0, 4.0]).unwrap();
/// assert!((k[1][1] - 200_000.0).abs() < 1e-9);
/// assert!((k[0][0] - 3_000.0).abs() < 1e-9);
/// ```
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

/// The stiffness matrix of a truss bar in global axes (`[u1, v1, u2, v2]`).
///
/// With `p = EA/l`: `[[cc, cs, -cc, -cs], [cs, ss, -cs, -ss], [-cc, -cs, cc, cs], [-cs,
/// -ss, cs, ss]]` times `p`, each entry computed as `p * (c * c)`, `p * (c * s)` or
/// `p * (s * s)`.
///
/// Input rules (in this order): `e` and `a` finite and greater than 0; `start` and `end`
/// finite; `end` differs from `start`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `e`, `a`, `start` or `end`; [`Error::NoValue`] when
/// an entry is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::element::truss_global_stiffness;
/// // A 3-4-5 bar: c = 0.6, s = 0.8, EA / l = 1000.
/// let k = truss_global_stiffness(1000.0_f64, 5.0, [0.0, 0.0], [3.0, 4.0]).unwrap();
/// assert!((k[0][0] - 360.0).abs() < 1e-12 && (k[0][1] - 480.0).abs() < 1e-12);
/// ```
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

/// The consistent local geometric stiffness; axial force `n` is positive in tension.
///
/// On `(v1, theta1, v2, theta2)`, use `n/(30 l)` times
/// `[[36,3l,-36,3l],[3l,4l²,-3l,-l²],[-36,-3l,36,-3l],[3l,-l²,-3l,4l²]]`.
/// Axial rows and columns are zero. Divide by `l` once; compute the quadratic
/// length terms as `l * (n / 30)` to avoid forming `l²`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `n`, or nonfinite or nonpositive `l`,
/// checked in that order; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_frame::element::frame_local_geometric_stiffness;
/// let k = frame_local_geometric_stiffness(30.0_f64, 2.0).unwrap();
/// assert!((k[1][1] - 18.0).abs() < 1e-12);
/// ```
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

/// The consistent geometric stiffness in global axes, `T^T kg T`.
///
/// `n` is positive in tension. End points follow [`frame_global_stiffness`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `n`, nonfinite `start` or `end`, or
/// coincident end points, checked in that order; [`Error::NoValue`] for a
/// nonfinite result (including an unrepresentable length).
///
/// # Examples
///
/// ```
/// use ricemath_frame::element::frame_global_geometric_stiffness;
/// let k = frame_global_geometric_stiffness(30.0_f64, [0.0, 0.0], [0.0, 2.0]).unwrap();
/// assert!((k[0][0] - 18.0).abs() < 1e-12);
/// ```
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
