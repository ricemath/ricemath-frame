Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/diagram.rs `section_forces_linear`, `else if x < b` (line 278) | `<` to `<=` | The mutant only changes the branch at `x == b`, where `t = x - a` and `t = b - a` are the same subtraction of the same two values, so `t` has the same bits. |
| src/diagram.rs `section_deflection_point`, `x > T::ZERO` (line 380) | `>` to `>=` | At `x == 0` the added term is `(x*x*(..) + p*z*z*z/6)/e/i` with `x*x == +0`, `z = past(0, a) == +0` and a finite `q` from `fef_point`, so it is `±0`, and `section_deflection` ends its sum with `+ part` (`part == +0` for `w == 0`), so `v[1]` is never `-0` and adding `±0` keeps its bits. |
| src/diagram.rs `section_deflection_couple`, `x > T::ZERO` (line 423) | `>` to `>=` | The same fact: at `x == 0` the added term `(moment_integral(q, 0) - m*z*z/2)/e/i` is `±0` because `fef_couple` returns finite values, and `v[1]` from `section_deflection` is nonzero or `+0`, so the sum keeps its bits. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 126) | `\|` to `^` | `fraction` is `bits & ((1_u64 << 52) - 1)`, so it has no bit 52, and `\|` and `^` of two values with no common bit are equal. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 133) | `\|` to `^` | The same mask applies: `fraction` has no bit 52, so `\|` and `^` give the same value. |
| src/float.rs `f32_from_f64`, `sign \| magnitude` (line 137) | `\|` to `^` | `sign` is only bit 31 and every arm of the `magnitude` match is at most `0x7f80_0000` or `0x7fc0_0000 \| (fraction >> 29)` with `fraction >> 29 < 2^23`, so the two values have no common bit. |
| src/frame.rs `solve`, `(next - *u).abs() > change` (line 293) | `>` to `>=` | When the two are equal the mutant stores `(next - *u).abs()`, which has the bits `change` already has (`abs` gives no `-0`, and a NaN fails both `>` and `>=`). |
| src/frame.rs `solve`, `next.abs() > norm` (line 296) | `>` to `>=` | When the two are equal the mutant stores `next.abs()`, which has the bits `norm` already has (`abs` gives no `-0`, and a NaN fails both `>` and `>=`). |

The tests in `tests/mutants_5_diagram_float.rs` pin the code facts named above (the signed zero at
`x == 0`, the equal results at `x == b`, the sign bit of the `f32` conversion), so a change that
breaks one of these facts makes a test fail.
