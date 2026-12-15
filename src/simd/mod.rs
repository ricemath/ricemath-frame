//! Optional kernels. The scalar functions define the result of every lane.

#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    return std::is_x86_feature_detected!("avx2") && option_env!("RICEMATH_FORCE_SCALAR").is_none();
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    false
}

pub(crate) fn run<T: crate::Float>(
    p: &[T],
    a: &[T],
    l: &[T],
    out: &mut [crate::Lane<T>],
    kind: u8,
) -> usize {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if available() {
        return x86_64::run(p, a, l, out, kind);
    }
    let _ = (p, a, l, out, kind);
    0
}
