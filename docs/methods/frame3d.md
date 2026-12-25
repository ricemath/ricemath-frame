# Methods of src/frame3d.rs

The module doc names two books (Przemieniecki; Timoshenko and Gere) with locators missing and the source text not read. No section below is derived yet; each stays in the gap list.

## rotation

Gives the local axes of a member as the rows `x`, `y`, `z` of a rotation matrix from `start`, `end` and the vector `up`. Local `x` runs from start to end, `y` lies in the plane of `x` and `up`, `z = x cross y`. Not derived or cited yet.

## local_stiffness

Gives the 12 x 12 local stiffness matrix of a member (bar, St Venant shaft, two bending planes, no shear deformation, no warping). Not derived or cited yet.

## global_stiffness

Gives the 12 x 12 stiffness matrix of a member in global axes. Not derived or cited yet.

## solve

Solves a space frame to first order: displacements and support reactions. Not derived or cited yet.

## solve_p_delta_gs

Solves to second order by the geometric-stiffness P-Delta iteration. Not derived or cited yet.

## amplify_p_delta_af

Amplifies a first-order sway value by the amplified first-order P-Delta method (arguments `first_order`, `p`, `p_cr`). Not derived or cited yet.

## frame3d::member_end_forces

Gives the local end forces of each member, `k T u + fef`, to first order. Not derived or cited yet.

## combine

Adds result vectors of load cases, each times its factor (linear superposition). Not derived or cited yet.
