Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

| Location | Mutation | Reason |
|---|---|---|
| src/diagram.rs line 278 (section_forces_linear) | `x < b` to `x <= b` | At `x == b` the middle branch gives `x - a = b - a`, the same value as the last branch. |
| src/diagram.rs line 380 (section_deflection_point) | `x > 0` to `x >= 0` | At `x == 0` the added term is `±0` (`moment_integral` has the factor `x*x`, `past(0, a)` is 0 for `a >= 0`), and the base value is `+0` or nonzero, so the sum is unchanged. |
| src/diagram.rs line 423 (section_deflection_couple) | `x > 0` to `x >= 0` | Same reason: at `x == 0` the added term is `±0` and the base `section_deflection` call (with `w = 0`) never gives `-0` for the second value. |
| src/float.rs line 126 (f32_from_f64) | `(1<<52) \| fraction` to `^` | `fraction` has only the low 52 bits, so it shares no bit with `1<<52`; `\|` and `^` agree. |
| src/float.rs line 133 (f32_from_f64) | `(1<<52) \| fraction` to `^` | Same: `fraction < 1<<52`. |
| src/float.rs line 137 (f32_from_f64) | `sign \| magnitude` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7f80_0000`, so no common bit. |
| src/frame.rs line 293 (solve) | `> change` to `>= change` | When the two are equal the assignment stores the same value. |
| src/frame.rs line 296 (solve) | `> norm` to `>= norm` | When the two are equal the assignment stores the same value. |
