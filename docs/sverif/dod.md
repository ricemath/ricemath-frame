SVERIF definitions of done, written from the inputs only, 2026-12-06, base 0a6dd0e

## Input limits

Read: PLAN.md (scope, design points G1 to G9, "Later, not in 0.1"), spec/ (17 files, header fields and range notes), PROVENANCE.md, the `pub use` lines of src/lib.rs, `pub fn` names of src/ (name filter only), the C header capi/include/ricemath_frame.h (macros and names), file names and class names of go/, go/cgo/, wasm/, python/ricemath_frame/.
Not read: function bodies, tests/, tools/oracle/, binding tests. Tests were not run.
Upstream sources: PyNite and McGuire, Gallagher and Ziemian are listed in PROVENANCE.md as "not read" and are not on the machine. SKIPPED: upstream function list of PyNite (no network, and the repository rule forbids reading it). Route X therefore means numpy (2.5.5) and scipy (1.18.1) only; the upstream names come from the catalog row STRUCT-3 (releases, springs, P-Delta, load combos, member results) and PLAN.md. Every PyNite feature outside PLAN.md is listed as "not in scope, upstream list unavailable".
Finding to check first: PLAN.md "Scope of release 0.1" lists 23 functions; the spec/ files and src/ hold more (sections D1.5 to D1.8). PLAN.md still calls P-Delta, prescribed displacements, Timoshenko and bindings "later" while specs say `implemented`. That is a doc finding at most (owner decisions D45, plans 13 and 41).
Checks use SVERIF-2 commands; "O" is the crate oracle (route O), "X" is numpy or scipy (route X). Fresh points are never taken from tests/fixtures/ or tests/data/.

## D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | The types `Bar`, `Member`, `Release`, `Support`, `NodalLoad`, `MemberLoad`, `Truss`, `Frame` and the functions `work_len`, `check_slices`, `Truss::check`, `Frame::check` exist and are public | PLAN.md scope table, model row | `cargo doc` item list; grep `pub struct\|pub enum\|pub fn` in src/model.rs |
| D1.2 | `Error` has exactly `InvalidInput { name, reason }`, `Unstable { dof }`, `NoValue` | PLAN.md G3 | read src/error.rs enum |
| D1.3 | `ldlt_solve` exists in `linalg` for `f32` and `f64` | PLAN.md scope, linalg row | `cargo test --doc` plus grep signature |
| D1.4 | The 5 root exports of `element` and `release` (`frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness`, `released_local_stiffness`, `released_fixed_end`) exist, are generic over `Float`, and match the spec signature text | spec/element.yaml, spec/release.yaml signatures | compare `pub fn` line with spec `signatures` field, script or read |
| D1.5 | Each of `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple`, `fef_linear`, `fef_axial_uniform`, `fef_axial_point`, `fef_thermal`, `local_load`, `projected_load` exists with the spec signature | spec/fixed_end, varying, thermal, projection | same as D1.4 |
| D1.6 | Each of `section_forces`, `section_deflection`, `section_forces_point`, `section_forces_linear`, `section_forces_couple`, `section_deflection_point`, `section_deflection_couple`, `section_deflection_linear` exists with the spec signature | spec/diagram*.yaml | same as D1.4 |
| D1.7 | Each of `truss_solve`, `bar_forces`, `truss_solve_imposed`, `bar_forces_imposed`, `frame_solve`, `member_end_forces`, `frame_solve_prescribed` exists with the spec signature | spec/truss*.yaml, frame*.yaml | same as D1.4 |
| D1.8 | Each of `frame_local_geometric_stiffness`, `frame_global_geometric_stiffness`, `frame_solve_with_axial`, `frame_solve_p_delta`, `spring_local_stiffness`, `spring_fixed_end`, `timoshenko_local_stiffness`, `timoshenko_global_stiffness` exists with the spec signature | spec/geometric, p_delta, semi_rigid, timoshenko | same as D1.4 |
| D1.9 | Every `pub fn` in src/ (except `check`, `check_slices`, `dofs`) is named in exactly one spec `functions` list | spec/ `functions` fields | script: set difference of `pub fn` names and spec lists must be empty |
| D1.10 | Every spec file has `status: implemented`; none has `planned` | spec/ `status` | `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.11 | No `todo!`, `unimplemented!`, `unreachable!` stub, or "not yet" error text in src/, capi/src, wasm/src | task rule D1 | `grep -rn 'todo!\|unimplemented!' src capi wasm go python` is empty |
| D1.12 | Module-level re-exports in src/lib.rs cover the PLAN.md function list; functions added later by spec rows are reachable at a documented path (module path or root) | src/lib.rs `pub use` lines | read lib.rs; a spec function reachable by neither path is a finding |
| D1.13 | Each function that a spec names for both number types compiles and runs for `f32` and `f64` | spec fixture fields (`values.tsv`, `values_f32.tsv`) | one call per function per type in a fresh test |
| D1.14 | PLAN.md items not in 0.1: 3-D frames, load combinations and envelopes, inclined supports, tapered members, banded or sparse storage, modal analysis have no public function | PLAN.md "Later, not in 0.1" | `pub fn` list has no such name |
| D1.15 | Upstream PyNite features not in PLAN.md (plates, meshes, 3-D, load combos, moment amplification) are named in neither the scope nor the later list: list them in the SVERIF-2 report | catalog row STRUCT-3; upstream list unavailable (see limits) | report note only |
| D1.16 | Library dependency list is `libm` only; `#![forbid(unsafe_code)]`; `no_std` without feature `std` | PLAN.md G2, AGENTS.md 1.5 | `cargo tree`; grep `forbid(unsafe_code)`; `cargo build --no-default-features` |

