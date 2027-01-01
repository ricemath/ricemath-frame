# SVERIF-2 report

The original run and earlier follow-ups are retained as history. Recheck 5 at the end is the current statement inventory, findings and grade; it supersedes earlier dispositions only to the extent explicitly stated.
Base: 0d2ddb1. Date: 2026-12-06. Checked by tests/sverif.rs (12 tests plus 2 ignored) on 732 fresh oracle rows from tools/sverif/fresh_points.py (mpmath 1.3.0, route O, upstream none).
| Id | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.11 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` is empty (capi, wasm, go, python not grepped) |
| D1.12 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.13 | yes | tests/sverif.rs replays frame_local_stiffness, fef_uniform, fef_partial_uniform, fef_point, fef_couple, section_forces in f32 and f64 (the other functions SKIPPED) |
| D1.14, D1.15, D1.16 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.1 | yes | fresh_frame_local_stiffness: 8 fresh points (4 normal, 4 near the l range end 1e-3), 36 entries each, f64 and f32, bound 16*(eps*scale+tiny); 20 points not drawn, so partial |
| D2.2, D2.3, D2.4, D2.5 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.6 | no | fef_uniform, fef_partial_uniform, fef_point pass; fef_couple fails near a = l/3 and a = 2l/3: finding F1 |
| D2.7, D2.8, D2.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.10 | yes | fresh_section_forces at x inside, x=0, x=l, 2^-14 l from each end (section_deflection SKIPPED) |
| D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19, D2.20, D2.21, D2.22, D2.23, D2.24, D2.25 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.1 | yes | nan_and_infinity_name_the_input for e, i, w, l, p (sample, not every function) |
| D3.2 | yes | same test, +inf and -inf |
| D3.3 | yes | non_positive_section_values_rejected: 0 and -1 for e, a, i, l (sample) |
| D3.4 | SKIPPED | no test in this run |
| D3.5 | yes | load_positions_at_the_range_ends: a=0, a=l, just outside, a=b and a>b rejected (fef_point, fef_partial_uniform only) |
| D3.6 | yes | section_stations_outside_the_member for section_forces |
| D3.7 | yes | overflow_gives_no_value for frame_local_stiffness and fef_uniform (f64 and f32) |
| D3.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.9 | SKIPPED | f32 tiny end-point spacing not tested in this run |
| D3.10 | yes | equal_end_points_rejected (truss_global_stiffness) |
| D3.11, D3.12, D3.13, D3.14, D3.15 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.16 | SKIPPED | the rejection of a short work slice is not |
| D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D4.1, D4.2, D4.3, D4.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.5 | SKIPPED | no equilibrium test in this run |
| D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.1 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py` prints OK (sections only); units, range, citation and the f32 rule were not read item by item |
| D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.1 | yes | gate manifest step passed |
| D7.2, D7.3, D7.4, D7.5, D7.6, D7.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.8 | SKIPPED | lint and Octave passed; final Wine XLL harness cannot create its runtime directory on the read-only sandbox filesystem; see Gate |
| D7.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
## Findings
### F1 (grade C, statement D2.6, D3.11 regime change)
`fef_couple` loses digits near a = l/3, where the end moment 1 - 3 xi changes sign. Input (f64): m = 23.190393447875977, a = 0.8420470952987671, l = 2.492105007171631 (a/l = 0.338). Expected entry 2: 0.20970882152305483 (oracle, mpmath 60 digits, tools/oracle/formulas.py fef_couple, 17 digits). Actual: 0.20970882152305406. The error is 7.8e-16, about 17 times eps*|value|; the route O bound is 16 times that. Test: `couple_near_a_third_keeps_digits` (ignored). Output of `cargo test --offline --test sverif -- --ignored`: `couple_near_a_third_keeps_digits ... FAILED`, `got 2.0970882152305406e-1`. The replay of the other fef_couple rows skips a/l within 1e-2 of 1/3 (tests/sverif.rs, `near_third`); the f32 result was not checked at this point.
The lint correction uses a reproducible 32-bit integer sequence instead of `random.Random`, and splits the generator header to meet the line-length rule. Regeneration with locally installed mpmath 1.3.0 produced 732 rows. It also exposed the symmetric cancellation near a = 2l/3: input m = 26.080535888671875, a = 6.546799182891846, l = 9.81489086151123; entry 5 is -0.01881604565705696, versus oracle -0.01881604565705592. `couple_near_two_thirds_keeps_digits` reads this reference from the generated TSV and belongs to F1.

`cargo test --offline --locked -j 2 --test sverif`: 12 passed, 0 failed, 2 ignored. `cargo test --offline --locked -j 2 --test sverif -- --ignored` exits 101 with:
```text
couple_near_a_third_keeps_digits ... FAILED
got 2.0970882152305406e-1
couple_near_two_thirds_keeps_digits ... FAILED
entry 5: got -1.881604565705696e-2, oracle -1.881604565705592e-2
test result: FAILED. 0 passed; 2 failed; 0 ignored
```

### F2 (grade B, SKIPPED statements)
The current gate also leaves D7.8 SKIPPED: the final Wine XLL harness cannot create its runtime directory on a read-only filesystem. This is an execution-environment limitation; the gate did not print `GATE GREEN`.
Every row marked SKIPPED above could not be checked in this run. Missing tools and sources: numpy and scipy (not installed, not downloaded: route X not run); upstream code (`--upstream-src` has no adapter; PyNite is not readable by rule); `cargo public-api` (not installed); `cargo llvm-cov --summary-only` (installed, not run: coverage is not correctness evidence); per-function replay coverage of the C, wasm, Go cgo and Python bindings (D5: a crude name grep of capi/tests gave only noise, so no binding result is claimed; the Go package has a function for each `pub fn` name of src/ by name search). Fresh points exist for 6 of the 27 public functions.
## Tools
The original run used mpmath 1.4.1 from a venv under target/. The lint correction regenerated points using locally available mpmath 1.3.0; no download was needed. ruff, cargo-llvm-cov present; cargo public-api, numpy, scipy absent.
## Gate
The first `tools/gate.sh` run passed lint standard v1 (the retained review failure), Rust, C, Go, Python, Perl and the 8158-line Octave replay, but failed `test_pkg`. A verbose reproduction identified `output folder must be outside the source tree`: the requested `TMPDIR` under `target/` conflicts with the package builder's explicit path check. The gate was restarted with a fresh run-local temporary directory outside the checkout and `XDG_CACHE_HOME` under `target/sverif-cache`; Octave `test_pkg` then passed (1 of 1), as did the 8158-line Octave replay, all 63 Excel Node tests, the add-in build, and the XLL cross build and lint. The final XLL harness exited 1 with `wineserver: mkdir <runtime>/wine/server-…: Read-only file system`. A focused rerun with writable `XDG_RUNTIME_DIR` and `TMPDIR` still used the same inaccessible runtime location. The gate therefore exits 1 without `GATE GREEN`; D7.8 remains SKIPPED for this sandbox limitation. No protected source or test file was changed.

