# Methods of src/model.rs

## work_len

Gives the length of the `work` slice that the solvers need for `n` degrees of freedom.

Equation: `work_len(n) = n (n + 1)` (a count: the matrix `n x n` and the right side `n`).

Steps: one product; no iteration; no error.

Definition: the number of values of the dense system that the solvers keep in `work`: `n * n` for the matrix and `n` for the right-hand side.

## Truss::dofs

Gives the number of degrees of freedom of a truss: `2 * nodes.len()` (a count).

Definition: a truss node has the two degrees of freedom `ux`, `uy`; the function multiplies the node count by 2.

## Frame::dofs

Gives the number of degrees of freedom of a frame: `3 * nodes.len()` (a count).

Definition: a frame node has the three degrees of freedom `ux`, `uy`, `rz`; the function multiplies the node count by 3.

## Truss::check

Checks that a truss description is complete and valid.

Steps in order: the nodes (`check_nodes`); for each bar: the end indices, `e` positive, `area` positive, a non-zero length; then the supports (3 flags per node replaced by 2 degrees of freedom) and the loads. The first fault gives `Error::InvalidInput` with the name `nodes`, `bars`, `supports` or `loads`.

Definition: a truss model is valid when every number is finite, every index is a node, every bar has a positive `e` and `area` and a length greater than 0, and every support and load names a node; the function tests these conditions in the order above.

## Frame::check

Checks that a frame description is complete and valid.

Steps in order: the nodes; for each member: the end indices, `e`, `area`, `inertia` positive, a non-zero length; the supports and the loads with 3 degrees of freedom per node; then each member load has a member index in range and finite `fef` values. The first fault gives `Error::InvalidInput` with the name `nodes`, `members`, `supports`, `loads` or `member_loads`.

Definition: a frame model is valid when the conditions of the truss model hold with `inertia` positive and the member loads name a member of the model with finite fixed-end forces; the function tests them in the order above.

## check_slices

Checks the lengths of the slices of a solve of a structure with `n` degrees of freedom.

Steps in order: `work.len() >= work_len(n)` (`work`), `disp.len() == n` (`disp`), `react.len() == n` (`react`); the first fault gives `Error::InvalidInput` with that name.

Definition: the slices are valid when they have the lengths that the solvers write; the function compares the three lengths.