## D2 Formula correct

Tolerances are those of the spec `tolerance` fields and the PLAN.md accuracy table; SVERIF-2 reads them before drawing points.

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | `frame_local_stiffness` equals the Euler-Bernoulli matrix (EA/l, 12EI/l^3, 6EI/l^2, 4EI/l, 2EI/l) at 20 fresh points | spec/element.yaml formula | O at 60 digits; compare in the spec tolerance |
| D2.2 | `frame_global_stiffness` equals T^T k T for inclined members at fresh angles including vertical and near horizontal | spec/element.yaml | O plus X (numpy matrix product) |
| D2.3 | `truss_global_stiffness` equals EA/l times the direction outer product | spec/element.yaml | O |
| D2.4 | `released_local_stiffness` equals static condensation of `frame_local_stiffness` for each of the 4 release cases | spec/release.yaml | O; X with numpy Schur complement |
| D2.5 | `released_fixed_end` equals the condensed fixed-end vector for each of 4 release cases | spec/release.yaml | O |
| D2.6 | `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple` equal the exact integrals (qL/2, qL^2/12, and so on) at fresh load positions | spec/fixed_end.yaml | O; X scipy.integrate.quad |
| D2.7 | `fef_linear`, `fef_axial_uniform`, `fef_axial_point` equal their integrals for fresh trapezoids and positions | spec/varying.yaml | O; X scipy quad |
| D2.8 | `fef_thermal` equals EA alpha dT and EI alpha dTgrad / depth with the spec signs | spec/thermal.yaml | O |
| D2.9 | `local_load` and `projected_load` equal the rotation and projection of the spec at fresh angles | spec/projection.yaml | O |
| D2.10 | `section_forces` and `section_deflection` for full-span uniform load equal the closed form at fresh x | spec/diagram.yaml | O; X |
| D2.11 | `section_forces_point/_linear/_couple` equal the exact diagrams at stations before, at and after the load start | spec/diagram_loads.yaml, diagram_deflection.yaml | O; X scipy quad |
| D2.12 | `section_deflection_point/_couple/_linear` equal the exact deflection (double integral) at fresh x | spec/diagram_deflection.yaml | O; X |
| D2.13 | `truss_solve` displacements and reactions agree with numpy.linalg.solve on fresh trusses (triangle, Pratt, springs) | spec/truss.yaml | X; O for small cases |
| D2.14 | `bar_forces` equals EA/l (c du + s dv) | spec/truss.yaml | O from the displacements |
| D2.15 | `frame_solve` and `member_end_forces` agree with numpy.linalg.solve of the assembled system on fresh frames with hinges, springs, thermal and axial loads | spec/frame.yaml | X |
| D2.16 | Cantilever tip displacement is P l^3 / (3 E I) and fixed-end beam midspan is q l^4 / (384 E I) | spec/frame.yaml validation | O closed form at fresh numbers |
| D2.17 | `frame_local_geometric_stiffness` and the global form equal the consistent geometric matrix times N/l, at fresh N and l | spec/geometric.yaml | O |
| D2.18 | `frame_solve_with_axial` equals a solve of K + Kg built from the given axial forces | spec/p_delta.yaml | X |
| D2.19 | `frame_solve_p_delta` converges to the fixed point of K + Kg(N(u)) and matches the amplified-sway closed form of a column | spec/p_delta.yaml | X iteration; O closed form |
| D2.20 | `spring_local_stiffness` and `spring_fixed_end` equal the end-spring condensation; k to infinity gives the rigid matrix, k to 0 gives the release | spec/semi_rigid.yaml | O at the two limits and fresh k |
| D2.21 | `timoshenko_local_stiffness` and global equal the shear-deformable matrix with the shear parameter; limit of large shear stiffness equals Euler-Bernoulli | spec/timoshenko.yaml | O |
| D2.22 | `frame_solve_prescribed` equals a solve with moved supports (static condensation); zero values equal `frame_solve` | spec/frame_prescribed.yaml | X; bit compare |
| D2.23 | `truss_solve_imposed` and `bar_forces_imposed` equal the initial-strain and settlement solutions; zero inputs equal the plain functions bit for bit | spec/truss_imposed.yaml | X; bit compare |
| D2.24 | `ldlt_solve` residual `|A x - b|` is within the spec bound for fresh SPD matrices up to n = 12 | PLAN.md G7 | X numpy.linalg.solve |
| D2.25 | f32 results are within the PLAN.md accuracy table factor of the f64 results on the same fresh points | PLAN.md accuracy table | ratio of errors against O |

