# ricemath-frame

This Rust crate calculates displacements, support reactions and member forces of plane frames and trusses.
It uses the direct stiffness method with Euler-Bernoulli beam elements.
It is for engineers and scientists who use consistent force and length units.
The model is linear elastic, small-displacement and plane (2-D).

- `no_std`: set `default-features = false` to remove the `std` feature.
- No allocation: all work memory is in slices that the caller owns.
- No unsafe code: the crate has `#![forbid(unsafe_code)]`.
- `f32` and `f64`: both types implement the sealed `Float` trait.
- One dependency: `libm` for transcendental math.
- Pure mechanics: no design check against a standard.

## Install

```sh
cargo add ricemath-frame
```

Or add this line to Cargo.toml:

```toml
[dependencies]
ricemath-frame = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.
The minimum Rust version that the crate declares is 1.85. This version is declared, not tested.

## Example

This cantilever uses test numbers in kN and m: E in kN/m², area in m² and inertia in m⁴.
The downward tip load gives a vertical tip displacement of −1/15 m.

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

A test in [tests/doc_examples.rs](tests/doc_examples.rs) runs this example.

## What you can calculate

- [Solve plane frames and trusses](docs/guide/solve-plane-frames-and-trusses.md): nodal displacements, support reactions, springs and member forces.
- [Compute element stiffness and end releases](docs/guide/element-stiffness-and-end-releases.md): local and global stiffness matrices, hinges by static condensation.
- [Compute fixed-end forces from member loads](docs/guide/fixed-end-forces-from-member-loads.md): uniform, partial, point, couple, varying, axial and thermal loads; load projection.
- [Compute beam section forces and deflection](docs/guide/beam-section-forces-and-deflection.md): axial force, shear force, bending moment and local displacement.

The [guide index](docs/guide/index.md) maps usual questions and synonyms to these pages.

## Function index

The crate root exports all these functions ([src/lib.rs](src/lib.rs)).
The crate has no fixed units. F is force, L is length and Θ is temperature difference.
For kN and m: E is kN/m², A is m², I is m⁴, distributed load is kN/m and moment is kN·m.
Rotations are in radians. Fixed-end and member-end vectors are `[N1, V1, M1, N2, V2, M2]`.
Their force entries are in F and their moment entries are in F·L.
End displacements are `[u1, v1, theta1, u2, v2, theta2]`, with translations in L and rotations in radians.
Stiffness entries change these displacement units to the related force or moment units.
Thus frame stiffness entries have the units F/L, F or F·L.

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

The mechanics functions return `Result<_, Error>`. `work_len` returns a count directly.
`Error` is non-exhaustive, thus a match needs a fallback arm.

- `Error::InvalidInput { name, reason }`: an input is not finite; E, A, I or a length is not positive;
  a node index is not valid; two endpoints are the same; supports are not compatible; or a slice length is incorrect.
  Load magnitudes can be negative or zero. Point-load positions and section stations satisfy `0 <= a, x <= l`.
  Distributed-load intervals satisfy `0 <= a < b <= l`.
  The error gives the first bad argument in signature order. For a model, it gives the slice name.
- `Error::Unstable { dof }`: a solver fails the positive-pivot test. Examples are a missing support or a mechanism.
  The dof is global.
- `Error::NoValue { reason }`: a calculated value is not finite in the selected float type.

`Truss::check` and `Frame::check` validate the model data. A truss has no rotational support or load.
Springs must be finite and not negative. A component cannot be fixed and on a spring at the same time.
The solvers need a work slice of at least `work_len(n)` values.
The displacement and reaction slices need exactly n values. Force output slices have one entry for each bar or member.
A truss uses `[ux, uy]` for each node. A frame uses `[ux, uy, rz]`.
Global X points right and Y points up. Counterclockwise rotations and moments are positive.
Local x points from start to end. Local y is x turned by +90 degrees.
Member-end vectors give the forces on the member. Section axial force is positive in tension.
Section bending moment is positive when the local −y side is in tension.

## Number types

Select `f32` or `f64` through the input types. Both implement the sealed `Float` trait.
An input that is not finite in f32 is not valid. A result that is not finite in f32 gives `NoValue`.
The f32 tests do not use the ill-conditioned mixed-truss fixture, because its pivot test fails in f32.
For `no_std`, set `default-features = false` on the Cargo dependency.
The library allocates nothing. It uses slices that the caller owns and calls `libm` for transcendental math.

**Pure mechanics, no design check.** The model is linear elastic, small-displacement and plane (2-D).
It does not check a member, connection or deflection against a design standard.
An engineer must check the model, the loads and each result that is used for a structure.
3-D, P-Delta, prescribed support displacements and shear deformation are not in this release.
[PLAN.md](PLAN.md) and [spec/](spec/) give the scope, the argument rules and the methods.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 21 mechanics functions.
For f64 it has 2,449 rows (63 error rows). For f32 it has 2,353 rows (66 error rows).
Route O compares the results with mpmath at 60 digits. An independent Route S at 100 digits checks the oracle during fixture generation.
Route X has 2,343 f64 rows and 2,244 f32 rows. It uses independent numpy/scipy float64 calculations.
Route P tests properties such as equilibrium and superposition.
The `worst` value of the report is the largest measured `|result - oracle| / (eps * scale + tiny)`.
It is not a percentage, and it is not a guarantee for each model. Each fixture has its own bound multiplier k.
Error rows check the error behavior. [PLAN.md](PLAN.md) gives the details and the tolerance definitions.
The report does not give separate counts for the model checks and `work_len`.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathframe`, Python 3.11 or later).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library (`capi/`) over this crate, with the bits of the Rust result in f64 and f32.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

```sh
npm install @ricemath/frame
```

The package `@ricemath/frame` is on npm. See [docs/wasm.md](docs/wasm.md).
The repository of this crate also contains a WebAssembly module (`wasm/`) with a plain C ABI and an ES module wrapper for Node and browsers.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `frame`, standard library only, `float32` and `float64`).
Status: complete, not yet published. Install: `go get ricemath.com/frame@latest`. Package page: https://pkg.go.dev/ricemath.com/frame. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`perl/`, with FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel (`excel/`) over the WebAssembly module.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows (`excel-xll/`).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`ricemath.frame`, one MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record every citation as `read: none`, `locator: missing`.
They name the direct stiffness method and *Matrix Structural Analysis* by McGuire, Gallagher and Ziemian.
They also name Hermite work-equivalent loads and interpolation, rotation and projected-load geometry,
and restrained thermal strain and curvature. No book, paper or design standard was read.
[PROVENANCE.md](PROVENANCE.md) gives the permitted sources and their read status.

[NOTICE](NOTICE) records the validation packages mpmath, numpy and scipy (BSD-3-Clause).
The generator calls them for values. Their source code was not read.
The library dependency `libm` uses MIT OR Apache-2.0. No source of another solver was ported.

Licence: **MIT OR Apache-2.0**, as [Cargo.toml](Cargo.toml) declares.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
