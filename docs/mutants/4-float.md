Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 126) | `\|` to `^` | `fraction` is `bits & ((1_u64 << 52) - 1)`, so it never has bit 52, and `\|` and `^` of two values with no common bit are equal. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 133) | `\|` to `^` | The same mask applies: `fraction` has no bit 52, so `\|` and `^` give the same value. |
| src/float.rs `f32_from_f64`, `sign \| magnitude` (line 137) | `\|` to `^` | `sign` is only bit 31, and every arm of the `magnitude` match is at most `0x7fff_ffff` (infinity `0x7f80_0000`, NaN `0x7fc0_0000 \| (fraction >> 29)` with `fraction >> 29 < 2^23`, a finite value at most `0x7f80_0000` after the rounding carry), so the two have no common bit. |

The tests in `tests/mutants_4_float.rs` compare `f32::from_f64` with the standard `f32` parse of the exact decimal value of the input
for both signs, every exponent range, all-set and all-clear fractions and a fixed bit sweep, so
the visible bits at these three places are pinned.