## D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | Each float input of each function returns `InvalidInput` naming that input for NaN | spec `validation` fields, PLAN.md G3 | table-driven script over the signature list |
| D3.2 | Same for positive and negative infinity | same | same |
| D3.3 | Inputs that must be positive (`e`, `a`, `i`, `l`, `depth`, `k`) return `InvalidInput` for 0, negative and subnormal-with-overflow cases; signs and zero for load values are accepted | range_note fields | per-input call |
| D3.4 | The first bad argument in the signature order is the one named | PLAN.md G3 | call with two bad arguments |
| D3.5 | Each `range_note` end is tested both sides: a = 0, a = l, a just inside, just outside; x = 0, x = l; b = l; a = b rejected for partial and linear loads | spec/fixed_end, varying, diagram*.yaml | fresh calls |
| D3.6 | Section functions at x just outside [0, l] return `InvalidInput` | spec/diagram.yaml | one call each |
| D3.7 | Largest finite value of an input that overflows an intermediate returns `NoValue` and not infinity or NaN | PLAN.md G3 | `f64::MAX`, `f32::MAX` calls |
| D3.8 | An `f32` call whose `f64` twin is finite (l = 1e13, end points 3e20 apart) either is finite and correct or gives `NoValue`; never a wrong finite value | spec/element.yaml range_note, PLAN.md G8 | compare with O |
| D3.9 | Member length uses `hypot`: end points 3e-25 apart give a correct length in f32 | spec/element.yaml, PLAN.md G8 | O |
| D3.10 | Equal end points return `InvalidInput` | spec/element.yaml | call |
| D3.11 | A load near an end (2^-12 l, 2^-20 l narrow) loses no digits | spec/fixed_end.yaml, varying.yaml | O at the spec tolerance |
| D3.12 | Section forces 2^-14 l from an end have no cancellation error | spec/diagram.yaml, PLAN.md G8 | O |
| D3.13 | `Error::Unstable` is reachable from `truss_solve`, `frame_solve`, `frame_solve_p_delta`, `frame_solve_prescribed`, `truss_solve_imposed`, and `ldlt_solve` with a zero pivot | PLAN.md G7 | mechanism models: no supports, a hinge node with all ends released |
| D3.14 | `Error::NoValue` is reachable from a public call (overflowing stiffness or a solve) | PLAN.md G3 | call |
| D3.15 | `Error::InvalidInput` names `nodes`, `bars`, `members`, `supports`, `loads`, `member_loads`, `work`, `disp`, `react`, `out` for a model with that slice bad, and `prescribed` for the prescribed functions | PLAN.md G3, spec/frame_prescribed.yaml | one bad model per name |
| D3.16 | `work` shorter than `work_len(n) = n (n + 1)` is rejected; exactly `work_len` is accepted | PLAN.md G2 | two calls |
| D3.17 | A support with both fixed and spring on one component is rejected; several supports at one node combine (fix OR, springs add) | PLAN.md G5 | models |
| D3.18 | Empty slices (zero members, zero loads) are handled without panic | PLAN.md G2 | call; no panic |
| D3.19 | A node far from the origin (1e8 offset) gives the same member results as the same model at the origin within the spec tolerance | spec/element.yaml, truss.yaml range_note | O |
| D3.20 | P-Delta: `max_iter` = 0 and `tol` = 0, negative or NaN are rejected; non-convergence at the buckling load gives `NoValue` or `Unstable` as the spec says | spec/p_delta.yaml | calls near the Euler load |
| D3.21 | Prescribed value nonzero at a free dof is rejected; at a spring-only dof also rejected | spec/frame_prescribed.yaml | calls |
| D3.22 | Semi-rigid springs at both extremes (1e-3 c and 1e12 c) are finite and match O | spec/semi_rigid.yaml | O |
| D3.23 | Release `Both` with load on a member gives M1 = M2 = 0 in `member_end_forces` | spec/frame.yaml validation | call |