SVERIF: C 2026-12-06 0d2ddb1

## FRAME-SVERIF-FIX-2 follow-up (2026-12-06)

This section supersedes the historical SKIPPED entries for the checks described below. The original report above remains a record of the earlier run, including F1. No production or binding implementation changed.

`tools/sverif/fresh_points.py` v2 now generates 9,200 entries: 20 fresh calls for each of all 38 functions named by the 17 specs. It uses Python's standard-library decimal arithmetic at 70 digits, exact binary inputs shared by f64 and f32, closed-form load integrals and Gaussian elimination with partial pivoting for partitioned solves. It never calls Rust or a binding. This is an independent decimal reference, not a claim that mpmath route O or numpy/scipy route X ran here. The table is regenerated, never edited by hand. The bound is `16 * (eps * scale + tiny)`, with the maximum absolute output of a call as scale, additionally including initial-strain and settlement force terms for imposed trusses. This call-norm check supplements the existing spec fixture tests; it does not replace their entry-specific measured tolerances.

| Statements | Follow-up result and evidence in `tests/sverif.rs` |
|---|---|
| D1.13 | All 38 spec functions compile and replay in both precisions. `every_spec_function_has_fresh_points` failed first on the base's missing `truss_solve_imposed` points. `fresh_remaining_spec_functions` dispatches the added functions; the six original fresh tests remain. |
| D2.1–D2.12, D2.17, D2.20, D2.21 | Fresh matrix, all four release cases, load, projection, thermal and section function entries replay. End stations and near-end stations, vertical/inclined/nearly horizontal directions, partial linear loads, and spring stiffness extremes are included. Couple points near either moment zero remain excluded from the ordinary replay and assigned to the two explicitly ignored F1 tests. The replay asserts that it checks at least one active row. X remains SKIPPED. |
| D2.13–D2.16, D2.18, D2.19, D2.22, D2.23 | Fresh one-member frame and truss solves, displacements, reactions and force recovery replay, including nonzero prescribed base movement, initial strain, given axial force and iterated axial force. Decimal partitioned Gaussian solves are independent of the crate's LDLT. Multi-member random frames/trusses, loaded hinges/springs in the fresh solve reference and X remain SKIPPED; the full topological claims are not established by these small models. |
| D2.24 | SKIPPED: no new fresh SPD matrix residual sweep; LDLT is exercised indirectly by every fresh solve. |
| D2.25 | Both types independently meet the fresh reference bound; this is not a remeasurement of the published accuracy table. |
| D3.16 | `solver_work_lengths_and_iteration_edges` and `truss_work_boundaries`: empty and one-short work slices give `InvalidInput` naming `work`, exact `work_len` succeeds, for all six solver entry points. Other buffers and model inputs are valid. |
| D3.20 | `solver_work_lengths_and_iteration_edges`: zero iterations and zero/negative/NaN/infinite tolerance name the argument; one-iteration nonconvergence gives `NoValue`; compressive geometric stiffness gives `Unstable`. This is not a mesh-converged Euler-load study. |
| D3.21 | `free_prescriptions_and_loaded_double_release`: nonzero displacement on both a free and a spring-only component gives `InvalidInput` naming `prescribed`. |
| D3.22 | Both spring functions replay against independent condensation at very small and very large spring stiffness relative to EI/L, in f64 and f32. |
| D3.23 | `free_prescriptions_and_loaded_double_release`: a uniform member load with `Both` releases is solved and recovered; both end moments have exact positive-zero bits. |
| D4.1, D4.2 | `stiffness_rigid_modes_energy_and_load_properties`: exact elastic symmetry, three rigid null motions and positive sampled strain energy at 19 lengths. A full eigenvalue/rank test remains SKIPPED. |
| D4.3, D4.4 | `solver_superposition_scaling_equilibrium_and_repeatability`: global force/moment and member equilibrium for 19 fresh cantilevers. Distributed-load equilibrium also checked by `stiffness_rigid_modes_energy_and_load_properties`; arbitrary multi-member loaded systems remain outside this follow-up property sample. |
| D4.5 | Partial uniform loads partition into the whole; resultant and moment equilibrium agree. |
| D4.6–D4.10 | `mirror_rotation_reversal_and_independent_superposition`: mirror signs, 90-degree rotation, endpoint reversal with local-force permutation, translation far from origin, and independent axial/transverse load superposition. `solver_superposition_scaling_equilibrium_and_repeatability` checks E scaling, load scaling and reactions. Arbitrary angles and truss rotation invariance are also sampled by the fresh matrices, not by a new whole-truss rotation solve property. |
| D4.11–D4.13 | `section_derivatives_jumps_and_end_values` and `section_curvature_and_end_force_signs`: finite differences of uniform shear/moment, point-load shear jump and moment continuity, end displacement and force signs, EI v'' = M for fixed-end uniform loading. These tests observe the spec sign `dV/dx = w` (the statement's `-q` uses the opposite load sign). Couple/linear deflection curvature properties remain covered by reference replay, not new finite differences. |
| D4.14–D4.17 | Cantilever I sweep and load scaling; tension stiffens and compression softens; geometric symmetry and linearity; large-shear limit and finite-shear cantilever compliance greater than Euler–Bernoulli. |
| D4.18, D4.19 | `free_thermal_expansion_rigid_settlement_and_shear_flexibility`: free thermal extension gives zero end forces, rigid base translation gives zero member forces, determinate imposed truss expansion/settlement gives zero bar force. Zero prescriptions also agree bitwise with the plain solver. |
| D4.20 | Repeated solver calls give equal bits. The same tests run in std and no_std host mode through the gate; a separate cross-build bit-stream comparison remains SKIPPED. |

### Binding replay audit (D5; source inspection)

The following describes the replay tests themselves. Absence from a replay is not a claim that no separate boundary/unit test exists. All functions below are identified by their Rust names to make comparison unambiguous.

The **17 extension functions** missing from the legacy replay tables are: `section_forces_point`, `section_forces_linear`, `section_forces_couple`, `section_deflection_point`, `section_deflection_couple`, `section_deflection_linear`, `frame_local_geometric_stiffness`, `frame_global_geometric_stiffness`, `frame_solve_with_axial`, `frame_solve_p_delta`, `frame_solve_prescribed`, `spring_local_stiffness`, `spring_fixed_end`, `timoshenko_local_stiffness`, `timoshenko_global_stiffness`, `truss_solve_imposed`, `bar_forces_imposed`.

| Binding and inspected replay | Function gaps | Error/result gaps |
|---|---|---|
| C: `capi/tests/replay.rs` | Replays the 21 original fixture functions in both types. Omits the 17 extensions, `ldlt_solve`, `work_len`, `check_slices`, `truss_check`, `frame_check`, `error_kind`, `error_kind_name`, `version`. | Compares bits, codes and full caller-owned details for fixture success, `InvalidInput`, `Unstable`, `NoValue`; a null optional detail pointer is retried. No required-null-pointer, panic or unknown-error replay record; no independent coverage of every argument/error combination. |
| Go pure: `go/replay_test.go`, `go/element_test.go`, `go/diagram_test.go`, `go/release_test.go`, `go/truss_test.go`, `go/frame_fns_test.go` | The legacy reader covers the original 21 functions. Supplemental data replays cover all six extra section functions, both geometric functions, both spring functions, both Timoshenko functions, both imposed-truss functions and both axial solvers. `frame_solve_prescribed` is replayed only with zero prescriptions; nonzero prescribed-displacement replay is missing. These are existing fixture replays, not fresh cross-binding comparisons. `work_len`, model checks, `check_slices` and LDLT have separate tests rather than entries in the legacy replay. Fixed C error helpers/version have no pure-Go replay equivalent. | Legacy error matching recognizes `InvalidInput`, `Unstable`, `NoValue`. Geometric/spring/shear data replay errors only require named `InvalidInput`; imposed-truss error rows exercise `InvalidInput` and `Unstable` through the solve and skip force recovery on error, so no direct `bar_forces_imposed` error replay. No full per-function error matrix. C-only null-pointer/panic/unknown statuses do not belong to the pure-Go core. |
| Go cgo: `go/cgo/framecgo_test.go` | Agreement replays the original 21 functions against pure Go in both types. Omits the 17 extensions and `check_slices` from that table; LDLT, `work_len`, model checks are called separately in `TestConcurrentCalls`. Fixed C helpers/version are not replayed. | Matches the three core error variants and argument name, and value tolerances; no full detail-struct comparison or required-null/panic/unknown replay. |
| WebAssembly: `wasm/tests/replay.mjs` | Requires records for every nonreserved exported function in both types, including all 38 spec functions, LDLT, `work_len` and `check_slices`. Reserved IDs 19/20 have no implementation and are skipped. No model-check or fixed C helper/version replay records. | Compares result bits, numeric status and input field. Does not compare the complete detail payload or require a record for every error kind per function. Null-pointer, panic and unknown-error cases are not supplied by the core fixture stream. |
| Python: `python/tests/test_replay.py` | Its explicit 41-name table covers every spec function plus LDLT, `work_len`, `check_slices`, in both types. No `truss_check`, `frame_check`, fixed error-helper or version records. | Compares bits, status, low-byte kind and name. Does not assert exception subclass, full detail struct, or per-function error completeness. No core-stream null-pointer/panic/unknown records. |
| Perl: `perl/t/10-replay.t`, `perl/t/lib/Replay.pm` | Both precisions and all nonreserved native-record functions are required; no model-check or fixed helper/version replay records. | Compares status, bits and core field, with signed-zero probes. No full detail payload, per-function variant requirement, or core-stream null-pointer/panic/unknown records. |
| MATLAB/Octave: `matlab/tests/test_replay.m` | All nonreserved native-record functions in both types; separately probes `truss_check`, `frame_check`, `error_kind`, `version`. `error_kind_name` is not replayed. | Compares bits, status and field; no complete detail payload or per-function error-kind count. No core-stream null-pointer/panic/unknown records. |
| Office.js Excel: `excel/tests/replay.test.ts` | All registered custom functions have native records, including all spec functions, LDLT, `work_len`, `check_slices`. Only f64 is exposed. Model checks and fixed C helpers/version have no custom-function replay. | Checks Excel `#NUM!` versus `#VALUE!`, collapsing `InvalidInput`/`NoValue` and the other statuses. Does not compare Rust error variant, input name, dof or full details; no null-pointer/panic/unknown fixture records. |
| Excel XLL: `excel-xll/tests/replay.c` | Requires success records for every nonreserved registered UDF. Skips all f32 records (f64 surface), IDs 19/20, and IDs outside the table. Model checks and fixed C helpers/version have no UDF replay. | Compares f64 result bits; errors collapse into Excel numeric/value categories as above. No variant/name/dof/detail comparison or per-function error requirement; no null-pointer/panic/unknown fixture records. |

No new binding cross-run on fresh points was added: D5.11 and exhaustive D5.12 remain SKIPPED. Native replay records come from the existing fixture-results generator, not from a logfile. No binding production code or replay test was edited.

### Follow-up validation

Final focused Rust verification: 24 passed, 2 explicitly ignored F1 regressions in each of std (4.82 seconds) and no_std host mode (4.65 seconds). Rust clippy and the generator's ruff checks pass. The full project gate result is recorded below after the final run.

Re-running `cargo test --offline --locked -j 2 --test sverif -- --ignored` reproduces both F1 failures, including the original two-thirds seed-derived input and expected entry 5. Regenerating the fresh table twice gives identical SHA-256. `fresh_inputs_are_exact_in_both_types_and_not_legacy_fixtures` additionally checks input exactness and absence from the two original fixture tables.


The full `tools/gate.sh` run passed all Rust checks (including std/no_std tests), C checks, Go static analysis/race tests/cross builds, WebAssembly bit replay, Python, Perl, MATLAB/Octave, Office.js Excel, and XLL cross-build/lint. It exited 1 at the final XLL Wine harness; **it did not print `GATE GREEN`**. The initial default-cache attempt stopped at Staticcheck's read-only cache. The complete subsequent run used writable `target/cache`, `target/runtime` (mode 700), and `target/cache/golangci-lint` via `XDG_CACHE_HOME`, `XDG_RUNTIME_DIR`, and `GOLANGCI_LINT_CACHE`, with `GOMAXPROCS=2`.

Wine 10.0 still attempted to create `/run/user/1000/wine/server-…` on a read-only filesystem. Retrying the exact built harness with both a short writable temporary `XDG_RUNTIME_DIR` and `TMPDIR` gave the same error. A user-namespace capability probe failed with `Operation not permitted` on `uid_map`. No checks were disabled, no protected runtime path was modified, and `tools/gate.sh` remains unchanged. D7.8 therefore remains SKIPPED for this execution environment. The remaining validation is the gate's exact final Wine command: `wine target/xll/harness.exe target/xll/ricemath_frame.xll target/xll/fixture_results.tsv tests/fixtures`, with the gate's Wine prefix/debug/DLL-override environment. It requires an environment where Wine can create its runtime server directory.

## Recheck 1 (FRAME-SVERIF-4-RECHECK-1)
Base commit 5f056f4. `tests/sverif.rs` holds no `#[ignore]` any more: the fix row FRAME-SVERIF-FIX-1-FEF-COUPLE-CANCELLATION removed both. `cargo test --offline --test sverif -- --include-ignored` gives 26 passed, 0 failed, 0 ignored (3.28 seconds).

### F1: closed
Evidence: couple_near_a_third_keeps_digits and couple_near_two_thirds_keeps_digits pass against the oracle digits of tools/sverif/fresh_points.py. D2.6 and D3.11 are now yes.

### F2: still open (grade B)
These statements stay SKIPPED, each with its reason:
- D2.24: no fresh SPD residual sweep of the LDLT solver.
- D4.1, D4.2: no full eigenvalue or rank test.
- D4.20: no cross-build bit comparison.
- D5.11, D5.12: no binding cross-run on fresh points.
- D7.8: the Wine XLL harness cannot create its runtime directory in this environment.

Other SKIPPED rows of the table that the FIX-2 section does not supersede were not rechecked in this row. No code was changed in this row.

## Recheck 2 (FRAME-SVERIF-FIX-R2-1-REMAINING-SKIPPED)
Base commit e768435. Tests only; no source code of the crate changed.

| Statement | Result |
|---|---|
| D2.24 | yes: `ldlt_residual_sweep_on_fresh_spd_matrices` solves 20 fresh SPD systems (3 to 6 unknowns, points `ldlt_spd` of tools/sverif/fresh_points.py with exact integer solutions) in f64 and f32; the residual stays within 64 n eps sum|A x|. |
| D4.1, D4.2 | yes: `member_stiffness_rank_is_size_minus_three` computes the rank (complete pivoting, relative tolerance 1e-10) of the 6 by 6 member matrix at 19 lengths: rank 3 = 6 - 3. |
| D4.20 | partly: the sweep above compares the bits of two calls of the solver on each fresh system (yes). A cross-build bit comparison stays SKIPPED: only one build runs in this session. |
| D5.11, D5.12 | SKIPPED: no binding cross-run tool exists in this environment for fresh points. |
| D7.8 | SKIPPED: the Wine XLL harness cannot create its runtime directory on the read-only sandbox filesystem. |

`tools/gate.sh` was not run to the end in this session (it needs tools that this sandbox lacks); `cargo test --offline --test sverif` gives 28 passed, 0 failed.

SVERIF: B 2026-12-06 e768435

## Recheck 3 (FRAME-SVERIF-4-RECHECK-2)
Base commit 98cfc4d. Tests only; no source code of the crate changed. `tests/sverif.rs` holds no `#[ignore]`; `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored.

| Statement | Result |
|---|---|
| D7.8 | yes: `bash tools/gate.sh` ran to the end in this session; the Wine XLL harness ran ("XLL: 41 registrations and UDF checks, 0 failures") and the last line is `GATE GREEN`. The earlier SKIPPED reason (no Wine runtime directory) no longer holds. |
| D4.20 | partly: the two-call bit repeatability is yes (see Recheck 2). The `std` against `no_std` bit comparison stays SKIPPED: no tool in the repository compares the bits of two builds on fresh points. |
| D5.11, D5.12 | SKIPPED: no cross-run tool exists that runs the bindings on fresh points of tools/sverif/fresh_points.py. The gate checks each binding on the fixtures only. |

The mpmath check with the sverif environment was not run in this session (the command was refused by the sandbox), so no fresh point was added. F2 stays open (grade B) for D4.20 (cross-build), D5.11 and D5.12.


## Recheck 3 (R3-1: cross-run of builds and bindings)

| Statement | Result |
|---|---|
| D4.20 | yes: test `std_and_no_std_builds_give_equal_bits_on_fresh_points` hashes the bits of 10 fresh points per function in f64 and f32 in the std build and in a nested `--no-default-features` build; the digests are equal. |
| D5.11 | partly: test `python_binding_gives_the_same_bits_as_the_crate_on_fresh_points` gives equal f64 bits for 10 fresh points of each of 5 functions through the Python binding. SKIPPED: the Go, Perl, Node, Octave, Excel and C bindings, and the functions with model arguments: no cross-run tool exists for them in this session. The Python test skips with a printed reason if the C library is not built. |
| D5.12 | partly: test `python_binding_gives_the_same_error_variant_as_the_crate` gives the same error variant for NaN and zero inputs. SKIPPED: the mechanism input for a binding, because the Python test does not build a model; other tests show that the crate gives Unstable for a mechanism. |

F2 stays open (grade B) for the SKIPPED parts named above.

SVERIF: B 2026-12-06 84e4399

## Recheck 4 (FRAME-SVERIF-4-RECHECK-3)
Base commit 5e099b3. Tests only; no source code of the crate changed. `tests/sverif.rs` holds no `#[ignore]`, so no test had to be turned on. `cargo test --offline --test sverif -- --nocapture` gives 32 passed, 0 failed, 0 ignored (6.49 seconds); without a built C library the two Python cross-run tests print `SKIPPED python: the C library target/release is not built`. After `cargo build --offline --release -p ricemath-frame-capi`, `cargo test --offline --test sverif -- --nocapture python` gives 2 passed with no SKIPPED line: the Python binding and the crate give equal f64 bits on the 50 fresh points and the same error variant for the NaN and zero inputs.

Oracle: `tools/sverif/fresh_points.py` run with `python3 -I` (mpmath 1.3.0) and with the sverif environment (mpmath 1.4.1) writes 9290 rows; both outputs have the SHA-256 `91f670c27424adc4dcf993101930ec78ac406e05b3183f68117bf100b4cce3e7`, equal to the committed table.

| Statement | Result |
|---|---|
| D4.20 | yes (see Recheck 3, R3-1): `std_and_no_std_builds_give_equal_bits_on_fresh_points` passes in this run. |
| D5.11 | partly: Python binding yes (run, not skipped, in this row). SKIPPED: the C, Go, Perl, Node (WebAssembly), Octave and Excel bindings, and the functions with model arguments for every binding: tests/sverif.rs has no cross-run for them. |
| D5.12 | partly: Python binding yes for NaN and zero. SKIPPED: the mechanism input through a binding, and the error variants of the other bindings: no cross-run test exists. |

Gate: `bash tools/gate.sh` with the default temporary folder exits 0 and its last line is `GATE GREEN`. With `TMPDIR` under `target/` only the Octave `test_pkg` fails (0 of 1), the cause recorded in the Gate section above: the package output folder must be outside the source tree.

### F2: still open (grade B)
Open for the SKIPPED parts of D5.11 and D5.12 above. No new finding: no check showed wrong code. Follow-up rows: docs/sverif/followups.md.

SVERIF: B 2026-12-06 5e099b3


## Open-findings repair (2027-01-01)

This section supersedes the remaining D5.11/D5.12 skips of Recheck 4. It assigns no
new grade. Historical results above retain their dates and their original limits.

`tests/sverif.rs` now compares the core with C, Python, pure Go, Perl, Node
WebAssembly, Office.js Excel and Octave. Each binding evaluates 10 distinct
fresh input sets for every one of the 38 functions covered by the independent
70-digit decimal generator: 380 calls per binding, with every returned binary64
entry compared bit for bit. All nine model functions are included, with nonzero
prescribed motion, imposed strain, axial stiffness, P-delta iteration and force
recovery. The inputs and reference file are unchanged; no fixture or tolerance
was edited. These comparisons test transport agreement; the independent oracle
continues to be checked separately by the existing fresh-point replay tests.

Each binding also receives nine edge calls: a free frame mechanism and NaN/zero
scalar inputs, including valid zero loads. Results and error variants both match
the core. Excel's public worksheet error codes merge some core variants; the test
checks its observable numeric/value error category. It does not claim that Excel
preserves distinctions its API deliberately combines. No unknown runner failure
is converted to success. Python's old retired-package import is corrected, and an
interpreter failure now fails its existing cross-run tests with stderr evidence.

The binding tests are `bindings::{c,python,go,perl,node,excel,octave}_all_spec_functions_match_fresh_core_bits`.
The dedicated late gate step runs them with mandatory artifact prerequisites;
ordinary Rust-only runs report a prerequisite skip until language artifacts exist.
Each runner is bounded to 45 seconds. The full gate is reserved for the factory
in this session; earlier `GATE GREEN` records are historical, not this head's result.

`docs/sverif/followups.md` records each retained finding's proof and explicitly
retains limits on wider historical statements. This repair neither certifies an
interactive Excel/XLL host nor invents upstream feature, citation or mutation data.

Focused validation on the repaired head: `cargo test --offline --locked -j 2 --test sverif`
passes 40 tests; `--no-default-features --test sverif` passes 39 tests.
`bindings::python_runner_failure_is_not_reported_as_a_passing_comparison` also
proves the silent-skip repair: temporarily restoring the old return-None behavior
makes that regression fail; restoring the repair makes it pass.
Rust Clippy, Python lint, spec/bibliography/page checks and fixture hashes pass.
The named-file `mw-test` wrapper collected zero tests in this environment, so its
result is not treated as evidence; the focused Cargo runs above executed the tests.

## Recheck 5 (FRAME-SVERIF-5-RECHECK-AFTER-THE-LAST-FIXES)

Date: 2027-01-01. Task base: b121320c32008fccbf22118f8cb9aa5b809f94ae.
The launcher checkout includes the merged repair at head
9804f8b9743287409968ccef96fc8f8a12f13ea3. This section supersedes earlier
statement dispositions; earlier commands and grades remain historical evidence.
No production code, reference values, tolerance, or definition of done is changed.

The first mandatory binding run on this fresh checkout exited 101: 33 tests
passed and seven failed their artifact prerequisite assertion. C, WebAssembly
and Octave artifacts had not been built. Those failures establish that mandatory
mode does not silently accept missing artifacts; they do not establish a numeric
failure. Subsequent checks and the final grade are recorded below.

The default isolated Python imports mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3.
The historical claims that numpy/scipy are unavailable do not apply here.
The current fresh-point generator uses 70-digit Decimal arithmetic, rather than
mpmath, so importing mpmath alone does not independently validate its values.

Initial independent checks: `python3 -I tools/check_specs.py` reports 17 specs,
38 functions, all implemented and consistent; `python3 -I tools/check_fixtures.py`
reports five matching files; `python3 -I tools/bibliography.py --check` reports
63 of 63 complete; `python3 -I tools/lint/check_fn_docs.py` passes section checks.
The last two are structural checks, not proof that source locators were read.

### Commands independently rerun

All Cargo commands below use `nice -n 10`, `--offline --locked` and `-j 2`.

| Command or inspection | Observed result |
|---|---|
| `RICEMATH_SVERIF_BINDINGS=1 cargo test --test sverif -- --nocapture` | After artifact builds: 40 passed, zero failed/ignored, 10.23 seconds; no prerequisite skips. |
| `RICEMATH_SVERIF_BINDINGS=1 cargo test --no-default-features --test sverif` | 39 passed, zero failed/ignored, 3.92 seconds. The cross-build test is std-only; it passed in the preceding run. |
| `cargo test --test edge_inputs --test properties --test element --test release --test fixed_end --test varying --test thermal --test diagram --test diagram_loads --test diagram_deflection --test truss --test frame --test p_delta --test geometric --test frame_prescribed --test truss_imposed --test semi_rigid --test timoshenko` | All 18 named suites passed; longest suite 0.34 seconds. Projection checks reside in `tests/thermal.rs`, not a separate projection target. |
| `cargo test --doc` | 137 passed, zero failed/ignored; total doctest execution and compilation 3.48 seconds. |
| `cargo test -p ricemath-frame-capi --lib --test replay --test threads --test mutants_1_checked_slices` | 32 unit tests, seven checked-slice regressions, two precision replays and one concurrent replay passed. Longest suite 0.78 seconds. |
| `pyright tools/sverif/cross_run.py`; `refurb tools/sverif/cross_run.py`; `ruff check --config tools/lint/ruff.toml tools/sverif/` | Zero type errors/warnings; Refurb exits 0; Ruff reports all checks passed. |
| `python3 -I tools/lint/check_lints.py` | Lint standard v1 passes with two existing baseline exceptions; none added. |
| `python3 -I tools/check_pages.py --self-test`; `python3 -I tools/check_pages.py`; `python3 -I tools/check_user_text.py`; `python3 -I tools/check_plain_words.py` | All pass; 38 function pages checked. |
| Fresh generator executed with its sole `Path.write_text` captured in memory and compared with the tracked bytes | 38 functions, 9,290 rows; identical SHA-256 `91f670c27424adc4dcf993101930ec78ac406e05b3183f68117bf100b4cce3e7`. No reference file written. |
| Header-only compilation via `cc -std=c99 -Wall -Wextra -Werror -Icapi/include -x c -fsyntax-only -` and `c++ -std=c++17 -Wall -Wextra -Werror -Icapi/include -x c++ -fsyntax-only -` | Both exit 0 for a translation unit including `ricemath_frame.h`. |
| `mw-test tests/sverif.rs` | Exits 1: zero tests collected. This is not numerical evidence; the explicit Cargo targets above actually execute the tests. |

Binding prerequisites were built with `cargo build --release -p ricemath-frame-capi`,
`cargo build --release -p ricemath-frame-wasm --target wasm32-unknown-unknown`,
and the gate's `mkoctfile --mex` command linking the native static library.
These are focused prerequisite builds, not a full gate run.

### Current statement table

Every D1–D7 statement is accounted for below. “Partial” preserves the exact
unproved portion; it does not mean a failed numerical comparison. “Yes” applies
to the finite checks described, not a universal proof for all possible models.
Test names without another path are in `tests/sverif.rs`.

| Statements | Result | Independent recheck evidence or remaining limit |
|---|---|---|
| D1.1 | yes | Fresh model dispatchers compile the public model types and work helpers; doctests execute `Frame::check`, `Truss::check`, `check_slices` and `work_len`. |
| D1.2 | no, stale contract | `src/error.rs` has the three named variants, but `NoValue` now has a `reason` field and the enum is non-exhaustive. The historical exact shape is obsolete (F2-DOC). |
| D1.3 | yes | `ldlt_residual_sweep_on_fresh_spd_matrices` executes both types; its doctest passes. |
| D1.4–D1.8 | yes for historical signatures | Fresh dispatchers compile and replay all 38 spec functions, including the extension functions, in both types. |
| D1.9 | partial | `check_specs.py` passes for its nine listed mechanics modules; source inspection shows its `MODULES` excludes later modules such as `frame3d`, `band`, `inclined` and generated forms. It does not prove the literal claim over every public function in `src/` (F2-DOC). |
| D1.10 | yes | `check_specs.py`: 17 implemented specs, 38 functions, all consistent. |
| D1.11 | yes for stub absence | Literal search over `src`, `capi/src`, `wasm/src` finds no `todo!`, `unimplemented!` or `unreachable!`. “not yet served” in the wasm status documentation describes reserved IDs, not an implementation stub. |
| D1.12, D1.13 | yes for the 38 functions | `every_spec_function_has_fresh_points`, compiled dispatchers and both-precision fresh replays pass; public doctests compile their documented paths. |
| D1.14 | no, stale scope | `src/frame3d.rs`, `src/band.rs`, `src/inclined.rs` expose implemented APIs expressly excluded by this historical statement. No function is removed to satisfy obsolete scope prose (F2-DOC). |
| D1.15 | limit, grade B | Upstream feature inventory cannot be read under the explicit repository prohibition on reading another frame-analysis library. No upstream feature claim inferred (F2-SOURCE). |
| D1.16 | partial, superseded contract | Both build modes pass. `Cargo.toml` includes `libm` and the owner-permitted `num_core`; `src/lib.rs` forbids unsafe outside the separately permitted SIMD feature. The historical unconditional one-dependency/unsafe sentence is obsolete (F2-DOC). |
| D2.1, D2.3, D2.5, D2.8, D2.9, D2.14, D2.17, D2.20, D2.21 | yes for fresh decimal/property checks | Fresh replays cover 20 calls per function in both types; release, thermal, geometric, semi-rigid and Timoshenko focused suites pass. |
| D2.2, D2.4, D2.6, D2.7, D2.10–D2.12 | partial | Decimal references and focused fixture/property replays pass. The current fresh generator imports neither numpy nor scipy; no new fresh-point route X quadrature/matrix campaign is established by its reproducibility or by binding equality (F2-ROUTES). F1's couple regressions pass. |
| D2.13, D2.15, D2.18, D2.19, D2.22, D2.23 | partial | Fresh one-member models and existing model fixture/property tests pass. They do not establish all specifically requested fresh topology/hinge/spring cases using a separate numpy/scipy solve or iteration (F2-ROUTES). |
| D2.16 | yes for tested closed forms | `tests/frame.rs::cantilever`, `tests/diagram.rs::deflection_endpoints_and_fixed_beam_midpoint` and fresh structural/property checks pass. |
| D2.24 | partial | `ldlt_residual_sweep_on_fresh_spd_matrices` passes 20 systems in both types. Its source and generator restrict n to 3–6, not the requested n through 12; no numpy fresh solve is performed (F2-ROUTES). |
| D2.25 | partial | Both types pass the fresh bound of 16 times `(eps*scale+tiny)`; no per-function remeasurement against the published accuracy-table maxima is produced (F2-ROUTES). |
| D3.1–D3.4 | partial | `nan_and_infinity_name_the_input`, `non_positive_section_values_rejected`, module-specific argument-order tests and the ten `edge_inputs` sweeps pass. The general sweep checks no panic/no NaN output, not every exact error variant, argument name or precedence in both types (F2-EDGES). |
| D3.5, D3.6 | partial | Range-end and section-outside tests and section fixtures pass. These sampled checks do not enumerate every signature/range endpoint in both types (F2-EDGES). |
| D3.7, D3.14 | yes for reachable overflow | `overflow_gives_no_value`, `tests/diagram.rs::nonfinite_results_are_no_value`, release overflow and geometric extreme-length checks pass. |
| D3.8, D3.9 | yes for specified fixture cases | `tests/element.rs` replays f32/f64 fixtures covering huge lengths/endpoints and tiny truss spacing; fixture hashes pass. This is fixture-based evidence, not an extra fresh extreme sweep. |
| D3.10 | yes | `equal_end_points_rejected` and element error tests pass. |
| D3.11, D3.12 | yes for sampled cancellation cases | F1 regressions, fresh couple/point/section checks and fixed-end/varying/section fixture suites pass. |
| D3.13 | partial | Plain frame/truss mechanisms, the imposed-strain/P-delta fixtures and seven binding mechanism calls pass. This is not a complete fresh error-reachability inventory for all six listed entry points (F2-EDGES). |
| D3.15 | partial | Frame/truss slice-error tests, prescribed fixtures and C model boundary tests pass. Complete per-slice first-error enumeration for every model entry point is not established (F2-EDGES). |
| D3.16 | yes | `solver_work_lengths_and_iteration_edges` and `truss_work_boundaries` pass. |
| D3.17, D3.18 | partial | Model edge sweeps, zero-load cases and existing fixtures pass; exhaustive support-merging and empty-slice semantic/error assertions are not established by the no-panic sweeps (F2-EDGES). |
| D3.19 | yes for sampled translation | `mirror_rotation_reversal_and_independent_superposition` and far-origin fixture replays pass. |
| D3.20 | partial | `solver_work_lengths_and_iteration_edges` and P-delta tests pass the stated sampled invalid iteration/tolerance, nonconvergence and instability cases; a dense near-limit sweep is not present (F2-EDGES). |
| D3.21–D3.23 | yes | `free_prescriptions_and_loaded_double_release`, fresh spring condensation and `tests/semi_rigid.rs::spring_references_and_limits` pass. |
| D4.1 | partial | `member_stiffness_rank_is_size_minus_three` and `stiffness_rigid_modes_energy_and_load_properties` pass. Rank and sampled positive energy do not replace the requested independent eigenvalue check (F2-EDGES). |
| D4.2 | yes | Rigid translations/rotation and rank checks pass for the sampled matrices. |
| D4.3–D4.5 | yes | Solver/member equilibrium, distributed-load resultants and split uniform loads pass in sverif, frame, truss and fixed-end suites. |
| D4.6–D4.10 | yes | Mirror/reversal/rotation/superposition and scaling properties pass; tests state finite tolerances. |
| D4.11–D4.13 | yes for tested stations | Section derivative/jump/end-value and curvature/sign tests pass, along with the two section extension suites. The derivative route is finite difference, not a new scipy calculation. |
| D4.14–D4.19 | yes for sampled properties | Cantilever scaling, geometric/axial stiffness, Timoshenko limit, prescribed motion and thermal/strain checks pass in the named focused suites. |
| D4.20 | yes | Repeated-call bits and `std_and_no_std_builds_give_equal_bits_on_fresh_points` pass; actual nested no_std build digest matches std (`1d465768bea532f9 390`). |
| D5.1 | partial | Generated header contains both precision declarations and mandatory C comparisons cover all 38 historical spec functions. A complete current public API/header bijection is not established by these calls (F2-BINDINGS). |
| D5.2–D5.4 | yes for tested boundary contracts | C unit tests and checked-slice regressions pass status kinds, exact details, null-pointer precedence, output preservation and release behavior in both types. Header constants agree. |
| D5.5 | partial | Header compiles as C99 and C++; the historical no_std archive symbol-exclusion assertion is not re-established by the std native artifact or the core no_std build (F2-BINDINGS). |
| D5.6 | partial | `node wasm/tests/check-types.mjs` reports three value exports and 53 function members. Fresh wasm error/result calls pass; this is not an exhaustive per-item error metadata audit (F2-BINDINGS). |
| D5.7 | yes | `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv` reports 8,158 fixture rows with equal bits after native records are generated by the existing wasm example. |
| D5.8, D5.9 | partial | Pure Go fresh calls pass; `nice -n 10 go test -p 2 -count=1 ./...` in `go/` passes the pure package (2.323 seconds) but explicitly reports no test files for cgo. The seven-surface fresh runner uses pure Go, not cgo, so fresh cgo equivalence is not proved (F2-BINDINGS). |
| D5.10 | partial | Python fresh calls and bad-import regression execute successfully. Exact `.pyi` completeness/error-subclass inventory is separate from these numerical tests (F2-BINDINGS). |
| D5.11 | yes for R4-1/R4-2/R4-3; partial literally | Seven mandatory binding tests execute 380 fresh calls each, all 38 historical functions, with exact f64 bits including model outputs. Other surfaces, cgo and later APIs are not included (F2-BINDINGS). |
| D5.12 | yes for R4 input set; partial literally | Each named surface executes the nine edge calls, including a frame mechanism. Excel exposes combined worksheet categories: `cross_node.mjs` maps `#NUM!` to InvalidInput and `#VALUE!` to Unstable. No NoValue edge is exercised there; error-category agreement is not preservation of all core variants (F2-BINDINGS). |
| D5.13 | yes for C concurrency | `capi/tests/threads.rs::tests::concurrent_replay` and both precision concurrent-detail unit tests pass. No stored-error state inferred from serial success alone. |
| D5.14 | partial | C checked-slice tests prove exact bounds/output lengths for their cases; a complete signature audit of every binding remains unproved (F2-BINDINGS). |
| D6.1, D6.2, D6.4, D6.9 | partial | Function-doc section, page and bibliography structure checks pass. These do not establish per-item units/ranges/precision descriptions against source text (F2-DOC). |
| D6.3 | partial | All 137 doctests pass with no ignored doctest; a passing total does not establish one executable example for every public function (F2-DOC). |
| D6.5 | limit, grade B | All 17 mechanics specs retain missing locators with `read: none`. PROVENANCE explicitly records no source text read; a bibliography structural pass cannot replace source-text evidence. The named book is not an admissible source under current rules (F2-SOURCE). |
| D6.6 | yes for inspected mechanics paths | Literal standard-name/clause search in `src`, `spec`, `tests`, `docs/methods` finds only the prohibition in crate docs; no design check or standard text introduced. This is a bounded inspection. |
| D6.7 | partial | Literal home/development-path search in core/binding source, specs and the verification documents finds only the search patterns in the historical DOD. This is not a repository-wide identity audit (F2-DOC). |
| D6.8 | no, stale documentation | PLAN scope cuts and later list, and README's final scope sentence still exclude P-delta, prescribed motion, 3-D and shear deformation despite implementations and passing doctests (F2-DOC). |
| D7.1, D7.2 | yes for registered fixtures | Five fixture/generator hashes match MANIFEST; spec checker verifies named fixture rows. Fresh sverif reference regeneration is independently byte-identical. |
| D7.3 | partial | Fresh generator uses Decimal and no crate/binding; binding comparisons intentionally use the core as transport reference. `properties` also compares independent algebra and solver implementations. No whole-repository ban on crate-derived expected values is claimed (F2-TESTS). |
| D7.4 | partial | No tolerance changed; fresh replay still enforces its documented bound and fixture suites pass. No complete per-test comparison to every spec bound/accuracy-table factor is established (F2-TESTS). |
| D7.5 | yes in verification suite | No ignored sverif test; mandatory mode rejects missing artifacts. Only Rust integration ignore found is the explicitly reasoned data-writing developer generator in `tests/plain_api_gen.rs`. |
| D7.6 | partial | Every 38-function spec has fixture/fresh rows and both-type replays. A complete per-function/per-variant error inventory is not enforced by `every_spec_function_has_fresh_points` (F2-EDGES). |
| D7.7 | partial | Existing mutation reports were inspected, not absent: `docs/mutants/1-diagram-linalg.md` records 18 caught/one equivalent of 19; report 8 explicitly says interrupted/manual verification; C report records 45 caught/14 unviable/one timeout. These are finite campaigns, not a complete current-head mutation result (F2-TESTS). |
| D7.8 | deferred to factory | Full gate prohibited by this session's explicit budget rule. Historical Wine/GATE GREEN evidence is retained as historical only; lint standard v1 passes now. No current-head GATE GREEN is asserted. |
| D7.9 | partial | Focused sverif suites take 10.23/3.92 seconds; external binding processes have 45-second bounds. No complete gate/test duration result is available in this session (F2-TESTS). |

The focused late gate step `bash tools/gate.d/95-sverif-bindings.sh` exits 0:
eight tests passed in 2.86 seconds, with no prerequisite skips. This is the
binding step only; it does not imply that the whole gate passed.
WebAssembly's type check and 8,158-row fixture replay pass. The Go package check
passes and explicitly reports no cgo test files; that absence is retained below.

### F1: closed (former grade C)

Both `couple_near_a_third_keeps_digits` and
`couple_near_two_thirds_keeps_digits` pass in std and no_std. `fresh_fef_couple`
also passes against regenerated independent decimal values. No ignore is used.
This closes the numerical finding, without claiming every part of D2.6's
additional scipy route is complete.

### F2-R4: closed (former grade B, named binding repairs)

The three follow-up repair groups R4-1, R4-2 and R4-3 are independently confirmed
by `bindings::{c,go,perl,node,excel,octave,python}_all_spec_functions_match_fresh_core_bits`
in mandatory mode. Each evaluates 380 fresh function calls and nine edge calls;
all model-taking functions and the mechanism are included. The Python runner
failure regression passes. The prior missing-runner reason is closed for these
seven surfaces and this input set. Wider literal statements retain their limits.
The historical cross-build reason is also closed by the actual two-build digest
test, and the missing-SPD-sweep reason is closed for n = 3–6 only.

F2's earlier blanket grade B hid several different claims. The remaining parts
are separated below without changing the original DOD. In particular, its own
grading hint assigns C to an unclosed D3/D4 verification gap. No failed formula
comparison, wrong sign or wrong binding value was observed in this recheck;
there is no evidence for a numerical D or F finding.

### F2-EDGES: open (grade C)

D3.1–D3.6, D3.13, D3.15, D3.17, D3.18, D3.20, D4.1 and D7.6 retain the precise
coverage gaps in the table. In `tests/edge_inputs.rs`, `run` permits any `Err`
and checks accepted results for NaN; `sweep` therefore cannot prove each exact
variant, name and precedence. Targeted tests supply valuable but incomplete
assertions. Rank three and positive sampled energy do not establish the specified
independent eigenvalue check. All existing focused tests pass; the remaining
finding is a missing proof, not a demonstrated mechanics failure. This grade C
part determines the report grade under the unchanged DOD rubric.

### F2-ROUTES: open (grade B)

The requested fresh numpy/scipy routes and topology coverage are not established
for the partial D2 rows, and LDLT's fresh systems stop at n = 6 rather than 12.
The generator source and exact-byte regeneration show Decimal route O; they
cannot be relabelled route X. NumPy and SciPy are installed, so missing packages
are no longer a valid reason. Published accuracy-table factors were not newly
remeasured. Retain the historical B verification limit; no out-of-tolerance
formula result was found that would justify a D finding.

### F2-BINDINGS: open (grade B)

D5.1, D5.5, D5.6, D5.8–D5.12 and D5.14 retain their literal wider limits.
The runner covers seven surfaces and 38 historical functions; it is not an audit
of every later binding/API, cgo fresh calls, all error metadata, or no_std native
symbols. The Go command reports no cgo test files. Excel combines error categories
and the nine-call edge set lacks NoValue. This prevents promoting its successful
category comparisons into an unqualified same-variant claim.

### F2-DOC: open (grade B)

D1.2, D1.9, D1.14, D1.16 and D6.8 contain stale shapes or scope assumptions;
D6.1–D6.4, D6.7 and D6.9 have the narrower documentation evidence in the table.
Evidence includes the current Error enum, the spec checker's fixed module list,
implemented 3-D/band/inclined APIs, the owner-permitted dependency exception,
and PLAN/README scope exclusions. None requires altering working mechanics in
this verification-only task. Structural bibliography/doc checks are not a
per-item prose/source audit.

### F2-SOURCE: open (grade B)

D1.15 is a limit: the repository expressly forbids the upstream frame-library
reading needed for that requested feature inventory. D6.5 is a citation limit:
all 17 mechanics specs say `read: none` with missing locators and provenance says
no source text was read. The named book is outside the current admissible source
classes. Neither an unavailable/prohibited source nor a locator can be invented.
The original source-based request cannot be certified on the evidence permitted
here; this limit keeps grade B. A compliant future citation audit would need
admissible source material and honest read/locator records.

### F2-TESTS: open (grade B)

D7.3, D7.4, D7.7 and D7.9 retain the table's campaign limits. Existing mutation
reports are acknowledged, including their interrupted scan, equivalents and
timeout; ordinary test success does not establish a new complete mutation bar.
No new mutation campaign is requested or claimed by this recheck. D7.8 is left
for the factory because this session expressly prohibits the whole gate. That
pending execution is not itself a new mechanics defect or a reason to call this
documentation task unfinished.

The two report-integrity tests in `tests/sverif/report.rs` check that the current
table accounts for every original DOD statement exactly once and that the last
line's grade equals the lowest explicitly open finding grade. The grade test
first failed before this final assessment existed. The DOD was not edited.

The lowest open grade is C (F2-EDGES); all other open parts are B. Closing the
named repair rows therefore does not establish A for the entire historical DOD.

Final std validation after adding the report-integrity tests: 42 passed, zero
failed/ignored, in 6.54 seconds, with mandatory binding prerequisites. Final
no_std validation passes 41 tests, zero failed/ignored, in 4.10 seconds. Focused
Clippy, rustfmt, page/plain-word/user-text checks, spec consistency, fixture hashes,
bibliography and lint standard v1 all pass. The table-inventory test covers all
116 original statements; the grade-integrity test passes for the final C grade.

SVERIF: C 2027-01-01 b121320c32008fccbf22118f8cb9aa5b809f94ae
