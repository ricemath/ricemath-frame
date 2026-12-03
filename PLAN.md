# PLAN: ricemath-frame

Status: all rows of release 0.1 are done. Release 0.1 is ready for the owner’s decision; the
owner decides and then publishes. Nothing is published; the crate keeps `publish = false`.

Plan row: STRUCT-3 (`ricemathplan/domains/struct-structural-architectural.md`): "2D then 3D
direct-stiffness frame/truss solver: releases, springs, P-Delta (second order), load combos, member
results". Risk: medium ("users will design with it"). Owner gate D13 / R4-7: pure mechanics only; this
crate holds no design-code content.

## Pure mechanics, no design check

The crate gives displacements, reactions and member forces of a linear elastic plane model. It does not
check a member, a connection or a deflection against any standard, and it holds no factor, table or clause
of any standard. README.md, the crate doc and AGENTS.md say so. An engineer checks the model, the loads and
every result that is used for a structure.

## Why the crate is still worth it (the plan row: "users will design with it")

1. No mature Rust frame solver exists; Python has PyNite (MIT) and anaStruct (LGPL, excluded).
2. `no_std`, `f32` and `f64`, no allocation (caller work slices), the same bits on every platform: for
   WASM calculators, embedded tools and bindings.
3. Every function is checked against mpmath at 60 digits and an independent second route at 100 digits
   (reversed node numbers, flexibility-based element matrices, quadrature), with fixtures as data.
4. Clean provenance: written from the mathematics; no code of another solver read; risk handled by the
   pure-mechanics rule, explicit mechanism errors (`Unstable`) and the statement above.
5. The small closed-form parts (fixed-end forces, releases, section results) are useful on their own.

## Scope of release 0.1 (decisions the owner can change)

Linear elastic, small displacements, plane (2-D), Euler-Bernoulli members (no shear deformation). For
`f32` and `f64`, `no_std`, no allocation, no unsafe code. Unit-neutral: one consistent set of units.

| Module | Functions | Row |
|---|---|---|
| `model` | types `Bar`, `Member`, `Release`, `Support`, `NodalLoad`, `MemberLoad`, `Truss`, `Frame`; `Truss::check`, `Frame::check`, `check_slices`, `work_len` | seed |
| `linalg` | `ldlt_solve` (dense LDL^T, pivot test) | seed |
| `element` | `frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness` | seed |
| `release` | `released_local_stiffness`, `released_fixed_end` | RELEASES |
| `fixed_end` | `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple` | FIXED-END-FORCES |
| `varying` | `fef_linear`, `fef_axial_uniform`, `fef_axial_point` | VARYING-AND-AXIAL-LOADS |
| `thermal`, `projection` | `fef_thermal`; `local_load`, `projected_load` | THERMAL-AND-LOAD-DIRECTION |
| `diagram` | `section_forces`, `section_deflection` | SECTION-RESULTS |
| `truss` | `truss_solve`, `bar_forces` | TRUSS-SOLVE |
| `frame` | `frame_solve`, `member_end_forces` | FRAME-SOLVE |

Scope cuts (from the plan row): 3-D frames, P-Delta (second order), load combinations (superposition by
the caller: the solvers are linear), prescribed support displacements, inclined supports, shear
deformation (Timoshenko), member loads in the section results other than full-span uniform loads, sparse
or banded storage, modal analysis (belongs to `ricemath-dynamics`). All later work.

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`. `sqrt` and `hypot` go through
  `libm`, so results are the same bits on every platform.
- G2. `no_std` without the default feature `std`. No allocation: the solvers take `work` (at least
  `work_len(n) = n (n + 1)` values for `n` degrees of freedom in all), `disp`, `react` and `out` slices.
  `#![forbid(unsafe_code)]`. Only dependency: `libm`.
- G3. Errors: `Error::InvalidInput { name, reason }` (the first bad argument in the order of the
  signature; a model gives the slice name: `nodes`, `bars`, `members`, `supports`, `loads`,
  `member_loads`, `work`, `disp`, `react`, `out`), `Error::Unstable { dof }` (a mechanism) and
  `Error::NoValue` (a result not finite in the type).
- G4. Axes and signs: global `X` right, `Y` up, counterclockwise rotations and moments positive. Local
  `x` from the start node to the end node, local `y` is `x` turned by +90 degrees. End vectors
  `[u1, v1, theta1, u2, v2, theta2]` and end forces `[N1, V1, M1, N2, V2, M2]` (forces on the member).
  Global degree of freedom `dofs_per_node * node + component`.
