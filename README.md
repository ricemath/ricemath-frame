# ricemath-frame

Compute plane frame and truss displacements, reactions and member forces by the direct stiffness method with Euler-Bernoulli beam elements in Rust.
For engineers and scientists using consistent force and length units.

## What you can compute

- [Solve plane frames and trusses](docs/guide/solve-plane-frames-and-trusses.md): nodal displacements, support reactions, springs and member forces.
- [Compute element stiffness and end releases](docs/guide/element-stiffness-and-end-releases.md): local and global stiffness matrices, hinges by static condensation.
- [Compute fixed-end forces from member loads](docs/guide/fixed-end-forces-from-member-loads.md): uniform, partial, point, couple, varying, axial and thermal loads; load projection.
- [Compute beam section forces and deflection](docs/guide/beam-section-forces-and-deflection.md): axial force, shear force, bending moment and local displacement.

The [guide index](docs/guide/index.md) maps common questions and synonyms to these pages.
The function index below covers the current API.

## Install and solve a plane frame

Release 0.1 is ready for the owner's publishing decision. Nothing is published yet;
`publish = false` remains set. Once the owner publishes, use this Cargo dependency:

```toml
[dependencies]
ricemath-frame = "0.1"
```

For a local checkout before publication, use a Cargo path dependency pointing to this repository.
The crate declares Rust 1.85 as its minimum version; that toolchain has not been tested here.

This cantilever example uses test numbers in kN and m: E in kN/m², area in m² and inertia in m⁴.
Its downward tip load gives a vertical tip displacement of −1/15 m.

```rust
use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, work_len};
let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
let members = [Member { start: 0, end: 1, e: 100.0, area: 2.0, inertia: 4.0, release: Release::Neither }];
let supports = [Support { node: 0, fix: [true; 3], spring: [0.0; 3] }];
let loads = [NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }];
let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
assert!(frame_solve(&frame, &mut work, &mut disp, &mut react).is_ok());
assert!((disp[4] + 1.0 / 15.0).abs() < 1e-12);
```

The example runs in [tests/doc_examples.rs](tests/doc_examples.rs).

## Function index

All functions below are re-exported at the crate root in [src/lib.rs](src/lib.rs).
The crate is unit-neutral. Here F means force, L means length and Θ means temperature difference:
for kN and m, E is kN/m², A is m², I is m⁴, distributed load is kN/m and moment is kN·m.
Rotations are in radians. Fixed-end and member-end vectors are `[N1, V1, M1, N2, V2, M2]`,
with force entries in F and moment entries in F·L. End displacements are
`[u1, v1, theta1, u2, v2, theta2]`, with translations in L and rotations in radians.
Stiffness entries map these displacement units to the corresponding force or moment units;
frame entries therefore have units F/L, F or F·L.

| Function | Returns, with units | Main inputs, with units | Note |
|---|---|---|---|
| `work_len` | Work slice length, dimensionless count | Total degrees of freedom n, count | n(n + 1); use sizes whose arithmetic fits usize. |
| `frame_local_stiffness` | Local 6×6 stiffness, F/L, F, F·L | E (F/L²), A (L²), I (L⁴), l (L) | Euler-Bernoulli element; no shear deformation. |
| `frame_global_stiffness` | Global 6×6 stiffness, F/L, F, F·L | E (F/L²), A (L²), I (L⁴), endpoints (L) | Rotates local stiffness to global axes. |
| `truss_global_stiffness` | Global 4×4 stiffness, F/L | E (F/L²), A (L²), endpoints (L) | Axial bar with pinned ends. |
| `released_local_stiffness` | Local 6×6 stiffness, F/L, F, F·L | E (F/L²), A (L²), I (L⁴), l (L), release | Static condensation of start, end or both hinges. |
| `released_fixed_end` | Released end forces (F, F·L) | l (L), release, fixed-end vector (F, F·L) | Condenses the load for the same releases. |
| `fef_uniform` | Fixed-end forces (F, F·L) | w (F/L), l (L) | Full-span transverse uniform load. |
| `fef_partial_uniform` | Fixed-end forces (F, F·L) | w (F/L), l, a, b (L) | Uniform transverse load on [a, b]. |
| `fef_point` | Fixed-end forces (F, F·L) | p (F), l, a (L) | Transverse point load at a. |
| `fef_couple` | Fixed-end forces (F, F·L) | m (F·L), l, a (L) | Applied couple at a. |
| `fef_linear` | Fixed-end forces (F, F·L) | w1, w2 (F/L), l, a, b (L) | Linearly varying transverse load on [a, b]. |
| `fef_axial_uniform` | Fixed-end forces (F, F·L) | n (F/L), l (L) | Full-span axial uniform load. |
| `fef_axial_point` | Fixed-end forces (F, F·L) | p (F), l, a (L) | Axial point load at a. |
| `fef_thermal` | Fixed-end forces (F, F·L) | E (F/L²), A (L²), I (L⁴), alpha (1/Θ), dt, dt_grad (Θ), depth (L) | Restrained temperature change and depth temperature difference. |
| `local_load` | Local distributed components [n, w] (F/L) | qx, qy (F/L), endpoints (L) | Global loads per member length, rotated to local axes. |
| `projected_load` | Local distributed components [n, w] (F/L) | qy (F/L of horizontal projection), endpoints (L) | Vertical load per horizontal projected length. |
| `section_forces` | [N, V, M] (F, F, F·L) | End forces (F, F·L), w, n (F/L), l, x (L) | Equilibrium at station x; full-span uniform loads only. |
| `section_deflection` | Local [u, v] (L) | End displacements (L, rad), E (F/L²), I (L⁴), w (F/L), l, x (L) | Hermite interpolation plus uniform transverse-load deflection. |
| `truss_solve` | Writes disp (L), react (F); returns () | Truss coordinates (L), E (F/L²), A (L²), forces (F), springs (F/L), work | Dense LDLᵀ solve; 2 degrees of freedom per node. |
| `bar_forces` | Writes axial forces (F); returns () | Truss with E (F/L²), A (L²), coordinates and disp (L) | Tension positive. |
| `frame_solve` | Writes disp (L, rad), react (F, F·L); returns () | Frame coordinates (L), E (F/L²), A (L²), I (L⁴), loads (F, F·L), springs (F/L, F·L/rad), work | Dense LDLᵀ solve; 3 degrees of freedom per node. |
| `member_end_forces` | Writes local end vectors (F, F·L); returns () | Frame with E (F/L²), A (L²), I (L⁴), coordinates (L), loads (F, F·L), disp (L, rad) | Includes member loads and moment releases. |

