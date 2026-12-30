# Uncertain numbers: scope of the public functions

This page is made by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.

In scope: a function that takes real numbers (f64 or f32) and returns a number or a small record of
numbers. Not in scope: exact and integer functions, functions that take arrays or callbacks, batch and
SIMD functions, and helpers.

A seam is a place where the formula, a table row, a clamp or a regime changes. Rule: at a seam the
result is a **corner** when the step of the value is at most 1 % of the std_dev that the caller can
expect, and a **jump** otherwise. A typical std_dev here is 1 % of the result (a relative standard
uncertainty of 1 %), so the step limit is 1e-4 of the result. The step and the slopes (derivative with
respect to `x`, left and right of the seam) are calculated with mpmath at 50 digits, from formulas
that do not call the crate. Test numbers: `q = [1, 2, -3, -1, 4, 5]`, `l = 5`, `a = 1.5`, `p = 10`,
`m = 7`, linear load `w1 = 2`, `w2 = 6` from 1 to 3, `e*i = 100`.

## Public functions

| File | Function | Scope | Limits (input rules) or reason | Seams |
|---|---|---|---|---|
| `src/band.rs` | `half_bandwidth` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/band.rs` | `band_from_dense` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/band.rs` | `band_ldlt_solve` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/batch/kernel.rs` | `batch_kernel` | not in scope | batch function (arrays of lanes) | none |
| `src/batch.rs` | `fef_uniform_batch` | not in scope | batch function (arrays of lanes) | none |
| `src/batch.rs` | `fef_point_batch` | not in scope | batch function (arrays of lanes) | none |
| `src/batch.rs` | `fef_couple_batch` | not in scope | batch function (arrays of lanes) | none |
| `src/diagram.rs` | `section_forces` | in scope | `q`, `w`, `n` finite; `l` finite and positive; `x` finite with `0 <= x <= l`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/diagram.rs` | `section_deflection` | in scope | `d` finite; `e`, `i` finite and positive; `w` finite; `l` finite and positive; `x` finite with `0 <= x <= l`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/diagram.rs` | `section_forces_point` | in scope | `q`, `p` finite; `a` finite and not negative; `l` finite, positive and not less than `a`; `x` finite with `0 <= x <= l`. | see the seam table |
| `src/diagram.rs` | `section_forces_linear` | in scope | `q`, `w1`, `w2` finite; `a` finite and not negative; `b` finite and greater than `a`; `l` finite, positive and not less than `b`; `x` finite with `0 <= x <= l`. | see the seam table |
| `src/diagram.rs` | `section_forces_couple` | in scope | Use local end forces `q`, finite `m`, positive length `l`, and stations `a`, `x` in `[0,l]`. | see the seam table |
| `src/diagram.rs` | `section_deflection_point` | in scope | Use local end displacements `d`, positive `e`, `i`, `l`, finite `p`, and `a`, `x` in `[0,l]`. | see the seam table |
| `src/diagram.rs` | `section_deflection_couple` | in scope | Use local end displacements `d`, positive `e`, `i`, `l`, finite `m`, and `a`, `x` in `[0,l]`. | see the seam table |
| `src/diagram.rs` | `section_deflection_linear` | in scope | Use local end displacements `d`, positive `e`, `i`, `l`, finite intensities `w1`, `w2`, supplied in `load`, with `0 <= a < b <= l`, and `x` in `[0,l]`, in consistent units. | see the seam table |
| `src/element.rs` | `frame_local_stiffness` | in scope | `e`, `a`, `i` and `l` finite and greater than 0. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/element.rs` | `frame_global_stiffness` | in scope | `e`, `a` and `i` finite and greater than 0; `start` and `end` finite; `end` differs from `start`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/element.rs` | `truss_global_stiffness` | in scope | `e` and `a` finite and greater than 0; `start` and `end` finite; `end` differs from `start`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/element.rs` | `frame_local_geometric_stiffness` | in scope | see the doc comment of the function | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/element.rs` | `frame_global_geometric_stiffness` | in scope | see the doc comment of the function | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/fixed_end.rs` | `fef_uniform` | in scope | `w` finite; `l` finite and greater than zero. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/fixed_end.rs` | `fef_partial_uniform` | in scope | `w` finite; `l` finite and positive; `a` finite in `[0, l]`; `b` finite with `a < b <= l`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/fixed_end.rs` | `fef_point` | in scope | `p` finite; `l` finite and positive; `a` finite in `[0, l]`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/fixed_end.rs` | `fef_couple` | in scope | `m` finite; `l` finite and positive; `a` finite in `[0, l]`. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/frame.rs` | `frame_solve` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame.rs` | `member_end_forces` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame.rs` | `frame_solve_with_axial` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame.rs` | `frame_solve_p_delta` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame.rs` | `frame_solve_prescribed` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame3d.rs` | `rotation` | not in scope | returns an orthonormal basis built from the up vector; the input uncertainty passes through `global_stiffness` and `local_stiffness`, which have the forms | none |
| `src/frame3d.rs` | `local_stiffness` | in scope | see the doc comment of the function | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/frame3d.rs` | `global_stiffness` | in scope | Use to assemble your own system; [`solve`] does this for a model. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/frame3d.rs` | `solve` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame3d.rs` | `solve_p_delta_gs` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame3d.rs` | `amplify_p_delta_af` | in scope | see the doc comment of the function | domain limit `p < p_cr`: the factor 1/(1 - p/p_cr) grows without bound near the limit; an error above it. Not a seam. |
| `src/frame3d.rs` | `member_end_forces` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/frame3d.rs` | `combine` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/inclined.rs` | `inclined_rotation` | in scope | see the doc comment of the function | domain limit: `abs(cos^2 + sin^2 - 1) <= tolerance` (error). Not a seam. |
| `src/inclined.rs` | `inclined_restrain` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/inclined.rs` | `inclined_restore` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/linalg.rs` | `ldlt_solve` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/model.rs` | `work_len` | not in scope | exact and integer function (no real argument) | none |
| `src/model.rs` | `dofs` | not in scope | helper: method of a model type (integer or check result) | none |
| `src/model.rs` | `check` | not in scope | helper: method of a model type (integer or check result) | none |
| `src/model.rs` | `dofs` | not in scope | helper: method of a model type (integer or check result) | none |
| `src/model.rs` | `check` | not in scope | helper: method of a model type (integer or check result) | none |
| `src/model.rs` | `check_slices` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/projection.rs` | `local_load` | in scope | Use it before the `fef_` functions, when a load does not follow the member. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/projection.rs` | `projected_load` | in scope | Use it for snow on a sloping roof rafter. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/release.rs` | `released_local_stiffness` | in scope | Use it for a beam that is pinned to its neighbour. | regime chosen by the `Release` value (4 cases), not by a real input: no step on a continuous input; the 4 matrices differ by design. |
| `src/release.rs` | `timoshenko_local_stiffness` | in scope | Use for a shear-deformable frame member in local axes. | none found in src/: one formula for every positive input. |
| `src/release.rs` | `timoshenko_global_stiffness` | in scope | see the doc comment of the function | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/release.rs` | `released_fixed_end` | in scope | Use it after one of the `fef_` functions, for a member with a hinge. | regime chosen by the `Release` value (4 cases), not by a real input. |
| `src/release.rs` | `spring_local_stiffness` | in scope | see the doc comment of the function | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/release.rs` | `spring_fixed_end` | in scope | Use the same properties and springs as in [`spring_local_stiffness`]. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/thermal.rs` | `fef_thermal` | in scope | Use it when a beam is warmer than the air, or when its top is warmer than its bottom. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/truss.rs` | `truss_solve` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/truss.rs` | `bar_forces` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/truss.rs` | `truss_solve_imposed` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/truss.rs` | `bar_forces_imposed` | not in scope | takes arrays or a model by reference (and writes arrays) | none |
| `src/varying.rs` | `fef_linear` | in scope | Use it for the push of soil or water on a wall. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/varying.rs` | `fef_axial_uniform` | in scope | Use it for friction along a pipe. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/varying.rs` | `fef_axial_point` | in scope | Use for a concentrated axial force; use [`fef_axial_uniform`] for a distributed axial load, or [`crate::fef_point`] for a transverse point force. | none found in src/: one formula inside the input limits (the limits are errors, not seams). |
| `src/shape.rs` | `$u` | not in scope | macro template that generates the `_u` functions | none |
| `src/shape.rs` | `$p` | not in scope | macro template that generates the `_propagate` functions | none |
| `src/uncertain.rs` | `new` | not in scope | helper of the measured-number type, not a calculation | none |
| `src/uncertain.rs` | `exact` | not in scope | helper of the measured-number type, not a calculation | none |
| `src/uncertain.rs` | `value` | not in scope | helper of the measured-number type, not a calculation | none |
| `src/uncertain.rs` | `std_dev` | not in scope | helper of the measured-number type, not a calculation | none |

