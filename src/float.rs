//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `hypot`) goes through the
//! crate `libm`, so a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
    impl<const N: usize, const S: bool> Sealed for crate::uncertain::Dual<N, S> {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + y^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, y: Self) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $hypot:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn hypot(self, y: Self) -> Self {
                $hypot(self, y)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let bytes = bits.to_be_bytes();
    let sign = u32::from(bytes[0] & 0x80) << 24;
    let exponent = u16::from_be_bytes([bytes[0] & 0x7f, bytes[1]]) >> 4;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = match exponent {
        2047 => {
            if fraction == 0 {
                0x7f80_0000
            } else {
                // Preserve the sign and high payload bits, and quiet a signaling NaN.
                0x7fc0_0000 | low_word(fraction >> 29)
            }
        }
        0..=872 => 0, // Below half the smallest f32 subnormal.
        873..=896 => low_word(round_significand(
            (1_u64 << 52) | fraction,
            u32::from(926 - exponent),
        )),
        897..=1150 => {
            // Keeping the hidden bit lets a rounding carry advance the exponent,
            // including the carry from the largest finite value to infinity.
            (u32::from(exponent - 897) << 23)
                + low_word(round_significand((1_u64 << 52) | fraction, 29))
        }
        _ => 0x7f80_0000,
    };
    f32::from_bits(sign | magnitude)
}

/// Round an unsigned significand after discarding `shift` bits (29 through 53).
fn round_significand(value: u64, shift: u32) -> u64 {
    let kept = value >> shift;
    let remainder = value & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    kept + u64::from(remainder > halfway || (remainder == halfway && kept & 1 != 0))
}

/// Extract the low word; callers have already bounded the result to at most 25 bits.
fn low_word(value: u64) -> u32 {
    let bytes = value.to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(f32, u32, f32_from_f64, f64::from, libm::sqrtf, libm::hypotf);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    libm::sqrt,
    libm::hypot
);

#[cfg(test)]
mod tests {
    use super::{Float, f32_from_f64};

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    // Given the narrowing implementation, when inspected, then no lint exception remains.
    #[test]
    fn narrowing_has_no_lint_exception() {
        let source = include_str!("float.rs");
        assert!(!source.contains(concat!("#[", "expect(")));
    }

    // Given adjacent f32 values, when their midpoint and neighbors are narrowed,
    // then nearest-even rounding holds across every finite exponent and both signs.
    #[test]
    fn narrowing_rounds_boundaries_to_even() {
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                let lower_bits = (exponent << 23) | fraction;
                let lower = f64::from(f32::from_bits(lower_bits));
                let upper = if lower_bits == f32::MAX.to_bits() {
                    // The next unbounded value is exactly 2^128.
                    f64::from_bits(1151_u64 << 52)
                } else {
                    f64::from(f32::from_bits(lower_bits + 1))
                };
                let midpoint = f64::midpoint(lower, upper);
                let even = lower_bits + (lower_bits & 1);
                for (input, expected) in [
                    (lower, lower_bits),
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (midpoint, even),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(f32_from_f64(input).to_bits(), expected, "{input:?}");
                    assert_eq!(
                        f32_from_f64(-input).to_bits(),
                        expected | 0x8000_0000,
                        "{input:?}"
                    );
                }
            }
        }
    }

    // Given zeros, extreme magnitudes and NaN payloads, when narrowed,
    // then the sign, infinity and quieted high payload bits are preserved.
    #[test]
    fn narrowing_preserves_special_values() {
        for (input, expected) in [
            (0_u64, 0_u32),
            (1, 0),
            (f64::MIN_POSITIVE.to_bits(), 0),
            (f64::MAX.to_bits(), f32::INFINITY.to_bits()),
            (f64::INFINITY.to_bits(), f32::INFINITY.to_bits()),
            (0x7ff0_0000_0000_0001, 0x7fc0_0000),
            (0x7ff8_0000_0000_0000, 0x7fc0_0000),
            (0x7ff2_468a_c000_0000, 0x7fd2_3456),
            (0x7fff_ffff_ffff_ffff, 0x7fff_ffff),
        ] {
            for (sign64, sign32) in [(0, 0), (1_u64 << 63, 1_u32 << 31)] {
                let value = f64::from_bits(input | sign64);
                assert_eq!(f32_from_f64(value).to_bits(), expected | sign32);
            }
        }
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(2.25_f32), 1.5));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::hypot(3e30_f32, 4e30), 5e30));
        assert!(same(Float::hypot(3e-30_f32, 4e-30), 5e-30));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
    }
}
