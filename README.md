# ricemath-frame

Linear elastic analysis of plane frames and trusses by the direct stiffness method, in Rust for `f32`
and `f64`: element stiffness matrices, member end releases (hinges), fixed-end forces of member loads
(uniform, partial, point, couple, linearly varying, axial, thermal), loads given in global axes, the
displacements and reactions of a truss or a frame with supports and springs, member end forces, and the
section forces and displacements along a member. `no_std`, no allocation (the solvers work in caller
slices), no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Pure mechanics, no design check

The crate computes a linear elastic model. It does **not** check a member, a connection or a deflection
against a design standard, and it holds no factor, table or clause of any standard. The results are only
as correct as the model and the loads you give. A qualified engineer must check every result that is used
for a structure.

## Status: 0.1 ready for the owner’s decision

All release 0.1 rows are complete. The owner decides whether to publish; nothing is on crates.io
yet, and the crate keeps `publish = false`. See the [release checklist](docs/release-checklist-0.1.md).

Every function is checked against mpmath at 60 digits and an independent second calculation at 100
digits, and against numpy and scipy in float64.

```rust
use ricemath_frame::element::frame_local_stiffness;

// Test numbers: E = 2e8 kN/m^2, A = 0.004 m^2, I = 8e-5 m^4, l = 4 m.
let k = frame_local_stiffness(2.0e8_f64, 0.004, 8.0e-5, 4.0).unwrap();
assert!((k[1][1] - 3_000.0).abs() < 1e-9); // 12 E I / l^3
```

Units: the crate is unit-neutral; give every quantity in one consistent set (for example kN and m).

## Solve a small truss

These are test numbers in consistent units, not material or section recommendations. A single
horizontal bar has E = 100, A = 2 and length 2. Its start is fixed; its end is restrained vertically
and carries a horizontal force of 10. The axial displacement is P l / (E A) = 0.1.

```rust
use ricemath_frame::{Bar, NodalLoad, Support, Truss, bar_forces, truss_solve, work_len};

let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
let bars = [Bar { start: 0, end: 1, e: 100.0, area: 2.0 }];
let supports = [
    Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
    Support { node: 1, fix: [false, true, false], spring: [0.0; 3] },
];
let loads = [NodalLoad { node: 1, force: [10.0, 0.0, 0.0] }];
let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
let mut work = [0.0; work_len(4)];
let (mut disp, mut react, mut forces) = ([0.0; 4], [0.0; 4], [0.0; 1]);
truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
bar_forces(&truss, &disp, &mut forces).unwrap();
assert!((disp[2] - 0.1).abs() < 1e-12);
assert!((react[0] + 10.0).abs() < 1e-12);
assert!((forces[0] - 10.0).abs() < 1e-12);
```

## Functions

Largest measured route O errors from [the validation report](docs/validation-report.json),
in units of `eps * scale + tiny`: `|result - oracle| / (eps * scale + tiny)`.
These are fixture maxima, not relative error percentages or bounds for every model.
The row-specific tolerance multiplier `k` is separate (see `PLAN.md`). All scalar inputs
are finite; the domains below abbreviate the specs in `spec/`.

| Function | What it gives | Domain | Method | f64 route O | f32 route O |
|---|---|---|---|---:|---:|
| `frame_local_stiffness` | Local Euler-Bernoulli frame stiffness | finite E, A, I, l > 0 | Closed form; successive divisions by l | 1.185e0 | 1.167e0 |
| `frame_global_stiffness` | Global Euler-Bernoulli frame stiffness | finite E, A, I > 0; distinct finite endpoints | Closed rotation of local stiffness | 1.977e0 | 1.431e0 |
| `truss_global_stiffness` | Global truss bar stiffness | finite E, A > 0; distinct finite endpoints | Direction cosines from hypot | 1.449e0 | 5.256e-1 |
| `released_local_stiffness` | Local stiffness with end hinges | finite E, A, I, l > 0; all four releases | Static condensation | 6.955e-1 | 8.018e-1 |
| `released_fixed_end` | Fixed-end forces with end hinges | finite l > 0 and fef; all four releases | Condensation with closed ratio vectors | 0.000e0 | 4.324e-1 |
| `fef_uniform` | Local fixed-end forces of uniform transverse load | finite w; finite l > 0 | Closed Hermite load integral | 9.375e-1 | 3.984e-1 |
| `fef_partial_uniform` | Local fixed-end forces of partial uniform transverse load | finite w; finite l > 0; 0 ≤ a < b ≤ l | Three-point Gauss-Legendre | 3.906e-1 | 6.531e-1 |
| `fef_point` | Local fixed-end forces of transverse point load | finite p; finite l > 0; 0 ≤ a ≤ l | Factored Hermite shape functions | 8.640e-1 | 8.320e-1 |
| `fef_couple` | Local fixed-end forces of a couple | finite m; finite l > 0; 0 ≤ a ≤ l | Hermite shape derivatives | 6.000e-1 | 1.300e0 |
| `fef_linear` | Local fixed-end forces of linearly varying transverse load | finite w1, w2; finite l > 0; 0 ≤ a < b ≤ l | Three-point Gauss-Legendre | 1.891e-1 | 3.132e-1 |
| `fef_axial_uniform` | Local fixed-end forces of uniform axial load | finite n; finite l > 0 | Equal end loads | 0.000e0 | 3.179e-1 |
| `fef_axial_point` | Local fixed-end forces of axial point load | finite p; finite l > 0; 0 ≤ a ≤ l | Linear axial interpolation | 0.000e0 | 0.000e0 |
| `fef_thermal` | Local fixed-end forces of temperature change and gradient | finite E, A, I, depth > 0; finite alpha, dt, dt_grad | Restrained thermal strain and curvature | 6.827e-1 | 5.958e-1 |
| `local_load` | Local components of global distributed load per member length | finite loads; distinct finite endpoints | Rotation by direction cosines | 5.556e-1 | 3.333e-1 |
| `projected_load` | Local components of vertical load per horizontal projected length | finite load; distinct finite endpoints | Projection then rotation | 8.333e-1 | 5.625e-1 |
| `section_forces` | Axial force, shear and bending moment at a station | finite q, w, n; finite l > 0; 0 ≤ x ≤ l | Equilibrium from start end forces | 0.000e0 | 0.000e0 |
| `section_deflection` | Axial and transverse displacement at a station | finite d, w; finite E, I, l > 0; 0 ≤ x ≤ l | Hermite plus fixed-fixed load deflection | 9.766e-1 | 7.851e-1 |
| `truss_solve` | Truss displacements and reactions with supports and springs | valid Truss; correctly sized work and output slices | Free-DOF assembly and LDL^T | 6.578e3 | 1.634e1 |
| `bar_forces` | Axial force of each truss bar | valid Truss; displacement and output lengths match model | Projected relative displacement times EA/l | 5.488e3 | 1.280e1 |
| `frame_solve` | Frame displacements and reactions with springs, releases and loads | valid Frame; correctly sized work and output slices | Condensed assembly and LDL^T | 3.590e1 | 5.691e1 |
| `member_end_forces` | Local end forces of each frame member | valid Frame; displacement and output lengths match model | Released stiffness times local displacement plus fef | 4.438e1 | 5.508e1 |


## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
