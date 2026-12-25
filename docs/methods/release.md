# Methods of src/release.rs

## released_local_stiffness

Gives the local 6 x 6 stiffness of a member with a hinge at the start, the end or both (`Release`).

Equation: for each released rotation `r` (index 2 for the start, 5 for the end): `k'[x][y] = k[x][y] - k[x][r] k[r][y] / k[r][r]`, then row `r` and column `r` are set to 0. `k` is the matrix of `frame_local_stiffness`.

Steps: `k = local_matrix(parts(e, a, i, l))`; `Neither`: no step; `Start`: `r = 2`; `End`: `r = 5`; `Both`: `r = 2`, then `r = 5`. For each `r` copy `k` to `c`, then `k[x][y] = c[x][y] - c[x][r] (c[r][y] / c[r][r])` for all `x`, `y`; then zero row and column `r`. Each row must be finite.

Range and errors: `Error::InvalidInput` for `e`, `a`, `i`, `l` (finite, positive). Shear deformation is not included.

Derivation: a released end carries no moment, so row `r` of `k u = f` reads `sum_j k[r][j] u[j] = 0` with `f[r] = 0`. Then `u[r] = -sum_{j != r} k[r][j] u[j] / k[r][r]`. Putting this into the other rows gives `sum_{j != r} (k[x][j] - k[x][r] k[r][j] / k[r][r]) u[j] = f[x]`, which is the formula above. The rotation `u[r]` has no stiffness left, so row and column `r` are zero.

## released_fixed_end

Changes the fixed-end forces `fef` of a load when the member has a hinge.

Equation: `f'[j] = f[j] - v[j] f[r]`, `f'[r] = 0`, with `v = k[:, r] / k[r][r]`: start `v = [0, 3/(2 l), 1, 0, -3/(2 l), 1/2]`, end `v = [0, 3/(2 l), 1/2, 0, -3/(2 l), 1]`, and for the second release of `Both` `v = [0, 1/l, 0, 0, -1/l, 1]`.

Steps: `Neither`: `fef` unchanged; `Start`: vector start, `r = 2`; `End`: vector end, `r = 5`; `Both`: vector start with `r = 2`, then vector both with `r = 5`. Each step: `fr = f[r]`; `f[j] = f[j] - v[j] fr` for all `j`; `f[r] = 0`.

Range and errors: `Error::InvalidInput` for `l` (finite, positive) and `fef` (finite); `Error::NoValue` for a non-finite result.

Derivation: the condensed load vector is `f' = f - k[:, r] f[r] / k[r][r]`, from the same elimination as in `released_local_stiffness` with a load. The column 2 of the local matrix is `[0, 6EI/l^2, 4EI/l, 0, -6EI/l^2, 2EI/l]`; dividing by `4EI/l` gives the start vector. The column 5 is `[0, 6EI/l^2, 2EI/l, 0, -6EI/l^2, 4EI/l]`; dividing by `4EI/l` gives the end vector. After the start release, the condensed column 5 is `[0, 3EI/l^2, 0, 0, -3EI/l^2, 3EI/l]` (for example `6 - 6 * 2 / 4 = 3` and `4 - 2 * 2 / 4 = 3`); dividing by `3EI/l` gives the vector of `Both`.

## timoshenko_local_stiffness

Gives the local stiffness with shear deformation. Not derived or cited yet.

## timoshenko_global_stiffness

Gives the global stiffness with shear deformation. Not derived or cited yet.

## spring_local_stiffness

Gives the local stiffness with rotational end springs, `K - Kb (kr + S)^-1 Kb^T` with `Kb = K[:, [2, 5]]` and `S = diag(k1, k2)`. Not derived or cited yet.

## spring_fixed_end

Gives the fixed-end forces `f - Kb (kr + S)^-1 f_r` with end springs. Not derived or cited yet.
