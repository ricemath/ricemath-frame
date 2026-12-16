//! Banded storage and a banded LDL^T solver for symmetric positive definite systems.
//!
//! A symmetric `n x n` matrix with half-bandwidth `bw` (`A[i][j] = 0` when `|i - j| > bw`) is
//! stored by rows of the lower triangle: row `i` holds `bw + 1` values, and the value `A[i][i - d]`
//! is at index `i * (bw + 1) + d` for `d = 0..=bw` (`d = 0` is the diagonal). A value with
//! `i - d < 0` is not used. The storage needs `n * (bw + 1)` values.
//!
//! The method is the textbook banded LDL^T factorisation without pivoting, with the same pivot
//! test as [`crate::linalg::ldlt_solve`]. The work is about `n * bw^2` operations, not `n^3`.
//! No citation locator is given: no source text was read for this module.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::linalg::PIVOT_ULPS;

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

fn set<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

/// The half-bandwidth of the symmetric `n x n` row-major matrix `a`: the largest `i - j` with
/// `a[i][j] != 0` and `j <= i` (0 for a diagonal matrix).
///
/// # Usage
///
/// Use it to choose `bw` for [`band_from_dense`]. Units: none (a count of diagonals).
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` when `a.len() < n * n`.
///
/// # Examples
///
/// ```
/// use ricemath_frame::band::half_bandwidth;
/// let a = [2.0_f64, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0];
/// assert_eq!(half_bandwidth(&a, 3), Ok(1));
/// ```
///
/// # See also
///
/// - [`band_from_dense`]: copies a dense matrix into band storage.
pub fn half_bandwidth<T: Float>(a: &[T], n: usize) -> Result<usize, Error> {
    if a.len() < n * n {
        return Err(invalid("a", "must hold at least n * n values"));
    }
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

/// Copies the lower band of the dense row-major matrix `a` (`n x n`) into `band`
/// (`n * (bw + 1)` values, layout in the module doc). Values outside the band are not copied.
///
/// # Usage
///
/// Use before [`band_ldlt_solve`]. `a` is not changed. Units: those of `a`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` when `a.len() < n * n`; `band` when `band.len() < n * (bw + 1)`.
///
/// # Examples
///
/// ```
/// use ricemath_frame::band::band_from_dense;
/// let a = [2.0_f64, -1.0, -1.0, 2.0];
/// let mut band = [0.0_f64; 4];
/// band_from_dense(&a, 2, 1, &mut band).unwrap();
/// assert_eq!(band, [2.0, 0.0, 2.0, -1.0]);
/// ```
///
/// # See also
///
/// - [`half_bandwidth`]: finds `bw`.
pub fn band_from_dense<T: Float>(
    a: &[T],
    n: usize,
    bw: usize,
    band: &mut [T],
) -> Result<(), Error> {
    if a.len() < n * n {
        return Err(invalid("a", "must hold at least n * n values"));
    }
    if band.len() < n * (bw + 1) {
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

/// Solves `A x = b` for a symmetric positive definite banded `A` in band storage
/// (`n = b.len()`, half-bandwidth `bw`). On return `b` holds `x` and `band` holds the factors
/// (`L` below the diagonal with a unit diagonal that is not stored, `D` on the diagonal).
///
/// # Usage
///
/// Use for a large system whose half-bandwidth is small, for example a chain of members with
/// the nodes numbered along the chain. Both slices are overwritten. Units must make `A x = b`
/// consistent. The pivot limit is `PIVOT_ULPS * eps * A[j][j]`, as in the dense solver.
///
/// # Errors
///
/// [`Error::InvalidInput`] `band` when `band.len() < n * (bw + 1)`. [`Error::Unstable`] with
/// `dof = j` when pivot `j` fails the test (the matrix is not positive definite at `j`).
///
/// # Examples
///
/// ```
/// use ricemath_frame::band::band_ldlt_solve;
/// // A = [[2, -1], [-1, 2]], b = [1, 1], x = [1, 1].
/// let mut band = [2.0_f64, 0.0, 2.0, -1.0];
/// let mut b = [1.0_f64, 1.0];
/// band_ldlt_solve(&mut band, 1, &mut b).unwrap();
/// assert!((b[0] - 1.0).abs() < 1e-15 && (b[1] - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`crate::linalg::ldlt_solve`]: the dense solver.
/// - [`band_from_dense`]: builds the band storage.
pub fn band_ldlt_solve<T: Float>(band: &mut [T], bw: usize, b: &mut [T]) -> Result<(), Error> {
    let n = b.len();
    let w = bw + 1;
    if band.len() < n * w {
        return Err(invalid("band", "must hold at least n * (bw + 1) values"));
    }
    let limit = T::from_f64(PIVOT_ULPS) * T::EPSILON;
    for i in 0..n {
        let first = i.saturating_sub(bw);
        let original = get(band, i * w);
        for j in first..i {
            let jfirst = j.saturating_sub(bw).max(first);
            let mut s = get(band, i * w + (i - j));
            for k in jfirst..j {
                let lik = get(band, i * w + (i - k));
                let ljk = get(band, j * w + (j - k));
                s = s - lik * ljk * get(band, k * w);
            }
            set(band, i * w + (i - j), s / get(band, j * w));
        }
        let mut d = get(band, i * w);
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
    Ok(())
}
