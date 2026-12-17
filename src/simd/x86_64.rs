//! AVX2 arithmetic. No fused operation or sum reassociation is used.
use crate::{Float, Lane};
use core::arch::x86_64::{
    __m256, __m256d, _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd,
    _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_pd, _mm256_sub_ps, _mm256_xor_pd, _mm256_xor_ps,
};

// V never leaves these private modules. It is constructed only after AVX2 detection.
macro_rules! kernel {
    ($module:ident, $t:ty, $v:ty, $n:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $xor:ident) => {
        mod $module {
            use super::*;
            #[derive(Clone, Copy)]
            struct V($v);
            impl V {
                fn load(values: &[$t; $n]) -> Self {
                    // SAFETY: AVX2 was detected; the array contains a full unaligned vector.
                    Self(unsafe { $load(values.as_ptr()) })
                }
                fn splat(value: $t) -> Self {
                    Self::load(&[value; $n])
                }
                fn array(self) -> [$t; $n] {
                    let mut result = [0.0; $n];
                    // SAFETY: AVX2 was detected; the array has space for the full vector.
                    unsafe { $store(result.as_mut_ptr(), self.0) };
                    result
                }
            }
            macro_rules! binary {
                ($trait:ident, $method:ident, $op:ident) => {
                    impl core::ops::$trait for V {
                        type Output = Self;
                        fn $method(self, rhs: Self) -> Self {
                            // SAFETY: V is constructed only after AVX2 detection.
                            Self(unsafe { $op(self.0, rhs.0) })
                        }
                    }
                };
            }
            binary!(Add, add, $add);
            binary!(Sub, sub, $sub);
            binary!(Mul, mul, $mul);
            binary!(Div, div, $div);
            impl core::ops::Neg for V {
                type Output = Self;
                fn neg(self) -> Self {
                    let sign = Self::splat(-0.0);
                    // SAFETY: V is constructed only after AVX2 detection. XOR flips only the sign.
                    Self(unsafe { $xor(self.0, sign.0) })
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
                let count = out.len() / $n * $n;
                let groups = p.chunks_exact($n).zip(a.chunks_exact($n));
                for (((ps, positions), lengths), output) in
                    groups.zip(l.chunks_exact($n)).zip(out.chunks_exact_mut($n))
                {
                    // Invalid lanes use the scalar checks, including their argument order.
                    if ps.iter().zip(positions).zip(lengths).any(|((&p, &a), &l)| {
                        !p.is_finite()
                            || !l.is_finite()
                            || l <= T::ZERO
                            || (kind != 0 && (!a.is_finite() || a < T::ZERO || a > l))
                    }) {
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
                    let pack = |slice: &[T]| {
                        let mut values = [0.0; $n];
                        for (value, input) in values.iter_mut().zip(slice) {
                            *value = <$t>::from_f64(input.to_f64());
                        }
                        V::load(&values)
                    };
                    let (p, a, l) = (pack(ps), pack(positions), pack(lengths));
                    let (one, two) = (V::splat(1.0), V::splat(2.0));
                    let forces = if kind == 0 {
                        let wl = p * l;
                        let v = -wl / two;
                        let m = wl * l / V::splat(12.0);
                        [v, -m, v, m]
                    } else {
                        let xi = a / l;
                        let eta = (l - a) / l;
                        let n = if kind == 1 {
                            [
                                eta * eta * (one + two * xi),
                                l * (xi * (eta * eta)),
                                xi * xi * (V::splat(3.0) - two * xi),
                                -(l * (xi * xi * eta)),
                            ]
                        } else {
                            let six = V::splat(6.0);
                            [
                                -(six * (xi * eta)) / l,
                                eta * (((l - two * a) - a) / l),
                                six * (xi * eta) / l,
                                xi * (((two * a - l) + (a - l)) / l),
                            ]
                        };
                        n.map(|n| -(p * n))
                    };
                    let [v1, m1, v2, m2] = forces.map(V::array);
                    for ((((o, v1), m1), v2), m2) in
                        output.iter_mut().zip(v1).zip(m1).zip(v2).zip(m2)
                    {
                        *o = crate::error::values([
                            T::ZERO,
                            T::from_f64(f64::from(v1)),
                            T::from_f64(f64::from(m1)),
                            T::ZERO,
                            T::from_f64(f64::from(v2)),
                            T::from_f64(f64::from(m2)),
                        ]);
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
    _mm256_xor_pd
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
    _mm256_xor_ps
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
