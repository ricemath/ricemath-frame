# Methods of src/frame3d.rs

The module doc names two books (Przemieniecki; Timoshenko and Gere) with locators missing and the source text not read. Each section below has its own derivation from the starting equations.

## rotation

Gives the local axes of a member as the rows `x`, `y`, `z` of a rotation matrix from `start`, `end` and the vector `up`. Local `x` runs from start to end, `y` lies in the plane of `x` and `up`, `z = x cross y`.

Equation: `x = (end - start) / L`; `p = up - (up . x) x`; `y = p / |p|`; `z = x cross y`.

Steps: check `start`, `end`, `up` finite; `L = |end - start|` positive (`InvalidInput` name `end`); the projection `p`; `y = p / |p|`; error `up` (`InvalidInput`) when `|p| <= 64 eps |up|` (a vector that is zero or along the member).

Range and errors: `Error::InvalidInput` for `start`, `end`, `up` in that order.

Derivation: a right-handed orthonormal frame needs `x` along the member. Its `z` is perpendicular to both `x` and `up`, so `z` is parallel to `x cross up`, and `x cross up` is zero only when `up` is parallel to `x` (then no result). Normalising gives `z = (x cross up) / |x cross up|`. Then `y = z cross x` completes the frame with `x cross y = z`, because for orthonormal right-handed `x, y, z` the cyclic rule gives `z cross x = y`. Expanding the triple product, `z cross x = (x cross up) cross x / |x cross up| = (up (x . x) - x (up . x)) / |x cross up| = (up - (up . x) x) / |x cross up|`, and since `|x cross up| = |up - (up . x) x|` (the length of the component of `up` perpendicular to `x`), this is the normalised `p` of the code. So the two descriptions are the same frame, and `z = x cross y` is `x cross (z cross x) = z`. The code tests `|p|` against `64 eps |up|`, which refuses a vector that is parallel up to rounding error; the exact rule is "no result if `up` is parallel to `x`".

## local_stiffness

Gives the 12 x 12 local stiffness matrix of a member (bar, St Venant shaft, two bending planes, no shear deformation, no warping). The order of the dofs is `[u, v, w, theta_x, theta_y, theta_z]` at the start, then the same at the end.

Equation: bar `+-E A / L` on `(0, 6)`; shaft `+-G J / L` on `(3, 9)`; plane `x-y` (bending about `z`, `I_z`) on `[v1, theta_z1, v2, theta_z2]` = dofs `[1, 5, 7, 11]`: the block `E I_z / L^3 [[12, 6L, -12, 6L], [6L, 4L^2, -6L, 2L^2], [-12, -6L, 12, -6L], [6L, 2L^2, -6L, 4L^2]]`; plane `x-z` (bending about `y`, `I_y`) on `[w1, theta_y1, w2, theta_y2]` = dofs `[2, 4, 8, 10]`: the same block with the sign of every coupling between a translation and a rotation changed.

Steps: `check_section` (all of `e`, `g`, `area`, `iy`, `iz`, `j` and `l` finite and positive); `elastic` sets the bar and shaft entries and adds the two bending blocks; the sign `-1` is passed for the plane `x-z`; each row finite.

Range and errors: `Error::InvalidInput` for a section value or `l`; `Error::NoValue` for a non-finite entry.

Derivation: bar: `E A u'' = 0` with `u(0) = u1`, `u(L) = u2` gives `u` linear and the end force `E A (u2 - u1) / L`, so the stiffness is `E A / L` with the signs `+` on the diagonal and `-` off it. Shaft: the same with `G J` and the twist. Bending in the plane `x-y`: `E I v'''' = 0` has the cubic solutions; the end forces `V = E I v'''` and `M = E I v''` follow. A unit `v1 = 1` with `theta1 = v2 = theta2 = 0` gives `v = 1 - 3 xi^2 + 2 xi^3` (`xi = x / L`), so `v'' = (-6 + 12 xi) / L^2` and `v''' = 12 / L^3`; the shear at the start is `12 E I / L^3` and the moment at the start `-E I v''(0) -> 6 E I / L^2` (the sign of the beam convention with the end moment as a force on the member). A unit `theta1 = 1` gives `v = L (xi - 2 xi^2 + xi^3)`, `v'' = (-4 + 6 xi) / L`, and the end moments are `4 E I / L` at the start and `2 E I / L` at the end. By symmetry and the Maxwell reciprocity of the work, the matrix is symmetric: this fills the block above. In the plane `x-z`, the rotation about `y` is `theta_y = -w'` (a positive rotation about `y` lowers `w` when `x` increases), so each coupling between `w` and `theta_y` has the opposite sign, while the entries between two translations or between two rotations do not change; this is the `sign` argument of `bending`. There is no coupling between the bar, the shaft and the two planes because the equations are separate.

