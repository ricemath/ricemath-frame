//! Member end releases (hinges): the condensed local stiffness and fixed-end forces.
//!
//! Status: implemented. Row `RELEASES` provides this module and its test file
//! `tests/release.rs`, with `status: implemented` in `spec/release.yaml`.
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

/// The local stiffness with released end rotations removed by static condensation.
///
/// Each released rotation `r` gives `k[x][y] = c[x][y] - c[x][r] *
/// (c[r][y] / c[r][r])` from a copy `c`, then row and column `r` become zero.
/// For both ends, the start rotation is removed first.
/// Input rules: `e`, `a`, `i`, `l` must be finite and positive, checked in that order.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. [`Error::NoValue`]
/// means a result entry is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Release, release::released_local_stiffness};
/// let k = released_local_stiffness(8.0_f64, 2.0, 1.0, 2.0, Release::Start).unwrap();
/// assert!((k[1][1] - 3.0).abs() < 1e-14);
/// assert_eq!(k[2][2].to_bits(), 0);
/// ```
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

/// Condenses from copied pivot entries; every other entry still holds its original value.
fn condense<T: Float>(k: &mut [[T; 6]; 6], pivot: [T; 6], column: [T; 6], diagonal: T, r: usize) {
    for (x, (row, cxr)) in k.iter_mut().zip(column).enumerate() {
        for (y, (entry, cry)) in row.iter_mut().zip(pivot).enumerate() {
            let value = *entry - cxr * (cry / diagonal);
            *entry = if x == r || y == r { T::ZERO } else { value };
        }
    }
}

/// The fixed-end forces with zero moment at each released end.
///
/// Each step subtracts `ratio[j] * f[r]` from `f[j]`, then zeros `f[r]`.
/// The ratios are the closed vectors in the module doc. Both ends are condensed
/// in order: start, then end using the ratios for the remaining rotation.
/// Input rules: `l` must be finite and positive; then every `fef` entry must be finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `l` or `fef`, in that order. [`Error::NoValue`]
/// means a result entry is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Release, release::released_fixed_end};
/// let f = released_fixed_end(2.0_f64, [0.0, 0.0, 4.0, 0.0, 0.0, 0.0], Release::Start).unwrap();
/// assert_eq!(f, [0.0, -3.0, 0.0, 0.0, 3.0, -2.0]); // Exact binary values.
/// ```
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
