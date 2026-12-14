//! Batch fixed-end forces with scalar bits and independent errors for each lane.
//! All slices must have the length of the first input. Empty batches are valid.

use core::fmt;

use crate::{Error, Float, fef_point, fef_uniform};

mod kernel;

/// A slice length mismatch. No output is written when this error is returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchError {
    /// The first mismatched argument, in signature order after the first input.
    pub name: &'static str,
    /// The length of the first input slice.
    pub expected: usize,
    /// The length of the mismatched slice.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "batch {}: expected length {}, got {}",
            self.name, self.expected, self.actual
        )
    }
}

impl core::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if expected == actual {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            actual,
        })
    }
}

/// Returns the active batch kernel name.
/// # Usage
/// Identify the arithmetic kernel; this version returns `"scalar"`.
/// # Examples
/// ```
/// assert_eq!(ricemath_frame::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`fef_uniform_batch`], [`fef_point_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Fixed-end forces for each uniform transverse load and member length.
/// # Usage
/// Give equally long slices. Each lane preserves [`fef_uniform`] bits and errors.
/// Failed lanes do not stop later lanes. Stack chunks hold at most 64 lanes.
/// # Errors
/// Returns [`BatchError`] for a length mismatch, checked in order `l`, `out`,
/// before any write. Scalar input and range errors are stored in `out` per lane.
/// # Examples
/// ```
/// use ricemath_frame::{Error, fef_uniform, fef_uniform_batch};
/// let mut out = [Err(Error::NoValue { reason: "unwritten lane" }); 2];
/// fef_uniform_batch(&[-10.0_f64, 2.0], &[4.0, 0.0], &mut out).unwrap();
/// assert_eq!(out[0], fef_uniform(-10.0, 4.0));
/// assert!(out[1].is_err());
/// ```
/// # See also
/// [`fef_uniform`], [`fef_point_batch`], [`batch_kernel`].
pub fn fef_uniform_batch<T: Float>(
    w: &[T],
    l: &[T],
    out: &mut [Result<[T; 6], Error>],
) -> Result<(), BatchError> {
    length("l", w.len(), l.len())?;
    length("out", w.len(), out.len())?;
    kernel::run(w.iter().zip(l).map(|(&w, &l)| fef_uniform(w, l)), out);
    Ok(())
}

/// Fixed-end forces for each transverse point load, position and member length.
/// # Usage
/// Give equally long slices. Each lane preserves [`fef_point`] bits and errors.
/// Failed lanes do not stop later lanes. Stack chunks hold at most 64 lanes.
/// # Errors
/// Returns [`BatchError`] for a length mismatch, checked in order `a`, `l`, `out`,
/// before any write. Scalar input and range errors are stored in `out` per lane.
/// # Examples
/// ```
/// use ricemath_frame::{Error, fef_point, fef_point_batch};
/// let mut out = [Err(Error::NoValue { reason: "unwritten lane" })];
/// fef_point_batch(&[-8.0_f32], &[2.0], &[4.0], &mut out).unwrap();
/// assert_eq!(out[0], fef_point(-8.0, 2.0, 4.0));
/// ```
/// # See also
/// [`fef_point`], [`fef_uniform_batch`], [`batch_kernel`].
pub fn fef_point_batch<T: Float>(
    p: &[T],
    a: &[T],
    l: &[T],
    out: &mut [Result<[T; 6], Error>],
) -> Result<(), BatchError> {
    length("a", p.len(), a.len())?;
    length("l", p.len(), l.len())?;
    length("out", p.len(), out.len())?;
    let lanes = p
        .iter()
        .zip(a)
        .zip(l)
        .map(|((&p, &a), &l)| fef_point(p, a, l));
    kernel::run(lanes, out);
    Ok(())
}