## global_stiffness

Gives the 12 x 12 stiffness matrix of a member in global axes.

Equation: `K = T^T k T`, `T = blockdiag(R, R, R, R)` with `R` the matrix of `rotation` (rows `x`, `y`, `z`) and `k` the matrix of `local_stiffness`.

Steps: `axes` (`L`, `R`); `local_stiffness(section, L)`; `rotate_matrix` forms `T^T k T` block by block with 3 x 3 products; each entry finite.

Range and errors: as `local_stiffness` and `rotation`.

Derivation: the local displacements of the 4 nodal vectors (two translations, two rotations) are `u_l = T u_g`, where each 3-vector `v_g` of global components becomes `R v_g` (the rows of `R` are the local axes in global components). The forces are transformed in the same way, `f_l = T f_g`, because forces and moments are vectors with the same components. The strain energy has the same value in both systems (equal work): `1/2 u_l^T k u_l = 1/2 u_g^T K u_g`. Putting `u_l = T u_g` gives `u_g^T T^T k T u_g`, so `K = T^T k T`. Since `R` is orthogonal (`R^T R = I`) the matrix `T` is orthogonal and `K` has the same eigenvalues as `k`.

## solve

Solves a space frame to first order: displacements and support reactions.

Equation: `K_ff d_f = F_f - sum of T^T fef` with `K = sum of T^T k T` over the members (`k` the local stiffness with the releases) and the supports with springs added to the diagonal; reactions `R = sum of T^T (k T d + fef) - F` at the fixed dofs and `-(spring) d` at the free spring dofs.

Steps: `check`; `step` with zero axial forces: for each member the global matrix and the global fixed-end forces; free dofs numbered in index order; `K` and `rhs` in `work`; nodal loads; springs; `ldlt_solve`; displacements 0 at fixed dofs; reactions from the member end forces and the nodal loads; each value finite.

Range and errors: `Error::InvalidInput` for a bad model or buffer; `Error::Unstable` with the global dof for a mechanism; `Error::NoValue` for a non-finite result.

Derivation: for each member the end forces on the member in local axes are `q = k u_l + fef` (the stiffness law plus the forces of the load with both ends fixed), `u_l = T d`. The forces on the joint are `-T^T q`. The assembly is the equilibrium of each joint with compatible displacements: the member end displacements at a joint equal the joint displacement. A joint at a free dof is in equilibrium when the nodal load `F` and the member forces add to zero: `sum T^T q = F`, i.e. `sum T^T k T d + sum T^T fef = F`, so `K d = F - sum T^T fef`. The rows of the free dofs form the reduced system `K_ff d_f = F_f - fef part`; the supported dofs have `d = 0`. The same sum at a supported dof gives its reaction. The system is linear and symmetric, so `ldlt_solve` is used; a zero pivot means a mechanism.

## solve_p_delta_gs

Solves to second order by the geometric-stiffness P-Delta iteration.

Equation: `(K_e + K_g(N)) d_f = F_f - sum of T^T fef`, `N^(k+1) = (q_6 - q_0) / 2` for each member, `N^(0) = 0`.

Steps: `check`, `max_iter >= 1`, `tol` positive, `axial` of the member count, buffers; `axial` and `disp` set to 0; loop: `step` (assembly with `add_geometric` for each member, solve, reactions) gives `change` and `size`; then the axial force of each member from the end forces; stop when `change / tol <= size`; `Error::NoValue` when `max_iter` is used up.

Range and errors: as `solve`, plus `max_iter` and `tol`.

