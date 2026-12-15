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
/// Call to identify the kernel. `simd` selects NEON on ARM64.
/// With `std`, it selects AVX2 at run time on supported x86-64 processors.
/// Set `RICEMATH_FORCE_SCALAR` at build time to force scalar lanes for testing.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_frame::batch_kernel()));
/// ```
///
/// # See also
///
/// [`fef_uniform_batch`](crate::fef_uniform_batch).
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// Two inputs for each lane.
pub(crate) fn run2<T: Float>(a: &[T], b: &[T], out: &mut [Lane<T>], f: fn(T, T) -> Lane<T>) {
    #[cfg(not(feature = "simd"))]
    let done = 0;
    #[cfg(feature = "simd")]
    let done = crate::simd::run(a, b, b, out, 0);
    for ((o, x), y) in out.iter_mut().zip(a).zip(b).skip(done) {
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
    kind: u8,
) {
    let _ = kind;
    #[cfg(not(feature = "simd"))]
    let done = 0;
    #[cfg(feature = "simd")]
    let done = crate::simd::run(a, b, c, out, kind);
    for (((o, x), y), z) in out.iter_mut().zip(a).zip(b).zip(c).skip(done) {
        *o = f(*x, *y, *z);
    }
}
