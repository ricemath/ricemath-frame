# Methods of src/band.rs

## half_bandwidth

Calculates the half-bandwidth `bw` of a symmetric `n x n` matrix `a` (row-major): the largest `i - j` with `j < i` and `a[i][j] != 0`.

Equation: `bw = max { i - j : j < i, a[i][j] != 0 }`, and 0 when there is no such pair. The result is a count (no unit).

Steps: the code loops over the lower triangle (`i` from 0 to `n - 1`, `j` from 0 to `i - 1`) and keeps the largest `i - j` where the value is not equal to 0. There is no iteration and no tolerance: a value that is not exactly 0 counts.

Range and errors: `a.len() >= n * n`, else `Error::InvalidInput` for `a`. Only the lower triangle is read.

Definition: the half-bandwidth of a matrix is the largest distance of a non-zero entry from the diagonal; the loop above evaluates this definition.

## band_from_dense

Copies the lower band of the dense matrix `a` into band storage.

Equation: `band[i * (bw + 1) + d] = a[i][i - d]` for `0 <= d <= bw` and `d <= i`; and 0 for `d > i`.

Steps: two nested loops over `i` in `0..n` and `d` in `0..=bw`; each target value is written once. Values of `a` outside the band are not read.

Range and errors: `a.len() >= n * n` (`a`), then `band.len() >= n * (bw + 1)` (`band`), else `Error::InvalidInput`.

Definition: the band storage of the module doc (row `i` holds `A[i][i - d]` at index `i * (bw + 1) + d`); the function is this index map.

## band_ldlt_solve

Solves `A x = b` for a symmetric positive definite banded `A` in band storage by an `L D L^T` factorisation without pivoting.

Equations: `A = L D L^T` with unit lower triangular `L` and diagonal `D`; `L y = b`, `D z = y`, `L^T x = z`.

Steps (as coded): for each row `i`, in order: for `j` from `max(0, i - bw)` to `i - 1`: `L[i][j] = (A[i][j] - sum_k L[i][k] L[j][k] D[k]) / D[j]` with `k` from `max(j - bw, i - bw, 0)` to `j - 1`; then `D[i] = A[i][i] - sum_k L[i][k]^2 D[k]`. The pivot test is `D[i] > PIVOT_ULPS * eps * A[i][i]` (`A[i][i]` is the original value); a NaN or a failed test gives `Error::Unstable { dof: i }`. Then the forward substitution, the division by `D` and the back substitution run on `b` in place. There is no iteration.

Range and errors: `band.len() >= n * (bw + 1)` with `n = b.len()` (`band`), else `Error::InvalidInput`; `Error::Unstable` for a failed pivot.

Derivation: start from `A = L D L^T`. Entry `(i, j)` with `j < i` gives `A[i][j] = sum_{k<j} L[i][k] L[j][k] D[k] + L[i][j] D[j]`, so `L[i][j] = (A[i][j] - sum_{k<j} L[i][k] L[j][k] D[k]) / D[j]`. Entry `(i, i)` gives `D[i] = A[i][i] - sum_{k<i} L[i][k]^2 D[k]`. If `A[i][j] = 0` for `i - j > bw`, then `L[i][j] = 0` for `i - j > bw` by induction on `i - j` (every term of the sums has a factor outside the band), so the sums run over the band only and no fill-in is stored. The solve follows from `L D L^T x = b` in three steps.
