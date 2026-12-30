# X44: inclined supports and banded storage

A name search of `src/` found neither. No decision and no licence forbids them (D13: pure mechanics).
No GPL code was read. No citation locator is given (`read: none`).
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
## C and WebAssembly/TypeScript
The six functions marked built are exported by `capi/` (`rm_frame_*`, f64 and `_f32`) and by the
wasm module and its JavaScript/TypeScript wrapper (numbers 48 to 53). Tests compare the bits with Rust.
MATLAB/Octave (`matlab/tests/test_x44.m`, f64 and f32), Excel Office.js
(`excel/tests/x44.test.ts`, f64) and the XLL (`excel-xll/tests/x44.h`, f64) have these six functions.
The Ada port (`ada/`, packages `Ricemath_Frame.Inclined` and `Ricemath_Frame.Band`) and the Perl
binding (`perl/`) have the six functions marked built, in f64 and f32. Their tests compare the bits
with Rust results made by `ada/tests/gen_inclined_band_vectors.rs`.
The Python package (`python/`, ctypes and pyo3) has the six functions marked built, in f64 and f32. They return new tuples and do not change their inputs. `python/tests/test_inclined_band.py` compares them with the Rust results in `ada/tests/inclined_band_vectors.tsv`.
The Go port (`go/`) has the six functions marked built, in f64 and f32. With the tag `ricemath_capi`,
a test compares their f64 bits with the C library.
## Reference sources (`tests/inclined_band.rs`)
Hand-derived closed forms: the free-direction balance `P c = d (kx c^2 + ky s^2)`; the tridiagonal
`x_i = i (n + 1 - i) / 2`; a pentadiagonal system with a chosen `x` (right side `A x`).
