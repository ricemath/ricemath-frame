//! Batch functions: slices in, slices out, for the fixed-end force functions.
//!
//! Each `<name>_batch` takes one slice for each argument of the scalar function and writes one
//! [`Lane`] for each element. Lane `i` has the bits, or the error, of the scalar function called
//! with element `i` of each slice. The functions allocate nothing and work in chunks of at most
//! 64 lanes. They were chosen because their work is a fixed sequence of arithmetic; the solvers
//! (a search over a matrix, not a fixed sequence), the section functions (a branch on the
//! position) and the stiffness matrices (mostly one-time set-up) gain little.
//!
//! With `simd`, ARM64 uses NEON. With `std`, supported x86-64 processors use AVX2.
//! Other builds use scalar lanes.

use core::fmt;

use crate::fixed_end::{fef_couple, fef_point, fef_uniform};
use crate::float::Float;

mod kernel;

use kernel::{LANES, run2, run3};
pub use kernel::{Lane, batch_kernel};

/// The error of a batch function: the slice lengths are wrong. The output is not changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice and the output slice do not have the same length.
    LengthMismatch {
        /// The length of the output slice.
        expected: usize,
        /// The length of the input slice that differs.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, got } => {
                write!(f, "length mismatch: expected {expected}, got {got}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

fn same(expected: usize, got: usize) -> Result<(), BatchError> {
    if expected == got {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, got })
    }
}

/// Does the work of `fef_uniform` for many members in one call. Each result has the same bits
/// as the single call.
///
/// [`fef_uniform`] for many members.
///
/// # Usage
///
/// Supply one load and length per member, with one output lane per member.
/// Each lane uses the units and sign convention of [`fef_uniform`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `w` or `l` is not as long as `out`; nothing is written.
/// Each lane holds the error of [`fef_uniform`] for its inputs.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{fef_uniform, fef_uniform_batch};
/// let (w, l) = ([-10.0_f64, -5.0], [4.0, 6.0]);
/// let mut out = [Ok([0.0; 6]); 2];
/// fef_uniform_batch(&w, &l, &mut out).unwrap();
/// assert_eq!(out[1], fef_uniform(-5.0, 6.0));
/// ```
///
/// # How it fits
///
/// Use it when you have many members with an even load. For one member call
/// [`fef_uniform`]. The other batch functions are
/// [`fef_point_batch`] and
/// [`fef_couple_batch`]. The method is the [single instruction,
/// multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
///
/// [`fef_uniform`], [`fef_point_batch`], [`batch_kernel`].
///
/// # References
/// - Same method as `fef_uniform`.
pub fn fef_uniform_batch<T: Float>(
    w: &[T],
    l: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError> {
    same(out.len(), w.len())?;
    same(out.len(), l.len())?;
    for ((o, w), l) in out
        .chunks_mut(LANES)
        .zip(w.chunks(LANES))
        .zip(l.chunks(LANES))
    {
        run2(w, l, o, fef_uniform::<T>);
    }
    Ok(())
}

/// Does the work of `fef_point` for many members in one call. Each result has the same bits
/// as the single call.
///
/// [`fef_point`] for many members.
///
/// # Usage
///
/// Supply one load, start distance and length per member, with one output lane per member.
/// Each lane uses the units and sign convention of [`fef_point`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `p`, `a` or `l` is not as long as `out`; nothing is
/// written. Each lane holds the error of [`fef_point`] for its inputs.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{fef_point, fef_point_batch};
/// let mut out = [Ok([0.0; 6]); 1];
/// fef_point_batch(&[-12.0_f64], &[1.0], &[4.0], &mut out).unwrap();
/// assert_eq!(out[0], fef_point(-12.0, 1.0, 4.0));
/// ```
///
/// # How it fits
///
/// For one member call [`fef_point`]. The other batch functions are
/// [`fef_uniform_batch`] and
/// [`fef_couple_batch`].
///
/// # See also
///
/// [`fef_point`], [`fef_couple_batch`], [`batch_kernel`].
///
/// # References
/// - Same method as `fef_point`.
pub fn fef_point_batch<T: Float>(
    p: &[T],
    a: &[T],
    l: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError> {
    same(out.len(), p.len())?;
    same(out.len(), a.len())?;
    same(out.len(), l.len())?;
    let it = out.chunks_mut(LANES).zip(p.chunks(LANES));
    for ((o, p), (a, l)) in it.zip(a.chunks(LANES).zip(l.chunks(LANES))) {
        run3(p, a, l, o, fef_point::<T>, 1);
    }
    Ok(())
}

/// Does the work of `fef_couple` for many members in one call. Each result has the same bits
/// as the single call.
///
/// [`fef_couple`] for many members.
///
/// # Usage
///
/// Supply one couple, start distance and length per member, with one output lane per member.
/// Each lane uses the units and sign convention of [`fef_couple`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `m`, `a` or `l` is not as long as `out`; nothing is
/// written. Each lane holds the error of [`fef_couple`] for its inputs.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{fef_couple, fef_couple_batch};
/// let mut out = [Ok([0.0; 6]); 1];
/// fef_couple_batch(&[10.0_f64], &[1.0], &[4.0], &mut out).unwrap();
/// assert_eq!(out[0], fef_couple(10.0, 1.0, 4.0));
/// ```
///
/// # How it fits
///
/// For one member call [`fef_couple`]. The other batch functions are
/// [`fef_uniform_batch`] and
/// [`fef_point_batch`].
///
/// # See also
///
/// [`fef_couple`], [`fef_point_batch`], [`batch_kernel`].
///
/// # References
/// - Same method as `fef_couple`.
pub fn fef_couple_batch<T: Float>(
    m: &[T],
    a: &[T],
    l: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError> {
    same(out.len(), m.len())?;
    same(out.len(), a.len())?;
    same(out.len(), l.len())?;
    let it = out.chunks_mut(LANES).zip(m.chunks(LANES));
    for ((o, m), (a, l)) in it.zip(a.chunks(LANES).zip(l.chunks(LANES))) {
        run3(m, a, l, o, fef_couple::<T>, 2);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
