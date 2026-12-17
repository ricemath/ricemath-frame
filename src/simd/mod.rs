//! Optional kernels. The scalar functions define the result of every lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

pub(crate) fn available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    return std::is_x86_feature_detected!("avx2") && option_env!("RICEMATH_FORCE_SCALAR").is_none();
    #[cfg(target_arch = "aarch64")]
    return option_env!("RICEMATH_FORCE_SCALAR").is_none();
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    false
}

pub(crate) fn run<T: crate::Float>(
    p: &[T],
    a: &[T],
    l: &[T],
    out: &mut [crate::Lane<T>],
    kind: u8,
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        return x86_64::run(p, a, l, out, kind);
    }
    #[cfg(target_arch = "aarch64")]
    if available() {
        return aarch64::run(p, a, l, out, kind);
    }
    let _ = (p, a, l, out, kind);
    0
}
