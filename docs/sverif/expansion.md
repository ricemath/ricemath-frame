# Expansion plan after release 0.1 (crate `ricemath-frame`, shelf row STRUCT-3)

This document writes no code. It scopes convenience, sibling and adjacent functions so that a later row
can start without more research.

Inputs read: PLAN.md (section "Later, not in 0.1"), spec/ (17 files), the `pub use` lines of src/lib.rs,
PROVENANCE.md. No network was used: `SKIPPED: upstream download (PyNite at a pinned version); PROVENANCE.md
lists PyNite as "not read" and gives no version, so nothing was read and no version is claimed.`
Rule for all rows: no upstream code is read or ported; the method is written from the mathematics, the
same as the 0.1 specs. GPL, LGPL, AGPL code, Numerical Recipes and Boost are never read.

Legend. Oracle route: O (mpmath, 60 digits), X (independent numpy or scipy), P (properties), as in spec/.
Size: rows of size m. A Rust function with spec, oracle and fixtures is 1 to 2 rows. Each done-bar binding
(C, wasm, Go, ctypes, pyo3) adds work: one more row per candidate, shared by the functions of one spec.
Licence of all textbook sources: copyright, method recalled, not read (`read: none`). The pinned versions
of mpmath, numpy and scipy are those of PROVENANCE.md (BSD-3-Clause).

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `member_geometry(a: [T;2], b: [T;2]) -> Result<[T;3], Error>` (length, cos, sin) | Users hold node coordinates, not the derived length and direction (frequent use; PyNite derives these inside its member class) | Mathematics; PyNite (MIT) named only, not read | O | 1 + bindings 1 | none |
| 2 | Convenience | `frame_solve_many(frame, cases: &[&[NodalLoad<T>]], work, disp, react) -> Result<(), Error>`: several load cases, one factorisation | Load cases share K; a user runs 5 to 20 cases (textbook topic: multiple load vectors, McGuire et al.) | Mathematics; book not read | O, X | 2 + 1 | none |
| 3 | Convenience | `section_forces_many(q, w, n, l, xs: &[T], out: &mut [[T;3]])` | A diagram needs 20 to 100 stations; a batch avoids per-call overhead in wasm and ctypes (frequent use) | Mathematics | O | 1 + 1 | none |
| 4 | Convenience | `fef_trapezoid_global(w1, w2, a, b, l, angle) -> Result<[T;6], Error>`: linear load in global axes (`fef_linear` takes local axes) | Wind and soil loads arrive in global axes on inclined members (frequent use; projection spec has uniform only) | Mathematics | O | 1 + 1 | none |
| 5 | Convenience | `section_envelope(q, w, n, l, steps) -> Result<[[T;2];3], Error>`: min and max of N, V, M along a member | Design checks read the extreme values, not a station list (frequent use) | Mathematics | O, P | 2 + 1 | none |
| 6 | Convenience | `frame_solve_combos(frame, cases, factors: &[T], ...)`: linear combination of case results | Load combinations are the first thing a structural user asks for; linear superposition of case displacements | Mathematics; PyNite (MIT) has load combinations, not read | O, X | 2 + 1 | owner decision: factors are inputs only, no code table (D13) |
| 7 | Sibling | `frame_local_stiffness_3d(e, g, a, iy, iz, j, l) -> Result<[[T;12];12], Error>` | PLAN.md: "3-D frames". Reason then: scope of the first release. Still holds: 3D is a second solver, not a small step | Mathematics; McGuire et al. (not read) | O, X | 3 + 1 | research: sign and axis convention to fix first; own spec of the 3D `Frame` model |
| 8 | Sibling | `frame_global_stiffness_3d(...)` and `frame_solve_3d(...)` | PLAN.md: "3-D frames". Same reason, still holds | same as 7 | O, X | 4 + 1 | candidate 7 |
| 9 | Sibling | `tapered_local_stiffness(e, a1, a2, i1, i2, l)` | PLAN.md: "tapered members". Reason then: constant section only. Still holds, but the closed form of a prismatic-in-pieces approximation is not exact | Mathematics (numeric integration of flexibility) | O (60-digit quadrature), X | 2 + 1 | research: exact versus n-piece form |
| 10 | Sibling | `frame_solve_banded(frame, ...)` | PLAN.md: "banded or sparse storage". Reason then: dense O(n^3) is enough for small models. Holds for 0.1; the user need appears above about 300 dofs | Mathematics (banded LDL^T) | X, P (equals dense bit-near) | 2 + 1 | `work_len` variant; node-numbering helper (candidate 11) |
| 11 | Sibling | `bandwidth_reduce(frame) -> Result<usize, Error>`: node renumbering (reverse Cuthill-McKee idea) | Companion of 10: without it a band solver is slow | Paper-level method (Cuthill and McKee 1969, not read) | P | 2 | candidate 10; research on a permissive description |
| 12 | Sibling | `section_forces_any(...)`: member loads of any kind in section results | PLAN.md: "member loads of any kind in the section results". 0.1 has point, linear, couple pieces in diagram_loads; this would take a load list per member | Mathematics | O, X (scipy quad) | 2 + 1 | none |
| 13 | Adjacent | `frame_buckling_factor(frame, ...) -> Result<T, Error>`: smallest load factor of K + lambda Kg singular | Users of P-Delta ask for the elastic critical load (textbook topic: stability, McGuire et al.). Owner crate: this one (STRUCT-3) | Mathematics; book not read | O (60-digit determinant bisection), X (scipy.linalg.eigh) | 3 + 1 | new tool: a small symmetric eigen routine in `linalg` |
| 14 | Adjacent | `frame_mass_consistent(rho, a, l) -> Result<[[T;6];6], Error>` and natural frequencies | Dynamics of the same frame (textbook topic). Owner crate: a dynamics crate, not STRUCT-3 | Mathematics | O, X | 3 + 1 | another crate; eigen routine of 13 |
| 15 | Adjacent | Cross-section properties (rectangle, I, box, circle: A, I, S, J) | Users must derive A and I before any call. Owner crate: a section-properties crate | Mathematics. Tables of rolled shapes (AISC or EN lists) have their own terms: owner check before any data file | O | 2 + 1 | owner check of data terms; another crate |
| 16 | Adjacent | Influence lines of reactions and section forces (Mueller-Breslau by solver) | Moving loads on beams (textbook topic) | Mathematics | O, X | 3 + 1 | candidate 2 |

