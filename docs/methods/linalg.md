# Methods of src/linalg.rs

## ldlt_solve

Solves `A x = b` for a symmetric positive definite `A` (row-major, `n = b.len()`) by an `L D L^T` factorisation without pivoting. `b` gets `x`; `a` gets the factors.

Equations: `A = L D L^T` (unit lower triangular `L`, diagonal `D`); `L y = b`, `D z = y`, `L^T x = z`.

Steps (as coded): for `j` from 0 to `n - 1`: `d = A[j][j]`; for each `k < j`: `v = L[j][k] D[k]`, store `v` in `a[k][j]`, `d = d - L[j][k] v`. The pivot test is `d > PIVOT_ULPS * eps * A[j][j]` with the original diagonal value (`PIVOT_ULPS = 1024`); NaN fails too. A failed test gives `Error::Unstable { dof: j }`. Then `D[j] = d` and, for `i > j`, `L[i][j] = (A[i][j] - sum_{k<j} L[i][k] a[k][j]) / d`. Then the forward substitution, the division by `D` and the back substitution run on `b` in place. There is no iteration.

Range and errors: `a.len() >= n * n`, else `Error::InvalidInput` for `a`; only the lower triangle and the diagonal are read. `Error::Unstable` for a failed pivot (a mechanism or a matrix that is not positive definite). The pivot limit scales with `eps`, so `f32` rejects systems that `f64` can solve.

Derivation: start from `A = L D L^T`. Entry `(i, j)` with `j < i` gives `A[i][j] = sum_{k<j} L[i][k] L[j][k] D[k] + L[i][j] D[j]`, so `L[i][j] = (A[i][j] - sum_{k<j} L[i][k] L[j][k] D[k]) / D[j]`; entry `(j, j)` gives `D[j] = A[j][j] - sum_{k<j} L[j][k]^2 D[k]`. The products `L[j][k] D[k]` are the values stored in the upper triangle. `L D L^T x = b` is solved by the three triangular and diagonal steps of the equations above. `D[j] > 0` for all `j` is the condition for a positive definite matrix; the code tests it with the limit above.
