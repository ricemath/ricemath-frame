//! NEON arithmetic. No fused operation or sum reassociation is used.
use crate::{Float, Lane};
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vdivq_f32, vdivq_f64, vld1q_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vnegq_f32, vnegq_f64, vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

// NEON is part of the ARM64 baseline. V never leaves these private modules.
macro_rules! kernel {
    ($module:ident, $t:ty, $v:ty, $n:literal, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $neg:ident) => {
        mod $module {
            use super::*;
            #[derive(Clone, Copy)]
            struct V($v);
            impl V {
                fn load(values: &[$t; $n]) -> Self {
                    // SAFETY: NEON is in the ARM64 baseline; the array contains a full unaligned vector.
                    Self(unsafe { $load(values.as_ptr()) })
                }
                fn splat(value: $t) -> Self {
                    Self::load(&[value; $n])
                }
                fn array(self) -> [$t; $n] {
                    let mut result = [0.0; $n];
                    // SAFETY: NEON is in the ARM64 baseline; the array has space for the full vector.
                    unsafe { $store(result.as_mut_ptr(), self.0) };
                    result
                }
            }
            macro_rules! binary {
                ($trait:ident, $method:ident, $op:ident) => {
                    impl core::ops::$trait for V {
                        type Output = Self;
                        fn $method(self, rhs: Self) -> Self {
                            // SAFETY: NEON is part of the ARM64 baseline.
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
                    // SAFETY: NEON is part of the ARM64 baseline. Negation flips the sign.
                    Self(unsafe { $neg(self.0) })
                }
            }
            pub(super) fn run<T: Float>(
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
    float64x2_t,
    2,
    vld1q_f64,
    vst1q_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vnegq_f64
);
kernel!(
    narrow,
    f32,
    float32x4_t,
    4,
    vld1q_f32,
    vst1q_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vnegq_f32
);

pub(super) fn run<T: Float>(p: &[T], a: &[T], l: &[T], out: &mut [Lane<T>], kind: u8) -> usize {
    if T::MANTISSA_DIGITS == 24 {
        narrow::run(p, a, l, out, kind)
    } else {
        wide::run(p, a, l, out, kind)
    }
}
