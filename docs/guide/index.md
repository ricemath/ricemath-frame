# Guide to plane frame and truss analysis in Rust

Find the page for your plane frame or truss analysis task: displacements, reactions, member forces, stiffness matrices, fixed-end forces, shear force, bending moment and deflection by linear elastic mechanics. Units are any one consistent set of force and length units.

## What you can compute

- [Solve plane frames and trusses](solve-plane-frames-and-trusses.md): Find nodal displacements, support reactions, spring supports and member forces by the direct stiffness method.
- [Compute element stiffness and end releases](element-stiffness-and-end-releases.md): Build local and global stiffness matrices and add end hinges by static condensation.
- [Compute fixed-end forces from member loads](fixed-end-forces-from-member-loads.md): Turn uniform, partial, point, couple, varying, axial and thermal loads into fixed-end forces, and rotate or project distributed loads.
- [Compute beam section forces and deflection](beam-section-forces-and-deflection.md): Get axial force, shear force, bending moment and local displacement at a station on a member.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Use measured inputs (a value and a standard deviation) and get results with a standard deviation. Plain calls do not change.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Frame analysis, matrix structural analysis, joint displacements, support reactions, spring supports | `frame_solve` | [Solve](solve-plane-frames-and-trusses.md) |
| Member end forces, internal forces at member ends | `member_end_forces` | [Solve](solve-plane-frames-and-trusses.md) |
| Truss analysis, pin-jointed structure, joint deflection | `truss_solve` | [Solve](solve-plane-frames-and-trusses.md) |
| Bar forces, truss member axial force, tension or compression | `bar_forces` | [Solve](solve-plane-frames-and-trusses.md) |
| Mechanism, unstable structure, missing support | `Error::Unstable` | [Solve](solve-plane-frames-and-trusses.md) |
| Beam element stiffness matrix, Euler-Bernoulli, local or global axes | `frame_local_stiffness`, `frame_global_stiffness` | [Stiffness](element-stiffness-and-end-releases.md) |
| Truss element or axial bar stiffness matrix | `truss_global_stiffness` | [Stiffness](element-stiffness-and-end-releases.md) |
| Hinge, pin, moment release, static condensation | `released_local_stiffness`, `released_fixed_end` | [Stiffness](element-stiffness-and-end-releases.md) |
| Fixed-end moment, uniformly distributed load (UDL), partial UDL | `fef_uniform`, `fef_partial_uniform` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Concentrated load, point load, applied moment or couple on a member | `fef_point`, `fef_couple` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Fixed-end forces of many members in one call (Rust only) | `fef_uniform_batch`, `fef_point_batch`, `fef_couple_batch`, `batch_kernel` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Triangular, trapezoidal or linearly varying load | `fef_linear` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Axial member load | `fef_axial_uniform`, `fef_axial_point` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Temperature change, thermal gradient across depth | `fef_thermal` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Load in global axes on an inclined member, load per horizontal projected length | `local_load`, `projected_load` | [Member loads](fixed-end-forces-from-member-loads.md) |
| Shear force and bending moment diagram values, axial force along a beam (full-span uniform loads only) | `section_forces` | [Section results](beam-section-forces-and-deflection.md) |
| Beam deflection at a point, deflected shape (full-span uniform transverse load only) | `section_deflection` | [Section results](beam-section-forces-and-deflection.md) |
| Measured input with a standard deviation, result with a std_dev, warning near a limit | `fef_uniform_u` | [Uncertainty](numbers-with-an-uncertainty.md) |

These are pure mechanics results for a linear elastic, small-displacement, 2-D model, with no design check. See the [README](../../README.md#functions) for all inputs and units.
