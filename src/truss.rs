//! Linear elastic analysis of a plane truss: displacements, reactions and bar forces.
//!
//! Status: planned. Row `TRUSS-SOLVE` writes this module and its test file `tests/truss.rs`,
//! and sets `status: implemented` in `spec/truss.yaml`. Nothing else is in this file yet.
//!
//! The model is `crate::model::Truss` (nodes, bars, supports, nodal loads). A node has the
//! degrees of freedom `ux, uy`: global index `2 * node + j`. Results go into caller slices:
//! `disp` and `react` hold one value per degree of freedom (`n = truss.dofs()`), `work` holds
//! at least `crate::model::work_len(n) = n * (n + 1)` values, and `out` of `bar_forces` one
//! value per bar (tension positive). The reaction of a fixed component is the force that
//! the support applies to the node; of a spring component `-spring * u`; of a free
//! component 0.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn truss_solve<T: Float>(truss: &Truss<'_, T>, work: &mut [T], disp: &mut [T],
//!     react: &mut [T]) -> Result<(), Error>
//! pub fn bar_forces<T: Float>(truss: &Truss<'_, T>, disp: &[T], out: &mut [T])
//!     -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/truss.yaml` | `truss_solve`, `bar_forces` | `values.tsv truss_solve`, `bar_forces` |
//!
//! Input rules (checked first, in this order): `truss.check()` (names `nodes`, `bars`,
//! `supports`, `loads`); then `truss_solve`: `crate::model::check_slices(n, work, disp,
//! react)` (`work`, `disp`, `react`); `bar_forces`: `disp.len() == n` (`disp`),
//! `out.len() == truss.bars.len()` (`out`). A mechanism: `Error::Unstable { dof }` with the
//! global degree of freedom of the failed pivot. A result that is not finite:
//! `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `solve`; the order of the sums matters):
//!
//! ```text
//! 1. fixed[d] = OR of the fix flags of every support of the node; spring[d] = the sum of
//!    the springs (in the order of the supports). The free degrees of freedom in index
//!    order get the numbers 0..nf.
//! 2. K = work[0 .. nf*nf] (row-major, set to 0), rhs = work[nf*nf .. nf*nf + nf] (set to 0).
//! 3. For each bar in order: kg = crate::element::truss_global_stiffness(e, area, start node,
//!    end node), dof list [2s, 2s+1, 2e, 2e+1]; add kg[a][b] to K for each pair of free dofs.
//! 4. For each load in order: add force[j] to rhs at each free dof of its node.
//! 5. Add spring[d] to the diagonal of K for each free dof d.
//! 6. crate::linalg::ldlt_solve(K, rhs); Unstable { dof: j } becomes Unstable { dof: the
//!    global index of free number j }.
//! 7. disp: the solution at the free dofs, 0 at the fixed dofs.
//! 8. react = 0; for each bar in order: (c, s, l) = crate::element::direction; p = e * (area /
//!    l); force = p * (c * (u2x - u1x) + s * (u2y - u1y)); add [-(c * force), -(s * force),
//!    c * force, s * force] to react at its fixed dofs. Then for each load in order subtract
//!    force[j] at its fixed dofs. Then react[d] = -(spring[d] * disp[d]) at each free dof.
//! bar_forces: force of step 8 for each bar.
//! ```
