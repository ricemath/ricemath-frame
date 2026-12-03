Previously uncaught: 19; killed by this row: 18; equivalent: 1.

The original locations identify the supplied mutation list; the spring reactions now
live at `frame.rs:346` and `truss.rs:255`, and spring condensation at `release.rs:339`.
All regression tests use exact mathematics or input contracts, without new fixtures.

| Equivalent location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/diagram.rs:278:17`, `section_forces_linear` | `<` to `<=` | Only `x == b` changes branches, and both branches compute the identical subtraction `b - a`, so `t` and all subsequent operations have identical bits. |

| Supplied location | Mutations | Regression |
|---|---|---|
| `diagram.rs:208:23` | `||` to `&&` | `diagram_rejects_each_invalid_bound_in_both_precisions` rejects a negative station independently of finiteness. |
| `diagram.rs:264:23` | `||` to `&&` | The same test rejects independently negative and NaN load starts. |
| `diagram.rs:270:23,39` | Each `||` to `&&` | The same test rejects a finite positive length shorter than the load end and a NaN length. |
| `frame.rs:287:23` | `*` to `+`, `/` | `frame_and_truss_springs_balance_loads_in_both_precisions` checks displacements and reactions for independent springs of unequal stiffness. |
| `frame.rs:289:31` | Delete `-` | The same test checks the opposite signs of spring reactions and applied forces. |
| `linalg.rs:75:34,45,49` | `*` to `/`; `*` to `+`, `/`; `+` to `*`, `-` | `ldlt_scales_pivot_by_its_original_diagonal` tests pivots above, below and at the scaled limit, with unequal matrix entries. |
| `model.rs:165:5,166:31` | Return `Ok(())`; guard to `true` | `model::tests::endpoint_check_rejects_equal_and_missing_indices` tests the private check directly because the later length check masks these mutations publicly. |
| `model.rs:227:25` | `<` to `<=` | `load_node_equal_to_node_count_is_invalid` rejects a load at the first absent index through both public model checks. |
| `release.rs:214:31` | `<=` to `>` | `zero_start_spring_has_exactly_zero_moment_coupling` checks exact zero coupling to a hinged rotation; reversing the arithmetic orientation leaves a nonzero rounding residue. |
| `truss.rs:203:49` | `*` to `+`, `/` | `frame_and_truss_springs_balance_loads_in_both_precisions` checks exact reaction forces from unequal springs and signed displacements. |

The integration regressions are in `tests/mutants_1_diagram_linalg.rs`; the private
endpoint regression is in the existing test module of `src/model.rs`.