## Seam table

| Function | Seam | Step of the value | Slope left | Slope right | Result |
|---|---|---:|---:|---:|---|
| `section_forces_point` | x = a, V | 10.0 | 0.0 | 0.0 | jump |
| `section_forces_point` | x = a, M | 0.0 | 2.0 | 12.0 | corner |
| `section_forces_couple` | x = a, M | -7.0 | 2.0 | 2.0 | jump |
| `section_forces_linear` | x = a, V | 0.0 | 0.0 | 2.0 | corner |
| `section_forces_linear` | x = a, M | 0.0 | 2.0 | 2.0 | corner |
| `section_forces_linear` | x = b, V | 0.0 | 6.0 | 0.0 | corner |
| `section_forces_linear` | x = b, M | 0.0 | 10.0 | 10.0 | corner |
| `section_deflection_point` | x = l, v (load term dropped at the end) | 1.71056941446e-51 | n/a | 0.0 | corner |
| `section_deflection_point` | x = 0, v (load term dropped at the start) | 0.0 | n/a | -2.22549367638e-110 | corner |
| `section_deflection_couple` | x = l, v (load term dropped at the end) | 0.0 | n/a | 1.33638235505e-53 | corner |
| `section_deflection_couple` | x = 0, v (load term dropped at the start) | 0.0 | n/a | 5.00736077185e-111 | corner |
| `section_deflection_linear` | x = l, v (load term dropped at the end) | -8.5528470723e-52 | n/a | 6.23645098889e-52 | corner |
| `section_deflection_linear` | x = 0, v (load term dropped at the start) | 0.0 | n/a | -1.34801331255e-110 | corner |
| `section_deflection_point` | x = a, v (cubic term starts) | 0.0 | 0.02205 | 0.02205 | corner |

A `corner` row with a step of 0 has a continuous value and a slope that changes (or a higher
derivative that changes). For the `section_deflection_*` rows the slope column is the slope of the load
term at the seam (the dropped term), and the left slope is n/a. A `jump` row needs a rule in the uncertain-number layer: the result has
no valid linear propagation across that point.
