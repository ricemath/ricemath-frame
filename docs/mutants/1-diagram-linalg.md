Previously uncaught: 19; killed by this row: 18; equivalent: 1.

The original locations identify the supplied mutation list; the frame load indexing and subtraction now
live at `frame.rs:338,340`, bar recovery at `truss.rs:238`, and spring condensation
at `release.rs:339`.
All regression tests use exact mathematics or input contracts, without new fixtures.

| Equivalent location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/diagram.rs:278:17`, `section_forces_linear` | `<` to `<=` | Only `x == b` changes branches, and both branches compute the identical subtraction `b - a`, so `t` and all subsequent operations have identical bits. |

| Supplied location | Mutations | Regression |
|---|---|---|
| `diagram.rs:208:23` | `||` to `&&` | `diagram_rejects_each_invalid_bound_in_both_precisions` rejects a negative station independently of finiteness. |
| `diagram.rs:264:23` | `||` to `&&` | The same test rejects independently negative and NaN load starts. |
| `diagram.rs:270:23,39` | Each `||` to `&&` | The same test rejects a finite positive length shorter than the load end and a NaN length. |
| `frame.rs:287:23` | `*` to `+`, `/` | `fixed_frame_load_uses_its_node_and_opposite_sign` checks that only node two receives the balancing reactions. |
| `frame.rs:289:31` | Delete `-` | The same test checks reactions opposite to the applied forces at the fixed node. |
| `linalg.rs:75:34,45,49` | `*` to `/`; `*` to `+`, `/`; `+` to `*`, `-` | `ldlt_scales_pivot_by_its_original_diagonal` tests pivots above, below and at the scaled limit, with unequal matrix entries. |
| `model.rs:165:5,166:31` | Return `Ok(())`; guard to `true` | `model::tests::endpoint_check_rejects_equal_and_missing_indices` tests the private check directly because the later length check masks these mutations publicly. |
| `model.rs:227:25` | `<` to `<=` | `load_node_equal_to_node_count_is_invalid` rejects a load at the first absent index through both public model checks. |
| `release.rs:214:31` | `<=` to `>` | `zero_start_spring_has_exactly_zero_moment_coupling` checks exact zero coupling to a hinged rotation; reversing the arithmetic orientation leaves a nonzero rounding residue. |
| `truss.rs:203:49` | `*` to `+`, `/` | `truss_recovers_force_at_the_fixed_end_node` checks the end reaction of a bar whose start is free to translate. |

The integration regressions are in `tests/mutants_1_diagram_linalg.rs`; the private
endpoint regression is in the existing test module of `src/model.rs`.

Verification with cargo-mutants 27.1.0 selected exactly the 19 supplied mutations
at their current locations and ran the library tests plus
`tests/mutants_1_diagram_linalg.rs` for both build and test selection
(`--cargo-arg=--lib --cargo-arg=--test=mutants_1_diagram_linalg`).
Result: 18 caught, 1 missed (the equivalent branch above), no timeouts.
Two workers respect the repository CPU limit.

The broader six-file scan found 1,118 candidates but was interrupted after its
scratch filesystem filled; no complete scan of those additional candidates is
claimed. Focused verification used scratch storage under the ignored `target/`.

`tools/gate.sh` exited 0 and ended with `GATE GREEN`, using writable task-local
scratch and caches. The new tests passed in default and no_std modes, with each
new test reported at 0.00 seconds; no production code was changed.
