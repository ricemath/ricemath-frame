# Compute beam section forces and deflection

Compute beam axial force, shear force, bending moment and local displacement at a station using equilibrium and Hermite interpolation with a uniform-load deflection term. Force uses F, moment F·L and displacement L; this example uses kN and m with fixed ends.

## Evaluate the middle of a uniformly loaded beam

```rust
use ricemath_frame::{fef_uniform, section_deflection, section_forces};
let (e, inertia, l, w) = (100.0_f64, 4.0, 2.0, -10.0); // kN/m², m⁴, m, kN/m
let q = fef_uniform(w, l).unwrap(); // fixed-fixed beam, local end forces
let d = [0.0; 6]; // local [u1, v1, theta1, u2, v2, theta2], m and rad
let x = l / 2.0; // m from start
let forces = section_forces(q, w, 0.0, l, x).unwrap();
let displacement = section_deflection(d, e, inertia, w, l, x).unwrap();
println!("[N, V, M] [kN, kN, kN·m]: {forces:?}; [u, v] [m]: {displacement:?}");
assert_eq!(section_deflection(d, e, inertia, w, l, 0.0).unwrap(), [0.0; 2]);
assert_eq!(section_deflection(d, e, inertia, w, l, l).unwrap(), [0.0; 2]);
```

For a solved frame, obtain `q` from `member_end_forces`; use local end displacements in `d`. For an inclined member, rotate global translations into local axes before forming `d`; rotations keep their sign. For released members, recover the actual released end rotations from member compatibility; shared node rotations need not equal released member end rotations.

## Inputs

| Input | Unit | Valid range; outside it |
|---|---|---|
| `q = [N1, V1, M1, N2, V2, M2]` | F, F·L | Every entry finite; otherwise `InvalidInput`. Only the start triple enters the force formula. |
| `d = [u1, v1, theta1, u2, v2, theta2]` | L, rad | Every entry finite; otherwise `InvalidInput`. |
| `w`, `n` | F/L | Finite uniform transverse and axial loads, either sign; otherwise `InvalidInput`. |
| `e`, `inertia` | F/L², L⁴ | Finite and positive, needed by deflection; otherwise `InvalidInput`. |
| `l`; `x` | L | Finite l > 0 and 0 ≤ x ≤ l; otherwise `InvalidInput`. x is distance from the start. |

## Errors

`InvalidInput { name, reason }` reports the first invalid argument in signature order; correct it before evaluating again. `NoValue { reason }` reports a non-finite computed result; check unit scales and the chosen float type. `Error` is non-exhaustive, so include a fallback arm when matching. These functions do not check model stability.

## Accuracy

[Measured report](../validation-report.json): largest route O errors, in `eps * scale + tiny` units:

| Function | f64 | f32 |
|---|---:|---:|
| `section_forces` | 0.000e0 | 0.000e0 |
| `section_deflection` | 9.766e-1 | 7.851e-1 |

These are fixture maxima, not percentages or guarantees over all inputs. A zero measured error is not an exactness guarantee. [PLAN](../../PLAN.md) defines scale and per-row bounds; the [section spec](../../spec/diagram.yaml) includes both endpoints and near-end stations.

## Pitfalls

Use full-span uniform loads only; point, partial, varying and thermal-load section recovery is outside this API. Use the same transverse `w` as in the member load. Positive `w` acts along local y, which is +90 degrees from start-to-end x. Section N is tension positive. Section M is positive when the local −y side is in tension; dM/dx = V. Member end forces act on the member; their moment signs differ from the section convention: M(0) = −M1. `section_deflection` interpolates axial displacement linearly and adds only the uniform transverse-load term; it has no axial-load parameter. Do not pass global translations to the local interpolation. Keep rotations in radians and inertia in L⁴. For f32, non-finite inputs give `InvalidInput`, and non-finite results give `NoValue`; finite inputs alone do not ensure representable outputs. This is Euler-Bernoulli, small-displacement mechanics without shear deformation or a design adequacy check.

## Related

[Solve frames and obtain end forces](solve-plane-frames-and-trusses.md), [compute member loads](fixed-end-forces-from-member-loads.md), [compute stiffness and releases](element-stiffness-and-end-releases.md). [Section spec](../../spec/diagram.yaml) gives equilibrium and interpolation formulas; [function index](../../README.md#function-index) lists root exports.
