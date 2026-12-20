# X43: 3-D frame analysis, what was built and what is left out

Status at row FRAME-X43-3-D-FRAME-ANALYSIS-RS-3. The module is `src/frame3d.rs`; the tests are
`tests/frame3d.rs`. No decision and no licence forbids 3-D code. `PLAN.md` lists 3-D frames and
load combinations as later than release 0.1 (a deferral, not a ban). Owner decision D13 keeps design
codes out: these functions are pure mechanics, with no design check, factor or table of a standard.
`AGENTS.md` section 1 forbids code of other frame libraries and GPL or LGPL code; none was read.

## Function list

Status: **built** (new in `src/frame3d.rs`), **already present** (plane function that exists before
this work), **left out** (not built, with the reason).

| Function or type | Status | Note |
|---|---|---|
| `local_stiffness` | built | 12 x 12 local stiffness |
| `rotation` | built | local axes as a 3 x 3 matrix |
| `global_stiffness` | built | local stiffness rotated to global axes |
| `Frame3`, `Member3`, `Support3`, `NodalLoad3`, `MemberLoad3` | built | model types; `Member3.release` holds the end releases, `Support3.spring` the spring supports |
| `solve` | built | first-order displacements and reactions |
| `member_end_forces` | built | local end forces, `k T u + fef` |
| `solve_p_delta_gs` | built | P-Delta by geometric-stiffness iteration; `solve_p_delta` is an alias (the tests use that name) |
| `amplify_p_delta_af` | built | P-Delta by the amplified first-order method |
| `combine` | built | linear superposition of result vectors |
| `frame_local_stiffness`, `frame_global_stiffness` (`src/element.rs`) | already present | plane only |
| `timoshenko_local_stiffness`, `released_local_stiffness`, `released_fixed_end`, `spring_local_stiffness` (`src/release.rs`) | already present | plane only |
| `frame_solve`, `member_end_forces` (`src/frame.rs`), `frame_solve_p_delta` | already present | plane only; the 3-D `member_end_forces` is a separate function in `frame3d` |
| `truss_solve` (`src/truss.rs`), `section_forces` (`src/diagram.rs`), `ldlt_solve`, `work_len` | already present | `ldlt_solve` and `work_len` are used by the 3-D solver |
| 3-D section forces and deflections along a member | left out | no test and no owner request names them |
| warping torsion, shear deformation (3-D Timoshenko) | left out | the element is Euler-Bernoulli with a St Venant shaft; the tests need no more |
| torsion term in the geometric stiffness | left out | `solve_p_delta_gs` adds bending in both planes only |
| C ABI (`capi/`) and wasm/TypeScript (`wasm/`) exports | built | `rotation`, `local_stiffness`, `global_stiffness`, `amplify_p_delta_af`, `combine` (at most 64 cases), `f64` and `f32`, compared with Rust bit for bit |
| Python (ctypes layer and pyo3 module) | built | `frame3d_rotation`, `frame3d_local_stiffness`, `frame3d_global_stiffness`, `frame3d_amplify_p_delta_af`, `frame3d_combine`, each with an `_f32` twin; they call the C exports above; `tests/python_frame3d.rs` checks the declarations |
| Go (`go/frame3d.go`) | built | native port of every function marked built above, with a `3` suffix (`Rotation3`, `LocalStiffness3`, `GlobalStiffness3`, `Solve3`, `SolvePDeltaGS3`, `SolvePDelta3`, `AmplifyPDeltaAF3`, `MemberEndForces3`, `Combine3`) and the types `Frame3`, `Member3`, `Support3`, `NodalLoad3`, `MemberLoad3`; `go/frame3d_test.go` runs the closed-form references of `tests/frame3d.rs` |
| Ada (`ada/src/ricemath_frame-frame3d.ads`) | built | native generic package with every function marked built above; `tests/ada_frame3d.rs` compares it with Rust bit for bit in `f64` |
| Perl (`Math::RiceMath::Frame`) | built | `frame3d_rotation`, `frame3d_local_stiffness`, `frame3d_global_stiffness`, `frame3d_amplify_p_delta_af`, `frame3d_combine`, each with an `_f32` twin; they call the C exports above; `tests/perl_frame3d.rs` compares them with Rust bit for bit in `f64` |
| Perl `solve`, `solve_p_delta_gs`, `member_end_forces` | left out | the C ABI has no export for them |
| Python `solve`, `solve_p_delta_gs`, `member_end_forces` | left out | the C ABI has no export for them (see the next row) |
| C ABI and wasm exports of `solve`, `solve_p_delta_gs`, `member_end_forces` | left out | not yet written: they take the 3-D model types, for which the C ABI and wasm have no layout; a continuation task is needed |
| MATLAB/Octave (`ricemath.frame.frame3d_*`), Excel Office.js (`FRAME.FRAME3D_*`) and XLL (`FRAME.FRAME3D_*`) | built | `rotation`, `local_stiffness`, `global_stiffness`, `amplify_p_delta_af`, `combine`; `matlab/tests/test_frame3d.m` checks closed forms, `excel/tests/replay.test.ts` compares bits with the wasm module, `excel-xll/tests/frame3d.h` compares bits with the C library |
| MATLAB/Octave, Office.js and XLL `solve`, `solve_p_delta_gs`, `member_end_forces` | left out | these parts call the C ABI or wasm, which have no export for them |
| load combination factors of any standard | left out | D13: the caller gives the factors |

