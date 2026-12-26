# Methods of src/frame.rs

## frame_solve

Solves a plane frame (supports, springs, end releases, nodal and member loads): displacements `disp` and reactions `react`.

Equations: `K_ff u_f = F_f - sum of T^T fef` with `K = sum of T^T k T` over the members, `k` the released local stiffness, `fef` the released fixed-end forces.

Steps (as coded): for each member: `(c, s, l) = direction`; `k = released_local_stiffness`; `fef` = the sum of the member-load `fef` values, then `released_fixed_end`; `kg` = `frame_global_stiffness` when the release is `Neither`, else `T^T k T` by explicit sums in order. Free dofs are numbered in index order; `K` and `rhs` are in `work`; for each member subtract `T^T fef` from `rhs` and add `kg` at the free-dof pairs; add the nodal loads and the springs; `ldlt_solve`; `disp` = solution (0 at fixed dofs); reactions from the member end forces `q = k T u + fef`, `T^T q` added at the fixed dofs, minus the nodal loads, and `-(spring disp)` at free dofs.

Range and errors: `frame.check()`, then `check_slices`; `Error::Unstable` with the global dof of the failed pivot for a mechanism; `Error::NoValue` for a non-finite result.

Derivation: the member end forces in local axes are `q = k u_local + fef` (the stiffness law plus the forces of the load with the ends fixed), with `u_local = T u`. Equilibrium of a node needs the sum of `T^T q` of the members at the node and the nodal load to be 0 at each free dof. Substituting `q` gives `sum T^T k T u = F - sum T^T fef`, that is `K u = F - sum T^T fef`; only the free rows are solved, the fixed dofs have the known displacement 0. At a fixed dof, the same sum gives the support reaction.

## member_end_forces

Gives the local end forces `[N1, V1, M1, N2, V2, M2]` of each member from the displacements.

Equation: `q = k T u + fef` per member.

Steps: `frame.check()`, `disp.len() == n`, `out.len() == members.len()`; for each member, the same `k`, `fef`, `T` as in `frame_solve`, `ul = T u_e`, `q[r] = (sum over m of k[r][m] ul[m]) + fef[r]` summed in order.

Derivation: see `frame_solve`: `q = k u_local + fef` is the stiffness law of the member with the load on it.

## frame_solve_with_axial

Solves with the released elastic stiffness plus the consistent geometric stiffness for given axial forces `axial` (tension positive, one for each member).

Equation: `(K_e + K_g(N)) u_f = F_f - sum of T^T fef`, with `K_g` of a member the matrix `N / (30 l)` times `[[36, 3l, -36, 3l], [3l, 4 l^2, -3l, -l^2], [-36, -3l, 36, -3l], [3l, -l^2, -3l, 4 l^2]]` on the dofs `[v1, theta1, v2, theta2]` (the axial dofs get no term).

Steps: `frame.check()`, `axial.len() == members.len()`, `axial` finite, buffer lengths; the common solve: the elastic global matrix of each member, plus `frame_global_geometric_stiffness(N, start, end)` when `N != 0`; then as `frame_solve`.

Range and errors: as `frame_solve`; `Error::InvalidInput` for `axial`; `Error::Unstable` when the matrix is not positive definite at a pivot (for example a compression near the buckling load).

Derivation: the strain energy of a member with the axial force `N` held fixed has the second-order term `(N / 2) integral from 0 to l of v'(x)^2 dx` (the axial force does work through the shortening `v'^2 / 2` of the chord of each element of the member). Take the cubic Hermite shape `v = H(x) . [v1, theta1, v2, theta2]`. The matrix of the second-order energy is `N integral of H'^T H' dx`. With `xi = x / l` the derivatives are `H1' = (6 / l)(xi^2 - xi)`, `H2' = 1 - 4 xi + 3 xi^2`, `H3' = -H1'`, `H4' = -2 xi + 3 xi^2`, and the integrals are: `integral H1'^2 = 6 / (5 l)`, `integral H1' H2' = 1 / 10`, `integral H2'^2 = 2 l / 15`, `integral H2' H4' = -l / 30`. Multiplying by `N` and taking out `N / (30 l)` gives the entries `36`, `3 l`, `4 l^2`, `-l^2` of the matrix above (`6/5 = 36/30`, `1/10 = 3/30`, `2/15 = 4/30`, `-1/30`). The stationary energy gives the equilibrium `(K_e + K_g(N)) u = F - sum T^T fef`, where `K_g` is transformed to global axes like `K_e` (`T^T K_g T`). The fixed-end forces `fef` are those of the first-order theory. For `N = 0` the solve is `frame_solve`. For a tension `N > 0` the matrix `K_g` is positive semi-definite and stiffens the member; for a compression it softens it, and the matrix stops being positive definite at the buckling load, which the solver reports as `Unstable`.