- G5. Supports: per node component fixed or on a spring (not both); several supports at one node combine
  (fix flags OR, springs add). A truss support has no rotation component. Reactions: fixed component =
  the force the support applies (from the element end forces minus the nodal loads), spring component
  `-k u`, free component 0.
- G6. Member loads are given as local fixed-end forces (`MemberLoad.fef`, for a member without
  releases); the functions of `fixed_end`, `varying` and `thermal` make them, and the frame solver
  condenses them with the member release (`release::released_fixed_end`). Several loads on a member add.
- G7. Solver: dense LDL^T of the free degrees of freedom (`linalg`), lower triangle, no pivoting. The
  pivot test `D[j] > 1024 eps A[j][j]` finds a mechanism (`Unstable` with the global dof). A node rotation
  without stiffness (all member ends at the node released and no rotational restraint) is a mechanism:
  release all but one member end at a hinge node.
- G8. Stable forms: `hypot` for the length (no overflow or underflow of `dx^2` in `f32`); divisions by
  `l` one at a time (no `l^3`); factored shape functions `eta^2 (1 + 2 xi)` with `eta = (l - x) / l`
  (no cancellation near an end); three-point Gauss-Legendre for distributed loads (exact for the
  polynomials, no difference of antiderivatives).

## Fixture layout

Each fixture row has the columns `function`, `args`, `error`, `o`, `scale`, `k`, `x`, `mono`, `group`.
`args` is a comma-separated list of the arguments as exact values of the type. The first argument of a
function with a vector or matrix result is the entry (`row * columns + column` of a matrix); the row value
is that entry.

| Function | args |
|---|---|
| element, fixed-end, section functions | `entry`, then the arguments in the order of the signature (`[T; 2]` points and `[T; 6]` vectors flattened) |
| `released_local_stiffness` | `entry, e, a, i, l, release code` |
| `released_fixed_end` | `entry, l, release code, fef (6)` |
| `truss_solve`, `bar_forces` | `kind, entry, n_nodes, n_bars, n_supports, n_loads, nodes (x, y), bars (start, end, e, area), supports (node, fix x, fix y, spring x, spring y), loads (node, fx, fy)` |
| `frame_solve`, `member_end_forces` | `kind, entry, n_nodes, n_members, n_supports, n_loads, n_member_loads, nodes (x, y), members (start, end, e, area, inertia, release code), supports (node, fix x, fix y, fix r, spring x, spring y, spring r), loads (node, fx, fy, mz), member loads (member, fef 6)` |

Codes: kind 0 `disp[entry]`, 1 `react[entry]`, 2 `bar_forces` `out[entry]` or `member_end_forces`
`out[entry / 6][entry % 6]`; release 0 `Neither`, 1 `Start`, 2 `End`, 3 `Both`; flags 0 or 1. The decoders
are in `tests/common/mod.rs` (`int`, `at`, `at2`, `release`, `truss`, `frame`, `pick`).

## Sources and validation routes

- Route O: mpmath at 60 digits of the closed forms (`tools/oracle/formulas.py`); for the structures the
  assembled stiffness equations solved by mpmath LU with partial pivoting, reactions `K u - P`.
- Route S (independent, 100 digits): the element matrices as `T^T k T` with `k` from the inverted
  cantilever flexibility and the direction from `atan2`; the released stiffness in its closed `3EI/l^3`
  forms; the released fixed-end forces by generic condensation; `mpmath.quad` of the load times the shape
  functions; the textbook point-load forms `P a b^2 / l^2`; derivatives of the expanded polynomials; minus
  the stiffness times the free thermal displacements; the deflection by double integration of the
  fixed-end moment; the structures with the node numbers reversed and the reactions from the element end
  forces. The generator stops when O and S differ by more than `1e-45` of the scale.
- Route X: numpy and scipy in float64 (matrix products, `numpy.linalg.solve`, `scipy.integrate.quad`),
  independent packages called for values (their code was not read), kept within `1e-9` of the scale.
- Route P: the column `mono` and the property tests of each test file (equilibrium, symmetry, rigid
  body motion, superposition, closed forms).
- The bound of each row: `|y - o| <= k (eps scale + tiny)`. `scale` is the sum of `|terms|` of the
  defining form for a closed form, and the largest `|o|` of the same output class (forces and
  translations, or moments and rotations) of the same structure for a solver. `k` is the smallest power
  of two at least 4 times the largest error of a float mirror of the stated method
  (`tools/oracle/mirror.py`) over the rows of one call, and at least 16 (solvers: up to 32768 for the
  ill-conditioned `mixed` truss in f64).
