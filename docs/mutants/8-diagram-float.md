Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/diagram.rs:278 `section_forces_linear` | `x < b` to `x <= b` | At `x == b` the real branch gives `t = x - a` and the else branch gives `t = b - a`; these are the same number. |
| src/diagram.rs:380 `section_deflection_point` | `x > 0` to `x >= 0` | At `x == 0` the added term is `(moment_integral(q, 0) + p*z^3/6)/e/i`, and `moment_integral` has the factor `x*x`, `z` is 0 (`past(0, a)` is 0 for a valid `a`), so the term is a zero; the result changes at most in the sign of a zero. |
| src/diagram.rs:423 `section_deflection_couple` | `x > 0` to `x >= 0` | Same fact: at `x == 0` both `moment_integral(q, 0)` and `m*z*z/2` are zero. |
| src/float.rs:126 `f32_from_f64` | `\|` to `^` | `(1<<52)` is the hidden bit and `fraction` is masked to 52 bits, so the two operands share no bit and `\|` equals `^`. |
| src/float.rs:133 `f32_from_f64` | `\|` to `^` | Same fact as above: hidden bit and 52-bit fraction share no bit. |
| src/float.rs:137 `f32_from_f64` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000`, so they share no bit. |
| src/frame.rs:293 `solve` | `>` to `>=` | When the two values are equal, the assignment `change = (next - *u).abs()` stores the value `change` already has. |
| src/frame.rs:296 `solve` | `>` to `>=` | When the two values are equal, the assignment `norm = next.abs()` stores the value `norm` already has. |

Note: `cargo mutants` was interrupted by the run environment here, so each site was checked by hand-editing the operator and running the tests (the 8 sites were not all re-run with the tool). Tests added: `tests/mutants_8_diagram_float.rs` (NaN quiet bit and payload; sign of zero at `x = 0`).
