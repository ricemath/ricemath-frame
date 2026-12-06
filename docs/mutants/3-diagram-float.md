Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/diagram.rs `section_forces_linear`, `else if x < b` (line 278) | `<` to `<=` | At `x == b` the first branch gives `t = x - a` and the else branch gives `b - a`; both are the same value because `x == b`. |
| src/diagram.rs `section_deflection_point`, `x > T::ZERO` (line 380) | `>` to `>=` | At `x == 0` the added term is `0` (`x*x*...`, `past(0, a) = 0`), and `section_deflection` already gives `+0` for `part` at `x == 0`, so adding `±0` leaves the bits unchanged. |
| src/diagram.rs `section_deflection_couple`, `x > T::ZERO` (line 423) | `>` to `>=` | Same fact: at `x == 0` the added term is `±0` and `v[1]` has `+0` from `part`, so the sum has the same bits. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 126) | `\|` to `^` | `fraction` is masked to 52 bits, so it never has bit 52 and `\|` and `^` give the same value. |
| src/float.rs `f32_from_f64`, `(1_u64 << 52) \| fraction` (line 133) | `\|` to `^` | Same mask: `fraction` has no bit 52, so `\|` and `^` give the same value. |
| src/float.rs `f32_from_f64`, `sign \| magnitude` (line 137) | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fc0_0000`, so the two have no common bit. |
| src/frame.rs `solve`, `(next - *u).abs() > change` (line 293) | `>` to `>=` | When the two are equal, the assignment `change = (next - *u).abs()` stores the value that `change` already has. |
| src/frame.rs `solve`, `next.abs() > norm` (line 296) | `>` to `>=` | When the two are equal, the assignment `norm = next.abs()` stores the value that `norm` already has. |

Tool note: `cargo mutants` was not run on this machine in this session (the shell did not allow it); the table comes from reading the code at each place. The new tests in `tests/mutants_3_diagram_float.rs` pin the behaviour at these boundaries.