## Errors and input rules

The mechanics functions return `Result<_, Error>`; `work_len` returns a count directly.
`Error` is non-exhaustive, so a match needs a fallback arm.

- `Error::InvalidInput { name, reason }`: non-finite inputs, nonpositive E, A, I or length,
  invalid node indices, coincident endpoints, incompatible supports or incorrect slice lengths.
  Load magnitudes may be negative or zero. Point-load positions and section stations satisfy
  `0 <= a, x <= l`; distributed-load intervals satisfy `0 <= a < b <= l`.
  The first bad argument is reported in signature order; models report the slice name.
- `Error::Unstable { dof }`: a solver fails the positive-pivot test, for example when a support
  is missing or the structure is a mechanism. The reported dof is global.
- `Error::NoValue { reason }`: a computed value is not finite in the chosen float type.

`Truss::check` and `Frame::check` validate model data. A truss has no rotational support or load.
Springs must be finite and nonnegative; a component cannot be fixed and on a spring.
The solvers need work of at least `work_len(n)` values and displacement and reaction slices
of exactly n values. Force output slices match the number of bars or members.
A truss uses `[ux, uy]` per node; a frame uses `[ux, uy, rz]`.
Global X points right, Y points up, and counterclockwise rotations and moments are positive.
Local x points from start to end; local y is x turned by +90 degrees.
Member-end vectors give forces on the member. Section axial force is positive in tension;
section bending moment is positive when the local −y side is in tension.

Choose `f32` or `f64` through input types; both implement the sealed `Float` trait.
An input that is not finite in f32 is invalid; a non-finite f32 result gives `NoValue`.
The ill-conditioned mixed-truss fixture is excluded from f32 because its pivot test fails.
For `no_std`, set `default-features = false` on the Cargo dependency.
The library allocates nothing, uses caller-owned slices and calls `libm` for transcendental math.

**Pure mechanics, no design check.** The model is linear elastic, small-displacement and plane (2-D).
It does not check a member, connection or deflection against a design standard.
An engineer must check the model, loads and every result used for a structure.
3-D, P-Delta, prescribed support displacements and shear deformation are outside this release.
See [PLAN.md](PLAN.md) and [spec/](spec/) for scope, argument rules and methods.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 21 mechanics functions: f64 has 2,449 rows (63 error rows), and f32 has 2,353 (66 error rows).
Route O compares numerical results with mpmath at 60 digits; independent Route S at 100 digits checks the oracle during fixture generation.
Route X has 2,343 f64 rows and 2,244 f32 rows, using independent numpy/scipy float64 calculations; Route P tests properties such as equilibrium and superposition.
The report's `worst` is the largest measured `|result - oracle| / (eps * scale + tiny)`, not a percentage or a guarantee for every model; each fixture has its own bound multiplier k.
Error rows check error behavior; details and tolerance definitions are in [PLAN.md](PLAN.md), and the report omits standalone counts for model checks and `work_len`.

## C library

The unpublished C library `capi/` exposes every function with the bits of the Rust result in f64 and f32, models as C structs, and a no_std static library without model functions.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
See [docs/c-api.md](docs/c-api.md) for build, link and call instructions.

A pure Go port of every function is in `go/` (package `frame`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A Perl binding of the C library with FFI::Platypus is in `perl/`; it is not on CPAN. See [docs/perl.md](docs/perl.md).

## JavaScript and WebAssembly

The unpublished workspace member `wasm/` builds a WebAssembly module with a plain C ABI, and `wasm/js/` holds an ES module wrapper for Node and browsers.
Every number comes from the module; nothing is published.
See [docs/wasm.md](docs/wasm.md) for the build and the calls.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md).
## Python

The package `python/pyrmframe` binds the C library with `ctypes` (standard library only); every number comes from the C library.
Its PyPI package is `pyrmframe` (`pip install pyrmframe`): platform wheels with the C library inside.
See [docs/python.md](docs/python.md) for the setup, the calls and the example.

## Citations and licence

The [specs](spec/) record every citation as `read: none`, `locator: missing`.
They name the direct stiffness method and *Matrix Structural Analysis* by McGuire, Gallagher and Ziemian;
Hermite work-equivalent loads and interpolation; rotation and projected-load geometry;
and restrained thermal strain and curvature. No book, paper or design standard was read.
See [PROVENANCE.md](PROVENANCE.md) for permitted sources and their read status.

[NOTICE](NOTICE) records the validation packages mpmath, numpy and scipy (BSD-3-Clause);
the generator calls them for values, and their source code was not read.
The library dependency `libm` uses MIT OR Apache-2.0. No other solver's source was ported.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
