# SVERIF-2 report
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
