# X43: 3-D frame analysis, what exists and what is missing

Checked on 2026-12-15 by a name search of `src/` (every `pub fn`, `pub struct` and `pub mod`, and the
words 3-D, space frame, torsion, P-Delta, load combination).

**No 3-D function exists. No decision and no licence forbids one.** `PLAN.md` lists 3-D frames and
load combinations as later than release 0.1 (a deferral, not a ban). Owner decision D13 keeps design
codes out; these functions are pure mechanics. `AGENTS.md` section 1 forbids code of other frame
libraries and GPL or LGPL code; none was read.

## Existing functions (all plane) and missing 3-D functions

The tests expect a module `frame3d` (`src/frame3d.rs`). All of them are in `tests/frame3d.rs`.

| Topic | Plane function (file) | Missing, as named in the tests |
|---|---|---|
| Element stiffness | `frame_local_stiffness` (`src/element.rs`), `timoshenko_local_stiffness` (`src/release.rs`) | `local_stiffness` |
| Local to global | `frame_global_stiffness` (`src/element.rs`) | `rotation`, `global_stiffness` |
| Assembly and solve | `frame_solve` (`src/frame.rs`), `truss_solve` (`src/truss.rs`) | `Frame3`, `Member3`, `NodalLoad3`, `MemberLoad3`, `solve` |
| End releases | `released_local_stiffness`, `released_fixed_end` (`src/release.rs`) | `Member3.release` |
| Spring supports | `Support` (`src/model.rs`), `spring_local_stiffness` (`src/release.rs`) | `Support3.spring` |
| P-Delta | `frame_local_geometric_stiffness` (`src/element.rs`), `frame_solve_p_delta` (`src/frame.rs`) | `solve_p_delta` |
| Load combinations | none | `combine` |
| Member results | `member_end_forces` (`src/frame.rs`), `section_forces` (`src/diagram.rs`) | `member_end_forces` |

`ldlt_solve` (`src/linalg.rs`) and `work_len` take any number of unknowns, so a 3-D solver can use
them. Not covered by a test: 3-D section forces and deflections, a f32 case and the bindings.

## How to run

The tests are behind the Cargo feature `frame3d-reference`, so `cargo test` and `tools/gate.sh` stay
green until the module exists. `cargo test --features frame3d-reference` fails now, because
`ricemath_frame::frame3d` does not exist. The row that writes it removes the feature and the `cfg`
line of the test file.

The tests fix these choices, which the row that writes the module can change: local x runs from start
to end, local y lies in the plane of x and `up`, z = x cross y; `iz` is for bending in x-y and `iy`
in x-z; each end is `[u, v, w, rx, ry, rz]`; end forces and `fef` act on the member, in local axes.

## mpmath script

It derives the references again from the differential equations and statics, with no code of this
crate. It needs mpmath and prints `OK`.

```python
from mpmath import cos, diff, mp, mpf, quad, sin, sinh, cosh, sqrt, tan, tanh

mp.dps = 50
L, EI, GJ, P, H, a, b, k, w = map(mpf, "3 16800 800 500 4 2 1.5 2000 6".split())
same = lambda x, y, tol=mpf("1e-30"): abs(x - y) <= tol * max(1, abs(y)) or exit(f"{x} != {y}")
# E1, E2, S1: unit load flexibilities; the inverse of the bending matrix is the end stiffness.
same(quad(lambda x: 1 / GJ, [0, L]), L / GJ)
d = quad(lambda x: (L - x) ** 2 / EI, [0, L])
c = quad(lambda x: (L - x) / EI, [0, L])
r = quad(lambda x: 1 / EI, [0, L])
det = d * r - c * c
same(d, L**3 / (3 * EI)), same(c, L**2 / (2 * EI))
same(r / det, 12 * EI / L**3), same(c / det, 6 * EI / L**2), same(d / det, 4 * EI / L)
# E3: the local axes of the skew member are unit vectors with z = x cross y.
x, y, z = ([mpf(n) / 7 for n in v] for v in ([2, 3, 6], [3, -6, 2], [6, 2, -3]))
for i in range(3):
    m, n = (i + 1) % 3, (i + 2) % 3
    same(x[m] * y[n] - x[n] * y[m], z[i])
# S2: right angle bent (bending of both legs, torsion b of the first).
bent = quad(lambda t: (a - t) ** 2 / EI + b**2 / GJ, [0, a]) + quad(lambda t: (b - t) ** 2 / EI, [0, b])
same(bent, (a**3 + b**3) / (3 * EI) + a * b**2 / GJ)
# S3: a spring and the cantilever in parallel. S4: close the gap at the prop under the load w.
u = 1 / (k + 1 / d)
same(k * u + u / d, 1)
prop = quad(lambda t: w * (L - t) ** 3 / (2 * EI), [0, L]) / d
same(prop, 3 * w * L / 8), same(w * L - prop, 5 * w * L / 8), same(w * L**2 / 2 - prop * L, w * L**2 / 8)
# P1: beam-column, EI v'' = H (L - x) + s P (v(L) - v), v(0) = v'(0) = 0; s = -1 is tension.
q = sqrt(P / EI)
for s, sn, cs, tip in ((1, sin, cos, H * (tan(q * L) - q * L) / (P * q)),
                       (-1, sinh, cosh, H * (q * L - tanh(q * L)) / (P * q))):
    v = lambda t: (tip + s * H * L / P) * (1 - cs(q * t)) - s * H / P * (t - sn(q * t) / q)
    same(v(0), 0), same(diff(v, 0), 0, mpf("1e-20")), same(v(L), tip, mpf("1e-20"))
    same(EI * diff(v, L / 3, 2), H * (L - L / 3) + s * P * (tip - v(L / 3)), mpf("1e-20"))
print("OK")
```
