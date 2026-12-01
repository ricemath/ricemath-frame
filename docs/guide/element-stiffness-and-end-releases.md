# Compute element stiffness and end releases

Compute local or global Euler-Bernoulli beam stiffness matrices and moment releases (end hinges) by static condensation. With force F and length L units, frame stiffness entries are F/L, F or F·L; truss stiffness entries are F/L.

## Condense an end hinge and its load

```rust
use ricemath_frame::{Release, fef_uniform, frame_local_stiffness, released_fixed_end, released_local_stiffness};
let (e, area, inertia, l) = (100.0_f64, 2.0, 4.0, 2.0); // kN/m², m², m⁴, m
let rigid = frame_local_stiffness(e, area, inertia, l).unwrap();
let hinged = released_local_stiffness(e, area, inertia, l, Release::End).unwrap();
let load = fef_uniform(-10.0, l).unwrap(); // kN/m
let ends = released_fixed_end(l, load, Release::End).unwrap();
println!("rigid stiffness: {rigid:?}; hinged stiffness: {hinged:?}");
println!("released end forces [kN, kN, kN·m, kN, kN, kN·m]: {ends:?}");
assert!(hinged[5].iter().all(|value| *value == 0.0));
assert_eq!(ends[5], 0.0);
```

Use `frame_global_stiffness(e, area, inertia, start, end)` for a global matrix and `truss_global_stiffness(e, area, start, end)` for an axial bar. `Release::Neither`, `Start`, `End` and `Both` select the released rotational degrees of freedom.

## Inputs

| Input | Unit | Valid range; outside it |
|---|---|---|
| `e`, `area`, `inertia` | F/L², L², L⁴ | Finite and positive; otherwise `InvalidInput`. Truss stiffness needs no inertia. |
| `l` | L | Finite and positive; otherwise `InvalidInput`. |
| `start`, `end` | L | Finite coordinates and different endpoints; otherwise `InvalidInput`. |
| `fef` | F, F·L | All six entries finite, either sign; otherwise `InvalidInput`. |
| `release` | None | Any `Release` variant. |

Frame matrix order is `[u1, v1, theta1, u2, v2, theta2]`; translations are L and rotations radians. Truss matrix order is `[ux1, uy1, ux2, uy2]`. The fixed-end vector is `[N1, V1, M1, N2, V2, M2]`, with forces F and moments F·L acting on the member.

## Errors

`InvalidInput { name, reason }` identifies the first bad argument in signature order; correct that argument. `NoValue { reason }` means a computed result is not finite in the chosen float type; check scaling and consider f64. Match `Error` with a fallback arm because it is non-exhaustive. These element operations do not solve for model stability.

## Accuracy

[Measured report](../validation-report.json): largest route O errors, in `eps * scale + tiny` units:

| Function | f64 | f32 |
|---|---:|---:|
| `frame_local_stiffness` | 1.185e0 | 1.167e0 |
| `frame_global_stiffness` | 1.977e0 | 1.431e0 |
| `truss_global_stiffness` | 1.449e0 | 5.256e-1 |
| `released_local_stiffness` | 6.955e-1 | 8.018e-1 |
| `released_fixed_end` | 0.000e0 | 4.324e-1 |

These are fixture maxima, not percentages or a guarantee over all inputs; [PLAN](../../PLAN.md) defines scale and per-row bounds.

## Pitfalls

Local x points from start to end; local y is x turned +90 degrees. Use global matrices with global displacements. Condense both stiffness and load with the same release. `Frame.member_loads` takes unreleased fixed-end forces; the solver condenses them itself. A hinge gives zero moment at the released end; releasing every connection to a free node rotation creates a mechanism. Finite input does not ensure finite output in f32: very short members can overflow the frame matrix and give `NoValue`. The element spec includes lengths up to 1e13 and close endpoints at 3e-25 as fixture cases, not promised application limits.

## Related

[Solve models](solve-plane-frames-and-trusses.md), [compute member loads](fixed-end-forces-from-member-loads.md), [recover section results](beam-section-forces-and-deflection.md). [Element spec](../../spec/element.yaml) and [release spec](../../spec/release.yaml) give formulas and input rules.