## D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Local stiffness matrices are symmetric (exactly or within one rounding) and positive semi-definite with 3 rigid-body zero modes | spec/element.yaml | eigenvalues by numpy |
| D4.2 | Rigid-body motion gives zero end forces (k times rigid translation or rotation is 0 within tolerance) | PLAN.md G4 | property |
| D4.3 | Global equilibrium: sum of reactions plus applied loads is 0 for force and moment about the origin | spec/frame.yaml, truss.yaml validation | property on random models |
| D4.4 | Each member is in equilibrium from its end forces and its loads | spec/frame.yaml validation | property |
| D4.5 | Fixed-end forces of a uniform load satisfy V1 + V2 = q l and the moment equilibrium; the sum of partial loads equals the whole | spec/fixed_end.yaml | property over splits |
| D4.6 | Mirror symmetry: a mirrored model gives mirrored results (displacements and forces with the signs of G4) | PLAN.md G4 | property |
| D4.7 | Reversing start and end of a member changes end forces by the expected permutation and sign | PLAN.md G4 | property |
| D4.8 | Superposition: the result for loads A + B equals the sum of results (the solvers are linear) | PLAN.md scope cuts | property; tolerance 1e-9 relative f64 |
| D4.9 | Scaling: E times s gives displacements divided by s and the same forces for a statically determinate model | spec/frame.yaml | property |
| D4.10 | Rotation of the whole model by an angle rotates the results and keeps the invariants (axial force of a truss bar) | PLAN.md G4 | property |
| D4.11 | Section forces: dM/dx = V and dV/dx = -q by finite difference; continuity of M at a point load and a jump of V equal to P | spec/diagram_loads.yaml | property by scipy |
| D4.12 | Section values at x = 0 and x = l equal the member end forces with the sign convention of G4 | spec/diagram.yaml | compare |
| D4.13 | Deflection at the ends equals the end displacement; the deflection second derivative equals M / EI | spec/diagram_deflection.yaml | finite difference |
| D4.14 | Monotonic: the tip displacement of a cantilever decreases when I grows and is linear in the load | spec/frame.yaml | sweep |
| D4.15 | A positive axial force increases the lateral stiffness and a compressive one decreases it (P-Delta); N = 0 gives the linear result | spec/p_delta.yaml, geometric.yaml | sweep |
| D4.16 | Geometric stiffness is symmetric and linear in N | spec/geometric.yaml | property |
| D4.17 | Timoshenko tends to Euler-Bernoulli as shear stiffness grows; deflection is larger with shear | spec/timoshenko.yaml | sweep |
| D4.18 | Prescribed zero equals no prescription; a rigid support move of the whole model produces zero member forces | spec/frame_prescribed.yaml | property |
| D4.19 | A uniform temperature rise on a free determinate member gives zero stress; a settlement of a determinate truss gives zero bar forces | spec/thermal.yaml, truss_imposed.yaml | property |
| D4.20 | The same call twice gives the same bits (no hidden state), and `std` and `no_std` builds agree | PLAN.md G1, G2 | bit compare |

