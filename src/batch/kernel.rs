//! The scalar lane kernels: one chunk of at most [`LANES`] lanes, each lane the scalar function.
//!
//! A lane does exactly the operations of the scalar function, so its bits are the same.

use crate::error::Error;
use crate::float::Float;

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// One lane result: the six end forces or the error of the scalar function.
pub type Lane<T> = Result<[T; 6], Error>;

/// The name of the kernel that the batch functions use.
///
/// # Usage
///
/// Call to identify the batch kernel. This release returns `"scalar"` on every platform.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_frame::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`fef_uniform_batch`](crate::fef_uniform_batch).
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Two inputs for each lane.
pub(crate) fn run2<T: Float>(a: &[T], b: &[T], out: &mut [Lane<T>], f: fn(T, T) -> Lane<T>) {
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = f(*x, *y);
    }
}

/// Three inputs for each lane.
pub(crate) fn run3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Lane<T>],
    f: fn(T, T, T) -> Lane<T>,
) {
    for (((o, x), y), z) in out.iter_mut().zip(a).zip(b).zip(c) {
        *o = f(*x, *y, *z);
    }
}
