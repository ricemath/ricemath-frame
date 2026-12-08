Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/diagram.rs `section_forces_linear`, `else if x < b` (line 278) | `<` to `<=` | The mutant changes the branch only at `x == b`, where `x - a` and `b - a` subtract the same two values, so `t` has the same bits. |
| src/diagram.rs `section_deflection_point`, `x > T::ZERO` (line 380) | `>` to `>=` | At `x == 0` the added term `(moment_integral(q, 0) + p*z*z*z/6)/e/i` is `±0` (`x*x == +0`, `z == +0`, `q` finite), and `section_deflection` with `w == 0` ends its sum with `+ part` where `part == +0`, so `v[1]` is never `-0` and adding `±0` keeps its bits. |
| src/diagram.rs `section_deflection_couple`, `x > T::ZERO` (line 423) | `>` to `>=` | The same fact: at `x == 0` the added term `(moment_integral(q, 0) - m*z*z/2)/e/i` is `±0`, and `v[1]` from `section_deflection` is nonzero or `+0`, so the sum keeps its bits. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 126) | `\|` to `^` | `fraction` is `bits & ((1_u64 << 52) - 1)`, so it has no bit 52, and `\|` and `^` of two values with no common bit are equal. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 133) | `\|` to `^` | The same mask applies: `fraction` has no bit 52, so `\|` and `^` give the same value. |
| src/float.rs `f32_from_f64`, `sign \| magnitude` (line 137) | `\|` to `^` | `sign` is only bit 31 and every arm of `magnitude` is at most `0x7fc0_0000 \| (fraction >> 29)` with `fraction >> 29 < 2^23`, so the two values have no common bit. |
| src/frame.rs `solve`, `(next - *u).abs() > change` (line 293) | `>` to `>=` | When the two are equal the mutant stores `(next - *u).abs()`, which has the bits `change` already has (`abs` gives no `-0`, and a NaN fails both `>` and `>=`). |
| src/frame.rs `solve`, `next.abs() > norm` (line 296) | `>` to `>=` | When the two are equal the mutant stores `next.abs()`, which has the bits `norm` already has (`abs` gives no `-0`, and a NaN fails both `>` and `>=`). |

These are the same 8 mutants as in `docs/mutants/5-diagram-float.md`; the code at these lines has not
changed. The tests in `tests/mutants_6_diagram_float.rs` pin the boundary values named above (`x == b`,
`x == 0` with signed zeros and extreme `e`, `i`, `p`, and exact `f32` encodings at each range limit).
