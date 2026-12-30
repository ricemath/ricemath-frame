# Methods of src/element.rs

Shared starting equations. The Euler-Bernoulli beam-column has the end vector `[u1, v1, theta1, u2, v2, theta2]` in local axes. The axial displacement is linear: `N_a = (1 - xi, xi)` with `xi = x / l`. The transverse displacement is the cubic Hermite interpolation `v(x) = N1 v1 + N2 theta1 + N3 v2 + N4 theta2` with `eta = 1 - xi`: `N1 = eta^2 (1 + 2 xi)`, `N2 = l xi eta^2`, `N3 = xi^2 (3 - 2 xi)`, `N4 = -l xi^2 eta`. The stiffness is `k_ij = integral over [0, l] of E I N_i'' N_j'' dx` for bending and `E A N_a,i' N_a,j'` for the bar.

## frame_local_stiffness

Gives the 6 x 6 local stiffness matrix of a plane frame member (`e`, `a`, `i`, `l`).

Equation: with `p = E A / l`, `q = 12 E I / l^3`, `g = 6 E I / l^2`, `h = 4 E I / l`, `h2 = 2 E I / l`, the rows are `[p 0 0 -p 0 0]`, `[0 q g 0 -q g]`, `[0 g h 0 -g h2]`, `[-p 0 0 p 0 0]`, `[0 -q -g 0 q -g]`, `[0 g h2 0 -g h]`.

Steps: check `e`, `a`, `i`, `l` finite and positive; `axial = e (a / l)`, `flex1 = e (i / l)`, `flex2 = flex1 / l`, `flex3 = flex2 / l`; `q = 12 flex3`, `g = 6 flex2`, `h = 4 flex1`, `h2 = 2 flex1`; fill the matrix; each row must be finite (`Error::NoValue`). The divisions by `l` one at a time keep `l^3` out of the calculation.

Range and errors: `Error::InvalidInput` for `e`, `a`, `i`, `l`. No shear deformation.

Derivation: the axial part is `E A integral (1/l)^2 dx = E A / l`. For bending, `N1'' = (12 xi - 6) / l^2` and `N2'' = (6 xi - 4) / l`, `N4'' = (6 xi - 2) / l`. Then `k11 = E I / l^3 integral over [0,1] of (12 xi - 6)^2 d xi = 12 E I / l^3`; `k12 = E I / l^2 integral of (12 xi - 6)(6 xi - 4) d xi = 6 E I / l^2`; `k22 = E I / l integral of (6 xi - 4)^2 d xi = 4 E I / l`; `k24 = E I / l integral of (6 xi - 4)(6 xi - 2) d xi = 2 E I / l`. The other entries follow from the symmetry `N3'' = -N1''`, `N3(l - x) = N1(x)`, and from the end-rotation signs of `N4`. The matrix is symmetric and the rigid-body motions give zero force (rows sum to 0 for the translations).

## frame_global_stiffness

Gives the 6 x 6 global stiffness matrix of a member from `e`, `a`, `i` and the end coordinates.

Equation: `K = T^T k T`, `T = diag(R, R)` with the block `R = [[c, s, 0], [-s, c, 0], [0, 0, 1]]`. Entries: `xx = c^2 p + s^2 q`, `xy = c s (p - q)`, `yy = s^2 p + c^2 q`, `sg = s g`, `cg = c g`; rows `[xx xy -sg -xx -xy -sg]`, `[xy yy cg -xy -yy cg]`, `[-sg cg h sg -cg h2]`, and the same pattern for the end.

Steps: check `e`, `a`, `i`; `(c, s, l) = direction(start, end)` (`l = hypot(dx, dy)`); `parts(e, a, i, l)` as above; the entries above; each row must be finite (`Error::NoValue`).

Range and errors: `Error::InvalidInput` for `e`, `a`, `i`, `start`, `end` (non-finite or coincident points).