Derivation: the second-order work of the axial force `N` (tension positive) in the two bending planes is `(N / 2) integral of (v'^2 + w'^2) dx`. With the cubic shape functions of each plane the matrix is `N / (30 L)` times `[[36, 3L, -36, 3L], [3L, 4 L^2, -3L, -L^2], [-36, -3L, 36, -3L], [3L, -L^2, -3L, 4 L^2]]` (see `frame_solve_with_axial` for the integrals: `6/5`, `1/10`, `2 L / 15`, `-L / 30` times `N / L`) on `[v1, theta_z1, v2, theta_z2]`, and the same matrix with the sign of the translation-rotation couplings changed on `[w1, theta_y1, w2, theta_y2]` (the `add_geometric` function; `theta_y = -w'`). Total `K = K_e + K_g(N)`, transformed with `T^T . T`. The axial force depends on the solution, so repeat from `N = 0`: solve, then `N = (q_6 - q_0) / 2` from the end forces, until the change of displacement is small (the stop rule of the code). A solution exists while `K` is positive definite; the solver reports `Unstable` otherwise.

## amplify_p_delta_af

Amplifies a first-order sway value by the amplified first-order P-Delta method (arguments `first_order`, `p`, `p_cr`).

Equation: `result = first_order / (1 - p / p_cr)` for `0 <= p < p_cr`.

Steps: check `first_order` finite; `p_cr` positive; `0 <= p < p_cr`; the quotient; the result finite (`NoValue`).

Range and errors: `Error::InvalidInput` for `first_order`, `p_cr`, `p` in that order; `Error::NoValue` for an overflow.

Derivation: let `k` be the first-order sway stiffness, `H` the lateral load and `x` the sway. The first-order sway is `x1 = H / k`. With the compression `P` the second-order force (the P-Delta effect) is proportional to the sway `x`; call it `c x`. At `P = P_cr` the structure has sway without any `H`, so `k x = c x` there, i.e. `c = k` at `P = P_cr`; for a different `P` the force is proportional to `P`, so `c = k P / P_cr`. Equilibrium: `k x = H + (P / P_cr) k x`. Then `k x (1 - P / P_cr) = H` and `x = (H / k) / (1 - P / P_cr) = x1 / (1 - P / P_cr)`. For `P` equal to `p_cr` or larger the formula has no valid meaning, so it is refused.

## frame3d::member_end_forces

Gives the local end forces of each member, `k T u + fef`, to first order.

Equation: `q = k T d + fef` for each member, with `T = blockdiag(R, R, R, R)`.

Steps: `check`; `disp.len() == 6 n` and finite; `out.len() == members.len()`; for each member `forces(parts(frame, i, m, 0), dofs, disp)` (the local displacement `T d`, the matrix product with `k`, plus `fef`).

Range and errors: `Error::InvalidInput` for `frame`, `disp`, `out`; `Error::NoValue` for a non-finite value.

Derivation: the stiffness law of the member in local axes is `q = k u_l + fef` (see `solve`): `k u_l` is the force that the end displacements need, and `fef` is the force that the member load needs with both ends fixed. The local displacement is `u_l = T d`. The sum is linear, so the result is exact for the displacements from `solve`. The end forces are in local axes, with the sign of the stiffness law (forces on the member ends).

## combine

Adds result vectors of load cases, each times its factor (linear superposition).

Equation: `out[i] = sum over c of factors[c] cases[c][i]`.

Steps: each case as long as `out`; each case and `factors` finite; `factors.len() == cases.len()`; the sum in the order of the cases, starting from 0; each value finite.

Range and errors: `Error::InvalidInput` for `cases`, `factors`; `Error::NoValue` for a non-finite sum.

Derivation: the equations of the model are linear (`K d = F` with `K` independent of `d` in the first-order theory), so if `d_c` solves `K d_c = F_c` then `K (sum a_c d_c) = sum a_c K d_c = sum a_c F_c`. The same holds for the reactions and for the end forces, which are linear in `d` and in the load. So the result for the combined load `sum a_c F_c` is the sum of the results of the cases times `a_c`. This does not hold for a second-order result, where `K` depends on the load.

