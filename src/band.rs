//! Banded storage and a banded LDL^T solver for symmetric positive definite systems.
//!
//! Half-bandwidth `bw`: `A[i][j] = 0` when `|i - j| > bw`. Row `i` of the lower triangle holds
//! `bw + 1` values; `A[i][i - d]` is at index `i * (bw + 1) + d` (`d = 0` is the diagonal).
//! Textbook banded LDL^T, no pivoting, pivot test of [`crate::linalg::ldlt_solve`].
//! No citation locator is given: no source text was read.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::linalg::PIVOT_ULPS;

pub(crate) fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

pub(crate) fn set<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

/// Checks that the first `n * n` values of `a` are finite.
fn check_matrix<T: Float>(a: &[T], n: usize) -> Result<(), Error> {
    if a.iter().take(n.saturating_mul(n)).all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("a", "must be finite"))
    }
}

/// The half-bandwidth of the symmetric `n x n` row-major matrix `a` (0 for a diagonal one).
///
/// # Usage
/// Choose `bw` for [`band_from_dense`]. Units: none (a count).
/// # Errors
/// [`Error::InvalidInput`] `a` when `a.len() < n * n`.
/// # Examples
/// ```
/// use ricemath_frame::band::half_bandwidth;
/// let a = [2.0_f64, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0];
/// assert_eq!(half_bandwidth(&a, 3), Ok(1));
/// ```
/// # See also
/// - [`band_from_dense`]: copies into band storage.
///
/// # References
/// - Method: `docs/methods/band.md`, section `half_bandwidth`.
/// - Kind: definition.
pub fn half_bandwidth<T: Float>(a: &[T], n: usize) -> Result<usize, Error> {
    if a.len() < n.saturating_mul(n) {
        return Err(invalid("a", "must hold at least n * n values"));
    }
    check_matrix(a, n)?;
    let mut bw = 0;
    for i in 0..n {
        for j in 0..i {
            if get(a, i * n + j) != T::ZERO {
                bw = bw.max(i - j);
            }
        }
    }
    Ok(bw)
}

/// Copies the lower band of the dense matrix `a` (`n x n`) into `band` (`n * (bw + 1)` values).
///
/// # Usage
/// Use before [`band_ldlt_solve`]. Units: those of `a`.
/// # Errors
/// [`Error::InvalidInput`] `a` when `a.len() < n * n`; `band` when `band.len() < n * (bw + 1)`.
/// # Examples
/// ```
/// use ricemath_frame::band::band_from_dense;
/// let a = [2.0_f64, -1.0, -1.0, 2.0];
/// let mut band = [0.0_f64; 4];
/// band_from_dense(&a, 2, 1, &mut band).unwrap();
/// assert_eq!(band, [2.0, 0.0, 2.0, -1.0]);
/// ```
/// # See also
/// - [`half_bandwidth`]: finds `bw`.
///
/// # References
/// - Method: `docs/methods/band.md`, section `band_from_dense`.
/// - Kind: definition.
pub fn band_from_dense<T: Float>(
    a: &[T],
    n: usize,
    bw: usize,
    band: &mut [T],
) -> Result<(), Error> {
    if a.len() < n.saturating_mul(n) {
        return Err(invalid("a", "must hold at least n * n values"));
    }
    check_matrix(a, n)?;
    if band.len() < n.saturating_mul(bw.saturating_add(1)) {
        return Err(invalid("band", "must hold at least n * (bw + 1) values"));
    }
    for i in 0..n {
        for d in 0..=bw {
            let v = if d <= i {
                get(a, i * n + i - d)
            } else {
                T::ZERO
            };
            set(band, i * (bw + 1) + d, v);
        }
    }
    Ok(())
}

/// Solves `A x = b` for a symmetric positive definite banded `A` (`n = b.len()`). On return `b`
/// holds `x` and `band` holds the factors.
///
/// # Usage
/// Units must make `A x = b` consistent. Pivot limit: `PIVOT_ULPS * eps * A[j][j]`.
/// # Errors
/// [`Error::InvalidInput`] `band` when `band.len() < n * (bw + 1)`; [`Error::Unstable`] with
/// `dof = j` when pivot `j` fails.
/// # Examples
/// ```
/// use ricemath_frame::band::band_ldlt_solve;
/// let mut band = [2.0_f64, 0.0, 2.0, -1.0];
/// let mut b = [1.0_f64, 1.0];
/// band_ldlt_solve(&mut band, 1, &mut b).unwrap();
/// assert!((b[0] - 1.0).abs() < 1e-15 && (b[1] - 1.0).abs() < 1e-15);
/// ```
/// # See also
/// - [`crate::linalg::ldlt_solve`]: the dense solver.
///
/// # References
/// - Method: `docs/methods/band.md`, section `band_ldlt_solve`.
/// - Kind: derived.
pub fn band_ldlt_solve<T: Float>(band: &mut [T], bw: usize, b: &mut [T]) -> Result<(), Error> {
    let n = b.len();
    let w = bw.saturating_add(1);
    if band.len() < n.saturating_mul(w) {
        return Err(invalid("band", "must hold at least n * (bw + 1) values"));
    }
    crate::linalg::check_rhs(b)?;
    let limit = T::from_f64(PIVOT_ULPS) * T::EPSILON;
    for i in 0..n {
        let first = i.saturating_sub(bw);
        let original = get(band, i * w);
        for j in first..i {
            let mut s = get(band, i * w + (i - j));
            for k in j.saturating_sub(bw).max(first)..j {
                let (lik, ljk) = (get(band, i * w + (i - k)), get(band, j * w + (j - k)));
                s = s - lik * ljk * get(band, k * w);
            }
            set(band, i * w + (i - j), s / get(band, j * w));
        }
        let mut d = original;
        for k in first..i {
            let l = get(band, i * w + (i - k));
            d = d - l * l * get(band, k * w);
        }
        // NaN fails the test too.
        let pivot_ok = d > limit * original;
        if !pivot_ok {
            return Err(Error::Unstable { dof: i });
        }
        set(band, i * w, d);
    }
    for i in 0..n {
        let mut s = get(b, i);
        for k in i.saturating_sub(bw)..i {
            s = s - get(band, i * w + (i - k)) * get(b, k);
        }
        set(b, i, s);
    }
    for i in (0..n).rev() {
        let mut s = get(b, i) / get(band, i * w);
        for k in i + 1..(i + w).min(n) {
            s = s - get(band, k * w + (k - i)) * get(b, k);
        }
        set(b, i, s);
    }
    crate::linalg::check_solution(b)
}

#[rustfmt::skip]
#[path = "generated/band.rs"]
mod forms;
pub use forms::*;
