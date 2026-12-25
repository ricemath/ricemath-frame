# Methods of src/inclined.rs

## inclined_rotation

Gives the rotation matrix `T` of a node for a surface with direction cosines `(cos, sin)`.

Equation: `T = [[c, s, 0], [-s, c, 0], [0, 0, 1]]` (no unit).

Steps: check that `c` and `s` are finite and `|c^2 + s^2 - 1| <= 64 eps`; then write the matrix. No iteration.

Range and errors: `Error::InvalidInput` for `cos` when the pair is not a unit pair.

Definition: the matrix that turns global `(x, y)` components into components along the surface (local `x`) and normal to it (local `y`); the rotation about `z` is unchanged.

## inclined_restrain

Rotates node `node` of the dense system `K u = f` to the inclined axes and fixes the local `y` degree of freedom.

Equations: `K' = T K T^T`, `f' = T f`; then row and column of local `y` are set to 0, the diagonal to 1, and `f'` of local `y` to 0.

Steps: for the three-dof block of the node at index `at = 3 node`: the two rows `at` and `at + 1` are rotated for every column; then the two columns are rotated for every row; `f` at `at, at + 1` is rotated; then row and column `at + 1` are zeroed, `K[at + 1][at + 1] = 1` and `f[at + 1] = 0`.

Range and errors: `Error::InvalidInput` for `cos` (not a unit pair), `k` (`k.len() < n * n`), `node` (`3 node + 3 > n`).

Derivation: let `u = T^T u'` where `u'` has the local components at the node (the other dofs have `T = 1`). Then `K u = f` becomes `K T^T u' = f`; multiplying by `T` gives `T K T^T u' = T f`, that is `K' u' = f'`. The restraint `u'_y = 0` is imposed by the equation `1 * u'_y = 0` (zero row and column, unit diagonal, zero load), which leaves the other equations unchanged because `u'_y = 0` removes its column from them.

## inclined_restore

Rotates the local values of a node back to the global axes.

Equation: `v = T^T v'`.

Steps: the pair of values at index `3 node, 3 node + 1` is replaced by `(c x - s y, s x + c y)` (code: `rot2` with the sign of `sin` changed). The rotation `v3` is unchanged.

Range and errors: `Error::InvalidInput` for `cos` and for `node` (`3 node + 3 > v.len()`).

Derivation: `T` is orthogonal (`T T^T = I` when `c^2 + s^2 = 1`), so the inverse of `T` is `T^T`; applying `T^T` to `v'` gives `v`.
