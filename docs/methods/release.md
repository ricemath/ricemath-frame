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

Gives the local stiffness with shear deformation (Timoshenko beam).

Equation: with `phi = 12 E I / (G A_s l^2)`: axial `+-E A / l`; bending block `E I / (l^3 (1 + phi))` times `[[12, 6 l, -12, 6 l], [6 l, (4 + phi) l^2, -6 l, (2 - phi) l^2], [-12, -6 l, 12, -6 l], [6 l, (2 - phi) l^2, -6 l, (4 + phi) l^2]]`.

Steps: check `e`, `g`, `a`, `a_shear`, `i`, `l` positive; `phi`; `d = 1 / (1 + phi)`; the entries `12 E I d / l^3`, `6 E I d / l^2`, `(4 + phi) E I d / l`, `(2 - phi) E I d / l`; each row finite.

Range and errors: `Error::InvalidInput` for `e`, `g`, `a`, `a_shear`, `i`, `l` in that order; `Error::NoValue` for a non-finite entry.

Derivation: the shear angle `V / (G A_s)` adds to the bending flexibility. Consider the member with the start clamped and the end guided (rotation 0, translation free) under the end force `V`: the zero rotation at the end makes the moment change sign at mid-length, so each half is a cantilever of length `l / 2` under `V`. The bending deflection of one half is `V (l / 2)^3 / (3 E I) = V l^3 / (24 E I)`, the two halves give `V l^3 / (12 E I)`; the shear deflection is `V l / (G A_s)`. The total flexibility is `l^3 / (12 E I) + l / (G A_s) = l^3 / (12 E I) (1 + phi)`, with `phi = 12 E I / (G A_s l^2)`. Inverting, `V / v = 12 E I / (l^3 (1 + phi))`, which is the entry `12`. The end moment of the guided member is `V l / 2`, so `M / v = 6 E I / (l^2 (1 + phi))` (entry `6 l`). For the rotation entries clamp the end 2 and impose at the end 1 a unit rotation with `v1 = 0`. The member is a cantilever of length `l` under the end moment `M` and the end shear `V`. Its tip rotation is `M l / (E I) + V l^2 / (2 E I)` (shear strain does not rotate the section under a pure moment) and its tip deflection is `M l^2 / (2 E I) + V l^3 / (3 E I) + V l / (G A_s) = M l^2 / (2 E I) + V l^3 (1 + phi / 4) / (3 E I)`. The condition `v1 = 0` gives `V = -3 M / (2 l (1 + phi / 4)) = -6 M / (l (4 + phi))`. Put this in the rotation: `1 = M l / (E I) (1 - 3 / (4 + phi)) = M l (1 + phi) / (E I (4 + phi))`, so `M1 = (4 + phi) E I / (l (1 + phi))`. The shear is then `|V| = 6 E I / (l^2 (1 + phi))`, the entry `6 l` again (symmetry). Moment equilibrium of the member gives `M2 = V l - M1 = (6 - 4 - phi) E I / (l (1 + phi)) = (2 - phi) E I / (l (1 + phi))`. For `phi = 0` (no shear deformation) the matrix is the Bernoulli matrix of `local_stiffness`. The axial part is not changed by shear.

## timoshenko_global_stiffness

Gives the global stiffness with shear deformation.

Equation: `K = T^T k T` with `k` of `timoshenko_local_stiffness` and `T` the plane rotation (cosine `c`, sine `s`) on each node.

Steps: check the six values; `(c, s, l) = direction(start, end)`; the local entries as in `timoshenko_local_stiffness`; the global entries `xx = c^2 EA/l + s^2 q`, `xy = c s (EA/l - q)`, `yy = s^2 EA/l + c^2 q`, `q = 12 E I d / l^3`; the entries with the rotations `+-s g`, `c g`, `h`, `h2` with `g = 6 E I d / l^2`.

Range and errors: `Error::InvalidInput` for `e`, `g`, `a`, `a_shear`, `i`, then the nodes; `Error::NoValue` for a non-finite entry.

