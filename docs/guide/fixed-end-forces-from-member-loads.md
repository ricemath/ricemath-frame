# Compute fixed-end forces from member loads

Compute fixed-end forces for uniform, partial, point, couple, linearly varying, axial and thermal member loads using Hermite work-equivalent loads and restrained thermal strain and curvature. Vectors are `[N1, V1, M1, N2, V2, M2]`: force entries use F, moment entries F·L; local x runs start to end and local y is +90 degrees from x.

## Rotate a distributed load and build a member load

```rust
use ricemath_frame::{MemberLoad, fef_axial_uniform, fef_uniform, local_load};
let start = [0.0_f64, 0.0]; // m
let end = [2.0, 0.0]; // m
let [n, w] = local_load(0.0, -10.0, start, end).unwrap(); // kN/m of member length
let transverse = fef_uniform(w, 2.0).unwrap();
let axial = fef_axial_uniform(n, 2.0).unwrap();
let fef = core::array::from_fn(|j| transverse[j] + axial[j]);
let load = MemberLoad { member: 0, fef }; // pass in Frame.member_loads
println!("fixed-end forces [kN, kN, kN·m, kN, kN, kN·m]: {:?}", load.fef);
assert!((load.fef[1] + load.fef[4] + w * 2.0).abs() < 1e-12);
```

Use `fef_partial_uniform(w, a, b, l)`, `fef_point(p, a, l)`, `fef_couple(m, a, l)` or `fef_linear(w1, w2, a, b, l)` for transverse loads. Use `fef_axial_point(p, a, l)` for an axial point load. `fef_thermal(e, area, inertia, alpha, dt, dt_grad, depth)` handles temperature change and depth temperature difference. `projected_load(qy, start, end)` converts vertical load per horizontal projected length; `local_load` instead takes load per member length.

## Inputs

| Input | Unit | Valid range; outside it |
|---|---|---|
| `l`; `a`, `b` | L | Finite l > 0; point 0 ≤ a ≤ l; partial/linear 0 ≤ a < b ≤ l; otherwise `InvalidInput`. |
| `w`, `w1`, `w2`, `n`, `qx`, `qy` | F/L | Finite, either sign including zero; otherwise `InvalidInput`. |
| Point `p`; couple `m` | F; F·L | Finite, either sign; otherwise `InvalidInput`. |
| `start`, `end` | L | Finite and different; otherwise `InvalidInput`. |
| Thermal `e`, `area`, `inertia`, `depth` | F/L², L², L⁴, L | Finite and positive; otherwise `InvalidInput`. |
| `alpha`; `dt`, `dt_grad` | 1/Θ; Θ | Finite, either sign; otherwise `InvalidInput`. Θ is a temperature difference unit. |

## Errors

Correct the first argument named by `InvalidInput { name, reason }`. For `NoValue { reason }`, check units, magnitudes and float type. Non-finite f32 inputs are invalid; non-finite results give `NoValue`. These functions return `Result`; match with a fallback arm because `Error` is non-exhaustive.

## Accuracy

[Measured report](../validation-report.json): largest route O errors, in `eps * scale + tiny` units:

| Function | f64 | f32 |
|---|---:|---:|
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

Fixture maxima are not percentages or guarantees over all inputs; [PLAN](../../PLAN.md) defines scale and per-row bounds.

## Pitfalls

Negative transverse load acts along local −y. Fixed-end forces oppose work-equivalent nodal loads; do not reverse their signs before passing to `MemberLoad`. Pass unreleased vectors to `Frame.member_loads`; the solver applies releases. Several member loads add. Point positions include both endpoints; a partial interval must have positive width. Near-end and narrow-interval fixtures exercise cancellation risks in f32 and f64. Projected load on a vertical member is zero. Keep temperature differences consistent with `alpha`; `dt_grad` is a difference across depth, not a difference per unit length.

## Related

[Solve models](solve-plane-frames-and-trusses.md), [release end forces](element-stiffness-and-end-releases.md), [compute section results](beam-section-forces-and-deflection.md). [Fixed-end](../../spec/fixed_end.yaml), [varying/axial](../../spec/varying.yaml), [thermal](../../spec/thermal.yaml) and [projection](../../spec/projection.yaml) specs define the methods.
