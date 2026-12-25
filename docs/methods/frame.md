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

Solves with the released elastic stiffness plus the consistent geometric stiffness for given axial forces. Not derived or cited yet.

## frame_solve_p_delta

Iterates from zero axial force, updating the tension-positive axial force as `(N2 - N1) / 2` from the elastic end forces. Not derived or cited yet.

## frame_solve_prescribed

Solves a frame with prescribed translations and rotations at fixed components. Not derived or cited yet.