- Hard cases with rows: a point load at `2^-12 l` and `1e-6` from an end (the expanded shape function
  fails 3 f64 and 5 f32 rows); members with `l = 1e13` (the plain `l^3` overflows `f32`, 4 rows); end
  points at `3e20` (the plain length overflows `f32`, 36 frame rows) and at `3e-25` (it underflows, 32
  truss rows; the frame matrix overflows `f32` there: `NoValue`); a truss `1e6` from the origin; narrow
  partial loads; all four releases; mechanisms (`Unstable`) of a truss (a square without a diagonal) and
  of frames (a member released at both ends on pins; a pinned portal with released column bases); a
  slender frame (`EA l^2 / EI` about `1e11`); zero load (exact 0); a load on a support only.
- f32 rule: an argument not finite in f32 is `InvalidInput`; a result not finite in f32 is `NoValue`.
  The `mixed` truss is not in the f32 file (its pivot fails the test in f32: f32 is not fit for it).

## Accuracy table

Largest route O fixture errors from `docs/validation-report.json`, in units of
`eps * scale + tiny` (not percentages). These are measured maxima; each fixture row
has its own bound multiplier `k`, as described above.

| Function | f64 route O | f32 route O |
|---|---:|---:|
| `frame_local_stiffness` | 1.185e0 | 1.167e0 |
| `frame_global_stiffness` | 1.977e0 | 1.431e0 |
| `truss_global_stiffness` | 1.449e0 | 5.256e-1 |
| `released_local_stiffness` | 6.955e-1 | 8.018e-1 |
| `released_fixed_end` | 0.000e0 | 4.324e-1 |
| `fef_uniform` | 9.375e-1 | 3.984e-1 |
| `fef_partial_uniform` | 3.906e-1 | 6.531e-1 |
| `fef_point` | 8.640e-1 | 8.320e-1 |
| `fef_couple` | 6.000e-1 | 1.300e0 |
| `fef_linear` | 1.891e-1 | 3.132e-1 |
| `fef_axial_uniform` | 0.000e0 | 3.179e-1 |
| `fef_axial_point` | 0.000e0 | 0.000e0 |
| `fef_thermal` | 6.827e-1 | 5.958e-1 |
| `local_load` | 5.556e-1 | 3.333e-1 |
| `projected_load` | 8.333e-1 | 5.625e-1 |
| `section_forces` | 0.000e0 | 0.000e0 |
| `section_deflection` | 9.766e-1 | 7.851e-1 |
| `truss_solve` | 6.578e3 | 1.634e1 |
| `bar_forces` | 5.488e3 | 1.280e1 |
| `frame_solve` | 3.590e1 | 5.691e1 |
| `member_end_forces` | 4.438e1 | 5.508e1 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row. If
a row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `FRAME-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `element`, `model`, `linalg`, oracle, fixtures, stubs, specs, gate | - |
| RELEASES | `release` | - |
| FIXED-END-FORCES | `fixed_end` | - |
| VARYING-AND-AXIAL-LOADS | `varying` | - |
| THERMAL-AND-LOAD-DIRECTION | `thermal`, `projection` | - |
| SECTION-RESULTS | `diagram` | - |
| TRUSS-SOLVE | `truss` | - |
| FRAME-SOLVE | `frame` | RELEASES |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all functions in f64 and f32, model structs, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| FRAME-PYTHON-1 to -4 | Python package `python/ricemath_frame` (ctypes over the C library, all calls in f64 and f32), fixture replay, thread test, example, docs/python.md | C-LIBRARY-1 to -7 |
| FRAME-WASM-1 to -5 | WebAssembly `wasm/`: module with C ABI, all 41 calls, JavaScript wrapper `wasm/js/`, gate steps (types check, fixture replay, example), docs/wasm.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file(s) and spec file(s) and makes its own test file, so the
six rows without a dependency run in parallel on disjoint files. Only the seed and the report row edit
`src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md`,
`CHANGELOG.md` and `PLAN.md`.

## Later, not in 0.1

3-D frames; P-Delta and geometric stiffness; load combinations and envelopes; prescribed displacements
and inclined supports; shear deformation; tapered members; banded or sparse storage for large models;
member loads of any kind in the section results; a Python package, calculator pages and other
languages; the platform matrix. Design checks never in this crate (D13: separate crates, later).

## Not measured or not done in the seed

- No book was read: every citation is `read: none` with locator `missing`.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float
  mirror uses numpy's `hypot` and `sqrt`, the crate uses `libm`; the factor 4 covers the difference.
- `linalg::ldlt_solve` is public and has unit tests but no fixture rows of its own; the solver rows test
  it through `truss_solve` and `frame_solve`.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured; the dense solver is O(n^3).
