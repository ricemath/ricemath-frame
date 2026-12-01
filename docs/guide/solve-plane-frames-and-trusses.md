# Solve plane frames and trusses

Compute plane frame and truss displacements, support reactions and member forces by the direct stiffness method with dense LDLᵀ solution. Use consistent force F and length L units; translations are L, rotations radians, forces F and moments F·L. The example uses the README cantilever and test numbers in kN and m.

## Solve a cantilever and recover end forces

```rust
use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, member_end_forces, work_len};
let nodes = [[0.0_f64, 0.0], [2.0, 0.0]]; // m
let members = [Member { start: 0, end: 1, e: 100.0, area: 2.0, inertia: 4.0, release: Release::Neither }]; // kN/m², m², m⁴
let supports = [Support { node: 0, fix: [true; 3], spring: [0.0; 3] }];
let loads = [NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }]; // kN, kN, kN·m
let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
let mut work = [0.0; work_len(6)];
let (mut disp, mut react, mut ends) = ([0.0; 6], [0.0; 6], [[0.0; 6]; 1]);
frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
member_end_forces(&frame, &disp, &mut ends).unwrap();
println!("displacements [m, m, rad] per node: {disp:?}; reactions [kN, kN, kN·m]: {react:?}");
println!("local member end forces [kN, kN, kN·m, kN, kN, kN·m]: {ends:?}");
assert!((disp[4] + 1.0 / 15.0).abs() < 1e-12);
```

For a truss, build `Truss` with `Bar` entries, call `truss_solve`, then `bar_forces` (tension positive). A truss uses two degrees of freedom per node, `[ux, uy]`; a frame uses three, `[ux, uy, rz]`.

## Inputs

| Input | Unit | Valid range; outside it |
|---|---|---|
| `nodes`, element indices | L, count | Finite coordinates, valid distinct indices, different endpoints; otherwise `InvalidInput`. |
| `e`, `area`, frame `inertia` | F/L², L², L⁴ | Finite and positive; otherwise `InvalidInput`. |
| Nodal forces, moments; member `fef` | F, F·L | Finite, either sign; otherwise `InvalidInput`. Truss moment must be zero. |
| Supports and springs | F/L; rotational F·L/rad | Valid node; finite nonnegative springs; no fixed component on a spring; otherwise `InvalidInput`. Trusses have no rotational restraint. |
| `work`, `disp`, `react`, force `out` | Counts | Work at least `work_len(n)`; disp/react exactly n; out one entry per element; otherwise `InvalidInput`. |

Here n is the total degree count; `work_len(n) = n(n + 1)` requires arithmetic that fits `usize`. Call `Frame::check` or `Truss::check` to validate model data before solving.

## Errors

Handle `InvalidInput { name, reason }` by correcting the named slice or value. Handle `Unstable { dof }` by inspecting restraints, connectivity and releases at the global degree of freedom. Handle `NoValue { reason }` by checking numerical scale and float type. Do not use outputs after an error. `Error` is non-exhaustive: include a fallback arm when matching it.

## Accuracy

[Measured report](../validation-report.json): largest route O errors, in `eps * scale + tiny` units:

| Function | f64 | f32 |
|---|---:|---:|
| `frame_solve` | 3.590e1 | 5.691e1 |
| `member_end_forces` | 4.438e1 | 5.508e1 |
| `truss_solve` | 6.578e3 | 1.634e1 |
| `bar_forces` | 5.488e3 | 1.280e1 |

These are fixture maxima, not percentage errors or guarantees for arbitrary models; [PLAN](../../PLAN.md) defines scale and per-row bounds.

## Pitfalls

Keep E, area, inertia and loads in one unit set. Global Y is up; positive rotation is counterclockwise. End forces act on the member in local axes. Reactions on springs are `-k u`; fixed reactions include loads on supports. An unrestrained rotation with every connected end released is a mechanism. The mixed-area truss fixture is excluded from f32 because its pivot test fails. Both float types reject non-finite inputs; non-finite computed results give `NoValue`. This is linear elastic, small-displacement, 2-D Euler-Bernoulli mechanics; no shear deformation or design adequacy check.

## Related

[Element stiffness and releases](element-stiffness-and-end-releases.md), [member loads](fixed-end-forces-from-member-loads.md), [section results](beam-section-forces-and-deflection.md). [Frame spec](../../spec/frame.yaml) and [truss spec](../../spec/truss.yaml) define the solver and force-recovery contracts.