## New public functions

All units are one consistent set (for example kN, m). `T` is `Float` (`f64` tested). Every function
returns `Result<_, Error>`: `Error::InvalidInput` for a value out of range, `Error::NoValue` on
overflow, `Error::Unstable` for a mechanism.

Citation for all: J. S. Przemieniecki, *Theory of Matrix Structural Analysis*; for
`amplify_p_delta_af`: S. P. Timoshenko and J. M. Gere, *Theory of Elastic Stability*. **The author
did not read either book, so no page or equation locator is given; none is invented.** The tests do
not depend on the books (see the reference sources below).

| Function | Signature | Units | Valid range |
|---|---|---|---|
| `rotation` | `(start: [T;3], end: [T;3], up: [T;3]) -> Result<[[T;3];3], Error>` | lengths in; result no unit | finite; `start != end`; `up` not along the member |
| `local_stiffness` | `(e, g, area, iy, iz, j, l: T) -> Result<[[T;12];12], Error>` | `e`,`g` force/length^2; `area` length^2; `iy`,`iz`,`j` length^4; `l` length | all finite, > 0 |
| `Section3<T>` | `{ e, g, area, iy, iz, j: T }` | section values as above | all finite and positive |
| `global_stiffness` | `(section: Section3<T>, start, end, up: [T;3]) -> Result<[[T;12];12], Error>` | as above | as above |
| `solve` | `(frame: &Frame3<T>, work: &mut [T], disp: &mut [T], react: &mut [T]) -> Result<(), Error>` | `disp` length and rad; `react` force and force*length | `work` holds `work_len(n)`; `disp`, `react` hold `n = 6 * nodes` |
| `solve_p_delta_gs` (alias `solve_p_delta`) | `(frame, max_iter: usize, tol: T, axial, work, disp, react: &mut [T]) -> Result<usize, Error>` | as `solve`; `axial` force, tension positive; `tol` no unit | `max_iter >= 1`; `tol` finite, > 0; one `axial` per member |
| `amplify_p_delta_af` | `(first_order: T, p: T, p_cr: T) -> Result<T, Error>` | result in the unit of `first_order`; `p`, `p_cr` force | `0 <= p < p_cr`, finite; sway results only |
| `member_end_forces` | `(frame, disp: &[T], out: &mut [[T;12]]) -> Result<(), Error>` | force, force*length, local axes, acting on the member | `disp` holds `6 * nodes`; `out` one vector per member |
| `combine` | `(cases: &[&[T]], factors: &[T], out: &mut [T]) -> Result<(), Error>` | cases in one unit set; factors no unit | finite; one factor per case; each case as long as `out`; first-order results only |

## Method abbreviations

- `gs`: geometric stiffness. `solve_p_delta_gs` adds the consistent geometric stiffness of each
  member and iterates the axial forces until `max|d_new - d_old| <= tol * max|d_new|`.
- `af`: amplified first order. `amplify_p_delta_af` returns `first_order / (1 - p / p_cr)`.

The test `p_delta_af_matches_its_formula_and_the_beam_column` checks `af` against its formula and
against the beam-column closed form (within 2%); `p_delta_compression_amplifies_and_tension_stiffens`
checks `gs`.

## Reference sources of the tests

No value is typed from a table. Each reference is statics or a closed form of linear beam, bar and
shaft theory, evaluated in the test and re-derived with mpmath (script below). The codes are the
group names in `tests/frame3d.rs` and in the script.

| Test group | Reference source |
|---|---|
| E1, E2 (`local_stiffness_matches_closed_forms`) | unit-load flexibility of a beam, bar and shaft, inverted: `12EI/L^3`, `6EI/L^2`, `4EI/L`, `EA/L`, `GJ/L` |
| E3 (`rotation_and_global_stiffness_follow_local_axes`, `zero_length_member_and_parallel_up_are_refused`) | unit-vector identity of a skew member, `z = x cross y` |
| S1 (`cantilever_displacements_reactions_and_end_forces`) | cantilever statics, `P L^3 / (3 EI)` |
| S2 (`right_angle_bent_couples_bending_and_torsion`) | unit-load method of a bent with bending and torsion: `(a^3+b^3)/(3EI) + a b^2/GJ` |
| S3 (`spring_support_shares_the_load`) | a spring and the cantilever in parallel |
| S4 (`released_end_gives_propped_cantilever_under_uniform_load`) | propped cantilever: prop `3wL/8`, fixed end `5wL/8`, moment `wL^2/8` |
| mechanisms (`unsupported_and_released_mechanisms_are_unstable`) | statics: no stable load path |
| P1 (`p_delta_*`) | beam-column equation `EI v'' = H(L-x) + s P (v(L)-v)`, `s = -1` for tension |
| combination (`combination_equals_solution_of_combined_loads`) | linearity: the combined solve equals the sum of the case solves |

## Choices fixed by the tests

Local x runs from start to end, local y lies in the plane of x and `up`, z = x cross y; `iz` is for
bending in x-y and `iy` in x-z; each end is `[u, v, w, rx, ry, rz]`; end forces and `fef` act on the
member, in local axes.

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
