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

Solves a truss with initial bar strains and fixed support translations with `K_ff d_f = F_f - K_fs d_s`.

Equation: `K_ff d_f = F_f - f0_f - K_fs d_s`, `f0 = E A strain [-c, -s, c, s]` per bar with a minus sign for the compression that the strain causes (`f0 = -E A strain` is the force of the restrained bar, applied to the nodes as `[-c, -s, c, s]` times the bar force).

Steps: `truss.check()`; `strain.len() == bars.len()` and finite; `prescribed.len() == dofs`, finite, non-zero only at fixed dofs (`InvalidInput`, name `prescribed`); buffers; if all values are zero call `truss_solve`; else the common solve: for each bar the force `-E A strain` (from `axial` with zero displacements), the vector `[-c f, -s f, c f, s f]` subtracted from the right side, the term `-(K[i][j] d_s[j])` for each fixed dof with a non-zero value; `ldlt_solve`; reactions with the bar forces `E A (e / L - strain)`.

Range and errors: as `truss_solve`; `InvalidInput` for `strain`, `prescribed`.

Derivation: the bar force is `N = E A (e / L - strain)` where `e` is the elongation `(c, s) . (d_end - d_start)` and `strain` is the initial strain (the free length change). With both ends held, `e = 0` and the force is `N0 = -E A strain` (a bar that wants to be longer is compressed). The forces on the end nodes are `+-N (c, s)`; the part of `N` that comes from `strain` is a known joint load `E A strain` along the bar, applied to the joints as `N0 [-c, -s, c, s]`-pattern vector `f0` of the code (the force that the joints apply on the bar is `[-c, -s, c, s] N0`). Equilibrium of a free node reads `K d + f0 = F`, `K d = F - f0`. The known displacements `d_s` of the supports move to the right side: `K_ff d_f + K_fs d_s = F_f - f0_f`, so `K_ff d_f = F_f - f0_f - K_fs d_s`. For one bar with a free end and no load, `d = strain L`, and the bar force is 0.

## bar_forces_imposed

Gives the tension-positive bar forces `E A (elongation / L - strain)`.

Equation: `N = E A (c (u2x - u1x) + s (u2y - u1y)) / L - E A strain`.

Steps: `truss.check()`; `strain` of the bar count and finite; `bar_forces` for the elastic part; for each bar with `strain != 0` subtract `E A strain`, finite.

Range and errors: as `bar_forces`; `InvalidInput` for `strain`.

Derivation: the mechanical strain is the total strain (`elongation / L`) minus the initial strain, the strain that the bar has without stress. Hooke's law gives the stress `E (elongation / L - strain)` and the force `E A (elongation / L - strain)`. For small displacements the elongation is the projection of the displacement difference on the bar direction, as in `bar_forces`.

