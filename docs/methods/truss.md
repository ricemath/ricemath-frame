# Methods of src/truss.rs

## truss_solve

Solves a plane truss: displacements `disp` and reactions `react`.

Equations: `K_ff u_f = F_f` for the free degrees of freedom, `K = sum of the bar matrices` (`truss_global_stiffness`), springs added to the diagonal; reactions from the bar forces.

Steps (as coded): number the free dofs in index order; `K = work[0..nf*nf]`, `rhs` after it, both set to 0; for each bar add its 4 x 4 matrix at the pairs of free dofs; for each load add the force to `rhs` at the free dofs; add each spring to the diagonal of its free dof; `ldlt_solve(K, rhs)` with `Unstable { dof }` mapped to the global index; `disp` = solution at free dofs, 0 at fixed dofs; `react = 0`, then for each bar `force = p (c (u2x - u1x) + s (u2y - u1y))` with `p = E A / l`, add `[-c force, -s force, c force, s force]` at the fixed dofs; subtract each load at its fixed dofs; at free dofs `react = -(spring * disp)`.

Range and errors: `truss.check()` first, then `check_slices`; `Error::Unstable` for a mechanism; `Error::NoValue` for a non-finite result.

Derivation: for the displacement vector `u` the bar force is `N = E A (elongation) / l`, whose elongation is `(c, s) . (u2 - u1)`; the force that the bar applies to its end nodes is `+-N (c, s)`. Equilibrium of each free node, load plus bar forces equal to 0, gives `K_ff u_f = F_f`. At a fixed dof the support force balances the bar forces and the load, which is the reaction formula above.

## bar_forces

Gives the axial force of each bar (tension positive) from the displacements.

Equation: `N = E A / l (c (u2x - u1x) + s (u2y - u1y))`.

Steps: `disp.len() == n` and `out.len() == bars.len()`; for each bar: `(c, s, l) = direction`, `p = e (area / l)`, `force = p (...)`.

Derivation: the elongation of a bar for small displacements is the projection of the displacement difference on the bar direction; the force is `E A` times the strain, `elongation / l`.

## truss_solve_imposed

Solves a truss with initial bar strains and fixed support translations with `K_ff d_f = F_f - K_fs d_s`. Not derived or cited yet.

## bar_forces_imposed

Gives the tension-positive bar forces `E A (elongation / L - strain)`. Not derived or cited yet.
