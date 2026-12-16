# X43: 3-D frame analysis, what exists and what is missing

Checked on 2026-12-15 by a name search of `src/` (every `pub fn`, `pub struct` and `pub mod`, and the
words 3-D, space frame, torsion, P-Delta, load combination).

## Result

No 3-D function exists. No decision and no licence forbids one.

- `PLAN.md`, "Scope of release 0.1" and "Later, not in 0.1", list 3-D frames and load combinations as
  later work. This is a deferral of release 0.1, not a ban.
- Owner decision D13 keeps design codes out. The functions here are pure mechanics.
- `AGENTS.md` section 1 forbids code of other frame libraries and GPL or LGPL code. None was read.

## Existing functions (all plane, 2-D)

| Topic | Plane function | File |
|---|---|---|
| Element stiffness | `frame_local_stiffness`, `timoshenko_local_stiffness` | `src/element.rs`, `src/release.rs` |
| Local to global | `frame_global_stiffness`, `truss_global_stiffness` | `src/element.rs` |
| Assembly and solve | `frame_solve`, `truss_solve`, `ldlt_solve` | `src/frame.rs`, `src/truss.rs`, `src/linalg.rs` |
| End releases | `released_local_stiffness`, `released_fixed_end` | `src/release.rs` |
| Spring supports | `Support` (spring components), `spring_local_stiffness` | `src/model.rs`, `src/release.rs` |
| P-Delta | `frame_local_geometric_stiffness`, `frame_solve_p_delta` | `src/element.rs`, `src/frame.rs` |
| Load combinations | none (the caller adds the results) | none |
| Member results | `member_end_forces`, `section_forces`, `section_deflection` | `src/frame.rs`, `src/diagram.rs` |

`ldlt_solve` and `work_len` take any number of unknowns, so a 3-D solver can use them.

## Missing functions and their tests

The tests expect a module `frame3d` (`src/frame3d.rs`).

| Missing | Name in the tests | Test file |
|---|---|---|
| Element stiffness | `local_stiffness` | `tests/frame3d_element.rs` |
| Local to global | `rotation`, `global_stiffness` | `tests/frame3d_element.rs` |
| Model types | `Member3`, `Support3`, `NodalLoad3`, `MemberLoad3`, `Frame3` | `tests/frame3d_solve.rs` |
| Assembly and solve | `solve` | `tests/frame3d_solve.rs` |
| End releases, spring supports | `Member3.release`, `Support3.spring` | `tests/frame3d_solve.rs` |
| Member results (end forces) | `member_end_forces` | `tests/frame3d_solve.rs` |
| P-Delta | `solve_p_delta` | `tests/frame3d_second_order.rs` |
| Load combinations | `combine` | `tests/frame3d_second_order.rs` |

Not covered by a test: section forces and deflections along a 3-D member, a f32 case, and the C,
Python and other bindings.

## How to run

The tests are behind the Cargo feature `frame3d-reference`, so `cargo test` and `tools/gate.sh` stay
green until the module exists. They fail now, because `ricemath_frame::frame3d` does not exist:

    cargo test --features frame3d-reference

The row that writes `src/frame3d.rs` removes the feature and the `cfg` line of each test file.

The tests were checked once against a temporary implementation, which is not committed: all 14 passed,
in less than 0.1 s of test time in all.

## Conventions the tests fix

These are choices of this row. The owner or the row that writes the module can change them.

- Local x runs from start to end, local y lies in the plane of x and the vector `up`, z = x cross y.
- `iz` is for bending in x-y, `iy` for bending in x-z.
- End vector `[u, v, w, rx, ry, rz]` per end; `release` has one flag for each of the 12 components.
- End forces and `fef` act on the member, in local axes, as in the plane solver.

## mpmath script

The references are closed forms that the tests evaluate. This script derives them again from the
differential equations and statics, with no code of this crate. It needs mpmath and prints `OK`.

```python
from mpmath import cos, mp, mpf, quad, sin, sqrt, tan, tanh, taylor, matrix

mp.dps = 50
L, EI, EA, GJ, P, H, a, b, k, w = map(mpf, "3 16800 2100000 800 500 4 2 1.5 2000 6".split())


def same(x, y):
    assert abs(x - y) <= mpf("1e-30") * max(1, abs(y))


# E1, S1: axial and torsion, integrate the strain of a unit end force.
same(quad(lambda x: 1 / EA, [0, L]), L / EA)
same(quad(lambda x: 1 / GJ, [0, L]), L / GJ)
# E2, S1: cantilever flexibility by the unit load method; its inverse is the end stiffness.
f = matrix([[quad(lambda x: (L - x) ** 2 / EI, [0, L]), quad(lambda x: (L - x) / EI, [0, L])],
            [quad(lambda x: (L - x) / EI, [0, L]), quad(lambda x: 1 / EI, [0, L])]])
same(f[0, 0], L**3 / (3 * EI))
same(f[0, 1], L**2 / (2 * EI))
s = f**-1
same(s[0, 0], 12 * EI / L**3)
same(s[0, 1], -6 * EI / L**2)
same(s[1, 1], 4 * EI / L)
# E3: the local axes of the skew member are unit vectors with z = x cross y.
x, y, z = ([mpf(c) / 7 for c in v] for v in ([2, 3, 6], [3, -6, 2], [6, 2, -3]))
for i in range(3):
    m, n = (i + 1) % 3, (i + 2) % 3
    same(x[m] * y[n] - x[n] * y[m], z[i])
same(sqrt(sum(c * c for c in x)), 1)
# S2: right angle bent, unit load method (bending of both legs, torsion b of the first).
bent = quad(lambda t: (a - t) ** 2 / EI + b**2 / GJ, [0, a]) + quad(lambda t: (b - t) ** 2 / EI, [0, b])
same(bent, (a**3 + b**3) / (3 * EI) + a * b**2 / GJ)
# S3: a spring and the cantilever in parallel.
u = 1 / (k + 1 / f[0, 0])
same(k * u + u / f[0, 0], 1)
# S4: propped cantilever, remove the prop and close the gap under the uniform load w.
gap = quad(lambda t: w * (L - t) ** 2 / 2 * (L - t) / EI, [0, L])
prop = gap / f[0, 0]
same(prop, 3 * w * L / 8)
same(w * L - prop, 5 * w * L / 8)
same(w * L**2 / 2 - prop * L, w * L**2 / 8)
# P1: beam-column, EI v'' = H (L - x) +- P (d - v), v(0) = v'(0) = 0, v(L) = d.
kk = sqrt(P / EI)
for sign, d in ((1, H * (tan(kk * L) - kk * L) / (P * kk)),
                (-1, H * (kk * L - tanh(kk * L)) / (P * kk))):
    if sign == 1:
        def v(t, d=d):
            return (d + H * L / P) * (1 - cos(kk * t)) - H / P * t + H / (P * kk) * sin(kk * t)
    else:
        def v(t, d=d):
            e, g = mp.exp(kk * t), mp.exp(-kk * t)
            c = d - H * L / P
            return -c * ((e + g) / 2 - 1) + H / P * t - H / (P * kk) * (e - g) / 2
    same(v(L), d)
    same(taylor(v, 0, 1)[0], 0)
    assert abs(taylor(v, 0, 1)[1]) < mpf("1e-30")
    t = L / 3
    lhs = EI * mp.diff(v, t, 2)
    assert abs(lhs - (H * (L - t) + sign * P * (d - v(t)))) < mpf("1e-20")
print("OK")
```
