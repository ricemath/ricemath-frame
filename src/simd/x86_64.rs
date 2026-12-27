//! AVX2 arithmetic. No fused operation or sum reassociation is used.
use crate::{Float, Lane};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_GT_OQ, _CMP_LE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_and_pd,
    _mm256_and_ps, _mm256_andnot_pd, _mm256_andnot_ps, _mm256_cmp_pd, _mm256_cmp_ps,
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd,
    _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_pd, _mm256_sub_ps, _mm256_xor_pd, _mm256_xor_ps,
};

// V never leaves these private modules. It is constructed only after AVX2 detection.
macro_rules! kernel {
    ($module:ident, $t:ty, $v:ty, $n:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $xor:ident,
     $and:ident, $andnot:ident, $cmp:ident, $mask:ident) => {
        mod $module {
            use super::*;
            #[derive(Clone, Copy)]
            struct V($v);
            impl V {
                /// Load `$n` values from `ptr`, which must be valid for that many reads.
                #[target_feature(enable = "avx2")]
                unsafe fn load_ptr(ptr: *const $t) -> Self {
                    // SAFETY: the caller gives a pointer valid for a full unaligned vector.
                    Self(unsafe { $load(ptr) })
                }
                /// The finite test of every lane: `|x| <= MAX`, false for NaN.
                #[target_feature(enable = "avx2")]
                fn finite_mask(self) -> Self {
                    let sign = Self::splat(-0.0);
                    let abs = $andnot(sign.0, self.0);
                    Self($cmp::<{ _CMP_LE_OQ }>(abs, Self::splat(<$t>::MAX).0))
                }
                #[target_feature(enable = "avx2")]
                fn le(self, rhs: Self) -> Self {
                    Self($cmp::<{ _CMP_LE_OQ }>(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn gt(self, rhs: Self) -> Self {
                    Self($cmp::<{ _CMP_GT_OQ }>(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn both(self, rhs: Self) -> Self {
                    Self($and(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn all(self) -> bool {
                    $mask(self.0) == (1 << $n) - 1
                }
                #[target_feature(enable = "avx2")]
                fn load(values: &[$t; $n]) -> Self {
                    // SAFETY: AVX2 was detected; the array contains a full unaligned vector.
                    Self(unsafe { $load(values.as_ptr()) })
                }
                #[target_feature(enable = "avx2")]
                fn splat(value: $t) -> Self {
                    Self::load(&[value; $n])
                }
                #[target_feature(enable = "avx2")]
                fn array(self) -> [$t; $n] {
                    let mut result = [0.0; $n];
                    // SAFETY: AVX2 was detected; the array has space for the full vector.
                    unsafe { $store(result.as_mut_ptr(), self.0) };
                    result
                }
                #[target_feature(enable = "avx2")]
                fn add(self, rhs: Self) -> Self {
                    Self($add(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn sub(self, rhs: Self) -> Self {
                    Self($sub(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn mul(self, rhs: Self) -> Self {
                    Self($mul(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn div(self, rhs: Self) -> Self {
                    Self($div(self.0, rhs.0))
                }
                #[target_feature(enable = "avx2")]
                fn neg(self) -> Self {
                    // XOR with -0.0 flips only the sign.
                    Self($xor(self.0, Self::splat(-0.0).0))
                }
            }
            #[target_feature(enable = "avx2")]
            pub(super) unsafe fn run<T: Float>(
                p: &[T],
                a: &[T],
                l: &[T],
                out: &mut [Lane<T>],
                kind: u8,
            ) -> usize {
                // The lanes are read and written as `$t`; no other type has this layout.
                if core::mem::size_of::<T>() != core::mem::size_of::<$t>()
                    || T::MANTISSA_DIGITS != <$t>::MANTISSA_DIGITS
                {
                    return 0;
                }
                let count = out.len() / $n * $n;
                let groups = p.chunks_exact($n).zip(a.chunks_exact($n));
                for (((ps, positions), lengths), output) in
                    groups.zip(l.chunks_exact($n)).zip(out.chunks_exact_mut($n))
                {
                    // SAFETY: each chunk holds `$n` values and T has the layout of `$t` (checked above).
                    let (p, a, l) = unsafe {
                        (
                            V::load_ptr(ps.as_ptr().cast()),
                            V::load_ptr(positions.as_ptr().cast()),
                            V::load_ptr(lengths.as_ptr().cast()),
                        )
                    };
                    let zero = V::splat(0.0);
                    // One vector compare for the checks of the scalar function. A NaN fails each one.
                    let mut valid = p.finite_mask().both(l.finite_mask()).both(l.gt(zero));
                    if kind != 0 {
                        valid = valid.both(zero.le(a)).both(a.le(l));
                    }
                    let (one, two) = (V::splat(1.0), V::splat(2.0));
                    let forces = if kind == 0 {
                        let wl = p.mul(l);
                        let v = wl.neg().div(two);
                        let m = wl.mul(l).div(V::splat(12.0));
                        [v, m.neg(), v, m]
                    } else {
                        let xi = a.div(l);
                        let eta = l.sub(a).div(l);
                        let n = if kind == 1 {
                            [
                                eta.mul(eta).mul(one.add(two.mul(xi))),
                                l.mul(xi.mul(eta.mul(eta))),
                                xi.mul(xi).mul(V::splat(3.0).sub(two.mul(xi))),
                                l.mul(xi.mul(xi).mul(eta)).neg(),
                            ]
                        } else {
                            let six = V::splat(6.0);
                            [
                                six.mul(xi.mul(eta)).neg().div(l),
                                eta.mul(l.sub(two.mul(a)).sub(a).div(l)),
                                six.mul(xi.mul(eta)).div(l),
                                xi.mul(two.mul(a).sub(l).add(a.sub(l)).div(l)),
                            ]
                        };
                        n.map(|n| p.mul(n).neg())
                    };
                    let [f1, g1, f2, g2] = forces;
                    let all = valid
                        .both(f1.finite_mask())
                        .both(g1.finite_mask())
                        .both(f2.finite_mask())
                        .both(g2.finite_mask());
                    if !all.all() {
                        // A group with an invalid lane or an overflow: the scalar function decides.
                        for (((o, &p), &a), &l) in
                            output.iter_mut().zip(ps).zip(positions).zip(lengths)
                        {
                            *o = match kind {
                                0 => crate::fef_uniform(p, l),
                                1 => crate::fef_point(p, a, l),
                                _ => crate::fef_couple(p, a, l),
                            };
                        }
                        continue;
                    }
                    let [v1, m1, v2, m2] = forces.map(|f| f.array());
                    let lanes = output.as_mut_ptr().cast::<Result<[$t; 6], crate::Error>>();
                    for i in 0..$n {
                        // SAFETY: i < $n = output.len(); Lane<T> is Lane<$t> (checked above).
                        unsafe { lanes.add(i).write(Ok([0.0, v1[i], m1[i], 0.0, v2[i], m2[i]])) };
                    }
                }
                count
            }
        }
    };
}
kernel!(
    wide,
    f64,
    __m256d,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_xor_pd,
    _mm256_and_pd,
    _mm256_andnot_pd,
    _mm256_cmp_pd,
    _mm256_movemask_pd
);
kernel!(
    narrow,
    f32,
    __m256,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_xor_ps,
    _mm256_and_ps,
    _mm256_andnot_ps,
    _mm256_cmp_ps,
    _mm256_movemask_ps
);

pub(super) fn run<T: Float>(p: &[T], a: &[T], l: &[T], out: &mut [Lane<T>], kind: u8) -> usize {
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: the parent calls this function only after AVX2 detection.
        unsafe { narrow::run(p, a, l, out, kind) }
    } else {
        // SAFETY: the parent calls this function only after AVX2 detection.
        unsafe { wide::run(p, a, l, out, kind) }
    }
}
