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

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the model types, the LDL^T solver, the element
stiffness matrices, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes
the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against mpmath at 60 digits and an independent second calculation at 100
digits, and against numpy and scipy in float64.

```rust
use ricemath_frame::element::frame_local_stiffness;

// Test numbers: E = 2e8 kN/m^2, A = 0.004 m^2, I = 8e-5 m^4, l = 4 m.
let k = frame_local_stiffness(2.0e8_f64, 0.004, 8.0e-5, 4.0).unwrap();
assert!((k[1][1] - 3_000.0).abs() < 1e-9); // 12 E I / l^3
```

Units: the crate is unit-neutral; give every quantity in one consistent set (for example kN and m).

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