Derivation: `R` turns global components into local ones. The translation block of `T^T k T` for the local matrix `diag(p, q)` is `[[c, -s], [s, c]] diag(p, q) [[c, s], [-s, c]] = [[c^2 p + s^2 q, c s (p - q)], [c s (p - q), s^2 p + c^2 q]]`. The coupling of the local `y` force with the rotation is `g` in local `y`, which is the global vector `(-s g, c g)`. The rotation entries `h`, `h2` are unchanged.

## truss_global_stiffness

Gives the 4 x 4 global stiffness matrix of a truss bar.

Equation: `p = E A / l`; `K = p [[cc, cs, -cc, -cs], [cs, ss, -cs, -ss], [-cc, -cs, cc, cs], [-cs, -ss, cs, ss]]` with `cc = c c`, `cs = c s`, `ss = s s`.

Steps: check `e`, `a` positive; `(c, s, l)` from `direction`; `p = e (a / l)`; the entries `p (c c)`, `p (c s)`, `p (s s)`; each row must be finite.

Range and errors: `Error::InvalidInput` for `e`, `a`, `start`, `end`.

Derivation: a bar carries only an axial force. The local stiffness `p [[1, -1], [-1, 1]]` acts on the end displacements along the bar `d = (c, s) . u`. So the force on a node is `+-p ((c, s) . (u2 - u1)) (c, s)`, whose matrix is `p (c, s)^T (c, s)` for the same-node block and the negative of it for the cross block.

## frame_local_geometric_stiffness

Gives the consistent geometric stiffness matrix of a member with the axial force `n` (tension positive) and the length `l`.

Equation: `k_g = n integral over [0, l] of N_i' N_j' dx` for the transverse Hermite functions, which gives `q = 36 n / (30 l)`, `g = 3 n / 30`, `h = 4 n l / 30`, `h2 = -n l / 30` in the layout of `frame_local_stiffness` with `p = 0`.

Steps: check `n` finite, `l` positive; `base = n / 30`; `q = 36 (base / l)`; `g = 3 base`; `h2 = -(l base)`; `h = -4 h2`; fill with the same layout; each row must be finite.

Range and errors: `Error::InvalidInput` for `n`, `l`.

Derivation: with `xi = x / l`, `N1' = -6 xi (1 - xi) / l`, `N2' = (1 - xi)(1 - 3 xi)`, `N4' = xi (3 xi - 2)`. Then `integral of N1'^2 dx = 36 / l integral of xi^2 (1 - xi)^2 d xi = 36 / (30 l)`; `integral of N1' N2' dx = -6 integral of xi (1 - xi)^2 (1 - 3 xi) d xi = 1/10`; `integral of N2'^2 dx = l integral of (1 - xi)^2 (1 - 3 xi)^2 d xi = 2 l / 15`; `integral of N2' N4' dx = l integral of (1 - xi)(1 - 3 xi) xi (3 xi - 2) d xi = -l / 30`. Multiplying by `n` gives `q`, `g`, `h = 4 n l / 30` and `h2`. The other entries follow by symmetry as in `frame_local_stiffness`.

## frame_global_geometric_stiffness

Gives the global geometric stiffness matrix from `n` and the end coordinates.

Equation: `K_g = T^T k_g T` with `xx = s^2 q`, `xy = -c s q`, `yy = c^2 q`, `sg = s g`, `cg = c g`, and the layout of `frame_global_stiffness`.

Steps: check `n` finite; `(c, s, l) = direction(start, end)`; the local matrix of `frame_local_geometric_stiffness(n, l)`; read `q`, `g`, `h`, `h2`; the entries above; each row must be finite.

Range and errors: `Error::InvalidInput` for `n`, `start`, `end`.

Derivation: the same as `frame_global_stiffness` with `p = 0`: `[[c, -s], [s, c]] diag(0, q) [[c, s], [-s, c]] = [[s^2 q, -c s q], [-c s q, c^2 q]]`.