## D5 Bindings agree

Only surfaces present on the base are checked. A function that an open binding row will add is not a finding.

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C (capi/): the header declares the functions of D1.4 to D1.8 for `f32` and `f64` (88 `rm_frame_` names on the base); each public Rust function has one C name per type, or the gap is listed | capi/include/ricemath_frame.h | script: names against D1 list |
| D5.2 | C error codes: OK 0, INVALID_INPUT 1, UNSTABLE 2, NO_VALUE 3, NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6; each Rust `Error` variant maps to its code, with detail for the name and the dof | header lines 14 to 25 | C test calls for each variant |
| D5.3 | C: a null required pointer gives `NULL_POINTER` and never a crash; empty slices still need non-null pointers as the header says | header comments | call with null |
| D5.4 | C: release constants NEITHER 0, START 1, END 2, BOTH 3 map to the Rust `Release` variants | header | one call per value |
| D5.5 | C: the header compiles as C99 and as C++; solvers are absent from the no_std static library as the header says | header comment | compile; `nm` on the static library |
| D5.6 | wasm (wasm/): the JS module and `frame.d.ts` expose each public function; every error maps to a JS error with name and dof | wasm/js/frame.js, frame.d.ts | `wasm/tests/check-types.mjs` list against D1 |
| D5.7 | wasm: replay of fixtures within the route tolerance for f64 (f32 where exposed) | wasm/tests/replay.mjs | run script |
| D5.8 | Go pure (go/): each public function (files diagram.go, element.go, fixed_end.go, frame.go, frame_fns.go, linalg.go, projection.go, release.go, thermal.go, truss.go, varying.go) exists as `func [A-Z]...`; errors.go maps the three variants | go/*.go | grep `^func [A-Z]`; read errors.go |
| D5.9 | Go cgo (go/cgo/): exposes each C function with the same results as the pure Go package and maps C codes to Go errors | go/cgo/*.go | compare outputs on fresh points |
| D5.10 | Python ctypes (python/ricemath_frame/): `__init__.pyi` lists each function; `_errors.py` maps `FrameError` subclasses `InvalidInputError`, `UnstableError`, `NoValueError`, `NullPointerError`, `PanicError`, `UnknownError` | python/ricemath_frame/ | read stub and `_errors.py` against D1 |
| D5.11 | All bindings return the same value, to the bit for f64 where the same code runs and within the tolerance elsewhere, as the Rust crate on 10 fresh points per function | route tolerances | cross-run script |
| D5.12 | All bindings give the same error variant for the same bad input (NaN, 0, mechanism) | PLAN.md G3 | cross-run |
| D5.13 | Threads: separate calls with separate outputs in parallel give correct results (C header: no stored state) | header comment; python test_threads | one parallel run |
| D5.14 | No binding hides a limit: the work-slice length and the output sizes are the same as in Rust | PLAN.md G2 | read signatures |

## D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Each public item has a doc comment that states units (or "unit-neutral"), valid range, citation and the f32 rule | PLAN.md scope, owner decision D45; spec `citations` | `cargo doc` with `missing_docs`; read per item |
| D6.2 | Each function doc says whether it computes in f64 and rounds once (published f64 coefficients) or uses the caller's number type | owner decision D45 | read |
| D6.3 | Each public function has one example that compiles and passes | task rule D6 | `cargo test --doc` counts one per function |
| D6.4 | Doc and spec ranges agree (the doc range equals `range_note`) | spec `range_note` | script or read |
| D6.5 | No spec has a citation locator `missing` unless the spec says why; no invented locator | AGENTS.md citation rule; spec/truss.yaml shows `locator: "missing"` | grep `locator`; list the missing ones as doc findings |
| D6.6 | No design check, factor, table or clause of a standard (AISC, ACI, Eurocode, ASCE, ISO) appears in code, docs, specs or tests | PLAN.md "Pure mechanics", AGENTS.md 1.2 | `grep -rniE 'AISC|ACI 318|Eurocode|ASCE|clause' src docs spec tests` |
| D6.7 | Code, comments and docs name no build machine, development branch or absolute path | AGENTS.md 1.6 | grep for `/home/`, `task/` |
| D6.8 | PLAN.md and the README agree with the base: stale "later" sentences are listed | PLAN.md "Later, not in 0.1" against specs | read; doc finding |
| D6.9 | The bindings' docs (header comments, `.d.ts`, `.pyi`, Go doc) state units and range | task rule D6 | read |

## D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Fixture files in tests/fixtures/ match tests/fixtures/MANIFEST (hashes) | PLAN.md fixture rule, AGENTS.md 2 | `bash tools/gate.sh` manifest step |
| D7.2 | Each fixture row is made by a generator in tools/oracle, never by the crate | AGENTS.md 2 | read MANIFEST; compare generator names with the `fixture` fields of the specs |
| D7.3 | No test calls the crate to compute an expected value | task rule D7 | grep for the crate function inside an `expected` expression (read of sampled tests) |
| D7.4 | No test tolerance is wider than the spec tolerance or the PLAN.md accuracy table | spec tolerance fields | script: compare constants in tests/common/mod.rs with the table |
| D7.5 | No `#[ignore]` without a reason string; no skipped binding test without a reason | task rule D7 | `grep -rn '#\[ignore' tests src`; python and node skips |
| D7.6 | Every spec function has at least one fixture row or data row and one error test | spec `fixture` fields | count per function |
| D7.7 | Mutation testing meets the bar (surviving mutants listed with a reason) | plan row (mutants at the bar) | read the latest mutants report |
| D7.8 | `tools/gate.sh` exits 0 and its last line is `GATE GREEN`; lint standard v1 holds with no `#[allow]` or `# noqa` | CLAUDE.md, AGENTS.md | `bash tools/gate.sh` |
| D7.9 | No test is slower than 1 minute and the whole test run finishes in a bounded time | owner standing rules | `cargo test` timing |

## Grading hint for SVERIF-2

A: all D1 to D7 pass. B: only doc findings (D6, stale PLAN.md). C: a D3 or D4 gap with correct formulas. D: a D2 failure outside the spec tolerance. F: a missing function, a wrong sign or a wrong binding result.
