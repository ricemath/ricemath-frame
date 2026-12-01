//! Linear elastic analysis of a plane frame: displacements, reactions, member end forces.
//!
//! Status: planned. Row `FRAME-SOLVE` writes this module and its test file `tests/frame.rs`,
//! and sets `status: implemented` in `spec/frame.yaml`. Nothing else is in this file yet.
//! It uses the module `release` (row `RELEASES`).
//!
//! The model is `crate::model::Frame` (nodes, members with end releases, supports, nodal
//! loads, member loads as local fixed-end forces). A node has the degrees of freedom
//! `ux, uy, rz`: global index `3 * node + j`. Results go into caller slices: `disp` and
//! `react` hold one value per degree of freedom (`n = frame.dofs()`), `work` holds at least
//! `crate::model::work_len(n) = n * (n + 1)` values, and `out` of `member_end_forces` one
//! `[N1, V1, M1, N2, V2, M2]` per member (local axes, forces on the member). The reaction of
//! a fixed component is the force or moment that the support applies to the node; of a
//! spring component `-spring * u`; of a free component 0. A node rotation with no stiffness
//! (every member end at the node released, no rotational support or spring) is a mechanism:
//! `Error::Unstable`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn frame_solve<T: Float>(frame: &Frame<'_, T>, work: &mut [T], disp: &mut [T],
//!     react: &mut [T]) -> Result<(), Error>
//! pub fn member_end_forces<T: Float>(frame: &Frame<'_, T>, disp: &[T], out: &mut [[T; 6]])
//!     -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/frame.yaml` | `frame_solve`, `member_end_forces` | `values.tsv frame_solve`, `member_end_forces` |
//!
//! Input rules (checked first, in this order): `frame.check()` (names `nodes`, `members`,
//! `supports`, `loads`, `member_loads`); then `frame_solve`:
//! `crate::model::check_slices(n, work, disp, react)` (`work`, `disp`, `react`);
//! `member_end_forces`: `disp.len() == n` (`disp`), `out.len() == frame.members.len()`
//! (`out`). A mechanism: `Error::Unstable { dof }` with the global degree of freedom of the
//! failed pivot. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `element`, `to_global`, `rotate`, `solve`):
//!
//! ```text
//! T u (local from global) per end: [c*x + s*y, c*y - s*x, rz]; T^T q: [c*x - s*y, s*x + c*y, m]
//! Per member (in order): (c, s, l) = crate::element::direction(start node, end node);
//!   k = crate::release::released_local_stiffness(e, area, inertia, l, release);
//!   fef = the sum (start from 0, in the order of frame.member_loads) of the fef of its
//!         member loads, then crate::release::released_fixed_end(l, fef, release);
//!   kg = crate::element::frame_global_stiffness(...) when release is Neither, else
//!        T^T k T: kt[r][c] = sum over m in order (from 0) of k[r][m] * t[m][c], then
//!        kg[r][c] = sum over m in order (from 0) of t[m][r] * kt[m][c]
//!        (t = the 6x6 block rotation [[c, s, 0], [-s, c, 0], [0, 0, 1]] twice)
//! 1. fixed and spring per dof as in the module truss; free dofs in index order 0..nf.
//! 2. K = work[0 .. nf*nf] (row-major, set to 0), rhs = work[nf*nf .. nf*nf + nf] (set to 0).
//! 3. For each member in order: subtract T^T fef from rhs at its free dofs, then add kg[a][b]
//!    to K for each pair of free dofs (dof list [3s, 3s+1, 3s+2, 3e, 3e+1, 3e+2]).
//! 4. For each load in order: add force[j] to rhs at each free dof of its node.
//! 5. Add spring[d] to the diagonal of K for each free dof d.
//! 6. crate::linalg::ldlt_solve(K, rhs); Unstable { dof: j } becomes Unstable { dof: the
//!    global index of free number j }.
//! 7. disp: the solution at the free dofs, 0 at the fixed dofs.
//! 8. react = 0; for each member in order: q[r] = (sum over m in order, from 0, of
//!    k[r][m] * ul[m]) + fef[r] with ul = T u_e; add T^T q to react at its fixed dofs. Then
//!    for each load in order subtract force[j] at its fixed dofs. Then react[d] =
//!    -(spring[d] * disp[d]) at each free dof.
//! member_end_forces: q of step 8 for each member.
//! ```