Derivation: see `timoshenko_local_stiffness` for `k`. The transformation is the equal-work one of `global_stiffness`: `K = T^T k T` with the 6 x 6 matrix `T` that rotates each node's translation vector by the angle of the member and leaves the rotation unchanged. The 2 x 2 block of the translations is `R^T diag(E A / l, q) R`, which gives `xx`, `xy` and `yy`; the coupling of a translation with a rotation, `(0, g)` in local axes, becomes `(-s g, c g)`.

## spring_local_stiffness

Gives the local stiffness with rotational end springs, `K - Kb (kr + S)^-1 Kb^T` with `Kb = K[:, [2, 5]]`, `kr = K[[2, 5], [2, 5]]` and `S = diag(k1, k2)`.

Equation: `k' = K - Kb (kr + S)^-1 Kb^T`.

Steps: check `e`, `a`, `i`, `l` positive; `spring_inverse(E I / l, k1, k2)` gives the three distinct numbers of the inverse of the 2 x 2 matrix `[[4 c + k1, 2 c], [2 c, 4 c + k2]]` with `c = E I / l` (`k1`, `k2` finite, not negative); `K = local_matrix(...)`; each entry `K[x][y] - (Kb[x] . Minv . Kb[y])`, with `Kb[x] = [K[x][2], K[x][5]]`; each row finite.

Range and errors: `Error::InvalidInput` for `e`, `a`, `i`, `l`, and `k1`, `k2` (finite and not negative); `Error::NoValue` for a non-finite entry or a singular matrix.

Derivation: add two joint rotations behind the springs: the outer rotations `theta` at the nodes and the inner rotations `r` at the member ends, joined by springs with the moment `S (theta - r)`. The rows of the member give `K [u_b; r] = f` for the dofs `u_b` (the four others) and `r`. The inner rotations have no outer load, so their rows read `K_rb u_b + kr r = S (theta - r)`, i.e. `(kr + S) r = S theta - K_rb u_b`: this is the static condensation, `r = (kr + S)^-1 (S theta - K_rb u_b)`. The forces on the other dofs are `K_bb u_b + K_br r = (K_bb - K_br (kr + S)^-1 K_rb) u_b + K_br (kr + S)^-1 S theta`, and the moment of the spring on the node is `S theta - S r = S (kr + S)^-1 kr theta + S (kr + S)^-1 K_rb u_b`. Using the identity `S - S (kr + S)^-1 S = kr (kr + S)^-1 S = S (kr + S)^-1 kr`, and `K_br - K_br (kr + S)^-1 kr = K_br (kr + S)^-1 S`, every block equals the block of `K - Kb (kr + S)^-1 Kb^T` with `theta` in the place of `r`: for the rotation rows, `kr - kr (kr + S)^-1 kr = kr (kr + S)^-1 S`. With `S = 0` it is the hinge of `released_local_stiffness`; with `S -> infinity` the term vanishes and `K` is unchanged.

## spring_fixed_end

Gives the fixed-end forces `f - Kb (kr + S)^-1 f_r` with end springs.

Equation: `f' = f - Kb (kr + S)^-1 f_r`, `f_r = [f[2], f[5]]`.

Steps: check `e`, `i`, `l` positive; `spring_inverse`; `fef` finite; `u = Minv f_r`; each entry `f[j] - (K[j][2] u[0] + K[j][5] u[1])`; finite.

Range and errors: `Error::InvalidInput` for `e`, `i`, `l`, `k1`, `k2`, `fef`; `Error::NoValue` for a non-finite value.

Derivation: fix the outer nodes (`u_b = 0`, `theta = 0`). With the load on the member, the rows of the inner rotations read `kr r + f_r = -S r` (the spring moment is `S (0 - r)`), so `(kr + S) r = -f_r`, i.e. `r = -(kr + S)^-1 f_r`. The force that the supports must give on the other dofs is `f_b + K_br r = f_b - K_br (kr + S)^-1 f_r`. On the rotation dofs the outer moment is the spring moment, `-S r = S (kr + S)^-1 f_r`, and `f_r - kr (kr + S)^-1 f_r = (kr + S - kr)(kr + S)^-1 f_r = S (kr + S)^-1 f_r`, the same value. So `f' = f - Kb (kr + S)^-1 f_r` on all six entries (with the matrix `K` of `local_matrix` for `A = 1`; the axial entries of `Kb` are zero).

