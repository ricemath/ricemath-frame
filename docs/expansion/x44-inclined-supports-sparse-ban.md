# X44: inclined supports and banded storage, what was built and what is left out

A name search of `src/` found no inclined support and no sparse or banded storage. `frame/PLAN.md`
names inclined supports (no decision drops them). No decision and no licence forbids them. D13 holds:
pure mechanics, no design code. No code of another library and no GPL code was read. No citation
locator is given: no source text was read (`read: none`).

## Function list

| Function | Status | Note |
|---|---|---|
| `inclined::inclined_rotation(cos, sin) -> Result<[[T;3];3], Error>` | built | node rotation `T` |
| `inclined::inclined_restrain(k: &mut [T], f: &mut [T], node, cos, sin) -> Result<(), Error>` | built | `T K T^T`, `T f`, fixes local `y` by elimination; dense `n x n` row-major |
| `inclined::inclined_restore(v: &mut [T], node, cos, sin) -> Result<(), Error>` | built | local to global axes |
| `band::half_bandwidth(a, n) -> Result<usize, Error>` | built | |
| `band::band_from_dense(a, n, bw, band) -> Result<(), Error>` | built | lower band, row `i` holds `A[i][i-d]` at `i*(bw+1)+d` |
| `band::band_ldlt_solve(band, bw, b) -> Result<(), Error>` | built | LDL^T, same pivot test as `ldlt_solve` |
| `frame_solve_prescribed` (`src/frame.rs`), `Support` springs | already present | prescribed displacements and spring supports |
| inclined supports inside `frame_solve` / `Frame` model (no assembly by hand) | left out | would change `model.rs` and `frame.rs`, which a row may not edit |
| general sparse formats (CSR, skyline), iterative solvers, bandwidth reduction (reordering) | left out | the banded solver covers numbered chains; no test or request needs more |
| banded variant for the 3-D frame | left out | `frame3d::solve` keeps the dense solver |
| two-method pairs (`_XXX` names) | left out | one method for each item; no second published method was read |

All units are one consistent set. `T` is `Float` (`f64` and `f32` work). Errors: `Error::InvalidInput`
(names `cos`, `k`, `node`, `a`, `band`), `Error::Unstable { dof }` for a failed pivot. Direction
cosines are the input (`cos^2 + sin^2 = 1` within `64 eps`), so no trig function is needed.

## Reference sources of the tests (`tests/inclined_band.rs`)

- Inclined roller: closed-form balance along the free direction, `P c = d (kx c^2 + ky s^2)`,
  derived by hand in the test.
- Banded solver: closed form `x_i = i (n + 1 - i) / 2` of the tridiagonal `[-1, 2, -1]` system, and
  a pentadiagonal system with a chosen solution `x` (right side `A x`).
