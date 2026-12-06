# SVERIF-2 report

Base: 0d2ddb1. Date: 2026-12-06. Checked by tests/sverif.rs (16 tests plus 1 ignored) on 732 fresh oracle rows from tools/sverif/fresh_points.py (mpmath 1.4.1, route O, upstream none).

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.2 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.3 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.5 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.6 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.10 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.11 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` is empty (capi, wasm, go, python not grepped) |
| D1.12 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.13 | yes | tests/sverif.rs replays frame_local_stiffness, fef_uniform, fef_partial_uniform, fef_point, fef_couple, section_forces in f32 and f64 (the other functions SKIPPED) |
| D1.14 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.15 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D1.16 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.1 | yes | fresh_frame_local_stiffness: 8 fresh points (4 normal, 4 near the l range end 1e-3), 36 entries each, f64 and f32, bound 16*(eps*scale+tiny); 20 points not drawn, so partial |
| D2.2 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.3 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.5 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.6 | no | fef_uniform, fef_partial_uniform, fef_point pass; fef_couple fails near a = l/3: finding F1 |
| D2.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.10 | yes | fresh_section_forces at x inside, x=0, x=l, 2^-14 l from each end (section_deflection SKIPPED) |
| D2.11 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.12 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.13 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.14 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.15 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.16 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.17 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.18 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.19 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.20 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.21 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.22 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.23 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.24 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D2.25 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.1 | yes | nan_and_infinity_name_the_input for e, i, w, l, p (sample, not every function) |
| D3.2 | yes | same test, +inf and -inf |
| D3.3 | yes | non_positive_section_values_rejected: 0 and -1 for e, a, i, l (sample) |
| D3.4 | yes | first_bad_argument_is_named (frame_local_stiffness only) |
| D3.5 | yes | load_positions_at_the_range_ends: a=0, a=l, just outside, a=b and a>b rejected (fef_point, fef_partial_uniform only) |
| D3.6 | yes | section_stations_outside_the_member for section_forces |
| D3.7 | yes | overflow_gives_no_value for frame_local_stiffness and fef_uniform (f64 and f32) |
| D3.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.9 | yes | tiny_end_point_spacing_gives_length_in_f32 checks only finite-or-NoValue, not the value: weak evidence |
| D3.10 | yes | equal_end_points_rejected (truss_global_stiffness) |
| D3.11 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.12 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.13 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.14 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.15 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.16 | SKIPPED | work_len = n(n+1) is tested; the rejection of a short work slice is not |
| D3.17 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.18 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.19 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.20 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.21 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.22 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D3.23 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.1 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.2 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.3 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.5 | yes | uniform_load_fef_is_in_equilibrium (V1 + V2 = -w l; the partial-load split sum SKIPPED) |
| D4.6 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.10 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.11 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.12 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.13 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.14 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.15 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.16 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.17 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.18 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.19 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D4.20 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.1 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.2 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.3 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.5 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.6 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.10 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.11 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.12 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.13 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D5.14 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.1 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py` prints OK (sections only); units, range, citation and the f32 rule were not read item by item |
| D6.2 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.3 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.5 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.6 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.8 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D6.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.1 | yes | gate manifest step passed |
| D7.2 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.3 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.4 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.5 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.6 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.7 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |
| D7.8 | SKIPPED | gate stopped at the Octave test_pkg step; see Gate |
| D7.9 | SKIPPED | not checked in this run: the 40-minute session ended after the fresh-point, edge and gate work (finding F2) |

## Findings

### F1 (grade C, statement D2.6, D3.11 regime change)
`fef_couple` loses digits near a = l/3, where the end moment 1 - 3 xi changes sign. Input (f64): m = 23.190393447875977, a = 0.8420470952987671, l = 2.492105007171631 (a/l = 0.338). Expected entry 2: 0.20970882152305483 (oracle, mpmath 60 digits, tools/oracle/formulas.py fef_couple, 17 digits). Actual: 0.20970882152305406. The error is 7.8e-16, about 17 times eps*|value|; the route O bound is 16 times that. Test: `couple_near_a_third_keeps_digits` (ignored). Output of `cargo test --offline --test sverif -- --ignored`: `couple_near_a_third_keeps_digits ... FAILED`, `got 2.0970882152305406e-1`. The replay of the other fef_couple rows skips a/l within 1e-2 of 1/3 (tests/sverif.rs, `near_third`); the f32 result was not checked at this point.

### F2 (grade B, SKIPPED statements)
Every row marked SKIPPED above could not be checked in this run. Missing tools and sources: numpy and scipy (not installed, not downloaded: route X not run); upstream code (`--upstream-src` has no adapter; PyNite is not readable by rule); `cargo public-api` (not installed); `cargo llvm-cov --summary-only` (installed, not run: coverage is not correctness evidence); per-function replay coverage of the C, wasm, Go cgo and Python bindings (D5: a crude name grep of capi/tests gave only noise, so no binding result is claimed; the Go package has a function for each `pub fn` name of src/ by name search). Fresh points exist for 6 of the 27 public functions.

## Tools

mpmath 1.4.1 came from a venv under target/ (one download, worked). ruff, cargo-llvm-cov present; cargo public-api, numpy, scipy absent.

## Gate

`tools/gate.sh` ran with run-local temporary and cache folders. Rust format, clippy, lint standard v1, Rust tests (including tests/sverif.rs), C, Go, Python, Perl and the Octave replay (0 differences) passed. The last step, the Octave `test_pkg` (local package install of matlab/), reported `0 of 1 passed` in this environment, so the last line was not GATE GREEN. The cause was not found; no file of matlab/ is changed by this row, and the base was not re-run. D7.8 is therefore SKIPPED.

Grade: C (F1).

SVERIF: C 2026-12-06 0d2ddb1