## frame_solve_p_delta

Iterates from zero axial force, updating the tension-positive axial force as `(N2 - N1) / 2` from the elastic end forces, until the change of the displacements is small.

Equation: `u^(k) = solve(K_e + K_g(N^(k)))`, `N^(k+1)_m = (q^(k)_3 - q^(k)_0) / 2` for each member `m`, with `q = k T u + fef` (the elastic end forces) and `N^(0) = 0`.

Steps: check `frame`, `max_iter >= 1`, `tol` positive, `axial` of the member count and finite, buffers; set `axial` and `disp` to 0; loop `1..=max_iter`: the common solve with `axial` (this gives `change` = the largest `|u_new - u_old|` and `norm` = the largest `|u_new|`), then the new `axial` for each member from the end forces, finite; stop and return the count when `change / tol <= norm`.

Range and errors: as `frame_solve_with_axial`; `Error::NoValue` ("P-Delta iteration did not converge") when `max_iter` is used up; `Error::Unstable` when a matrix is not positive definite.

Derivation: the second-order problem is `(K_e + K_g(N(u))) u = F` where the axial force `N` of a member depends on the solution `u`. See `frame_solve_with_axial` for `K_g(N)`. The axial force of a member in equilibrium along its axis is constant when no axial load is on it, and the end forces are `q_0 = -N` at the start and `q_3 = N` at the end (tension positive, force on the member), so `N = (q_3 - q_0) / 2`; the mean of the two values is used because the two end values differ slightly when the numbers are not exact. Start with `N = 0` (the first-order solution), compute `u`, update `N` from the end forces, and solve again. This is a fixed-point iteration `N^(k+1) = G(N^(k))`; at the fixed point `N = G(N)` and the displacements satisfy the second-order equation. The iteration stops when the largest change of a displacement, relative to `tol`, is not greater than the largest displacement. A solution exists while `K_e + K_g(N)` is positive definite (the solver reports `Unstable` for the first non-positive pivot); the iteration can fail to converge for loads near the buckling load, which gives `NoValue`.

## frame_solve_prescribed

Solves a frame with prescribed translations and rotations at fixed components (settlement of supports).

Equation: `K_ff u_f = F_f - sum of T^T fef - K_fs u_s`, `u_s` = `prescribed` at the fixed dofs; the displacement vector is `u_f` at the free dofs and `u_s` at the fixed dofs.

Steps: `frame.check()`; `prescribed.len() == dofs`, finite; a non-zero value at a dof that is not fixed is `Error::InvalidInput` (name `prescribed`); buffers; if all values are 0, call `frame_solve`; else the common solve with `prescribed`: for each member and each free row `a`, for each column that is a fixed dof with `prescribed != 0`, add `-(K[a][b] u_s[b])` to the right side; `ldlt_solve`; `disp` takes `u_s` at fixed dofs; reactions from the end forces.

Range and errors: as `frame_solve`; `Error::InvalidInput` for `prescribed`.

Derivation: split the dofs into free (`f`) and supported (`s`). The equilibrium of the free dofs is `K_ff u_f + K_fs u_s = F_f - sum of T^T fef`. The displacements `u_s` are known (zero for a rigid support, the prescribed value for a settlement), so the product `K_fs u_s` is moved to the right side: `K_ff u_f = F_f - fef part - K_fs u_s`. The matrix `K_ff` is the same as without settlement, so the solver and the stability rule are those of `frame_solve`. The reactions follow from the rows of the supported dofs, `R_s = K_sf u_f + K_ss u_s + fef part - F_s`, which the code does with `q = k T u + fef` for each member and `T^T q`, with the full `u`.