Design checks (steel, concrete, timber) stay out of this crate (D13): separate crates, later.

## Items of PLAN.md "Later, not in 0.1" already done

P-Delta and geometric stiffness (p_delta, geometric), prescribed displacements (frame_prescribed) and shear
deformation (timoshenko) have specs with `status: implemented`. Inclined supports and load envelopes are
not in spec/: envelopes are candidate 5 and 6; inclined supports need an owner decision (not listed above).

## Draft specs

Drafts with `status: proposed` are in docs/sverif/proposed/. Each is in the form of the spec/ files.
They are not checked by tools/check_specs.py (that tool reads spec/ only).

## Ranked list (best use for size first)

1. `member_geometry` (docs/sverif/proposed/member_geometry.yaml): decide the name of the output tuple and whether zero length is `InvalidInput`.
2. `section_forces_many` (docs/sverif/proposed/section_forces_many.yaml): decide the out slice layout (row per station) and the error for a station outside [0, l].
3. `frame_solve_many` (docs/sverif/proposed/frame_solve_many.yaml): decide the `disp` and `react` layout for several cases and the work length.
4. `section_envelope` (docs/sverif/proposed/section_envelope.yaml): decide exact extremes (roots of V) versus station sampling.
5. `fef_trapezoid_global` (docs/sverif/proposed/fef_trapezoid_global.yaml): decide the sign convention of the global load (downward positive or not) and whether the inputs are (c, s) or an angle.
6. `frame_local_stiffness_3d` (docs/sverif/proposed/frame_local_stiffness_3d.yaml): decide the axis and sign convention and whether a 3D model is in this crate before any row starts.
7. `frame_solve_combos` (no draft): decide that factors are inputs and that no code table enters (D13).
8. `frame_buckling_factor` (no draft): decide the eigen routine and its place in `linalg`.
9. Candidates 9, 10, 11, 12 (no draft): decide each with the owner after the first release; reasons in the table.
10. Candidates 14, 15, 16 (no draft): decide the owner crate first.
