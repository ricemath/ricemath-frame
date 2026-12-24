# ricemath-frame for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the joints, the bars, the supports and the loads.
The library tells you how far each joint moves, what force each support gives, and what forces act inside each bar.
It only calculates forces and movements. It does not say if a design is safe.

Source folder: <https://github.com/ricemath/ricemath-frame/tree/main/fortran>

## Install

You need `gfortran`, the Fortran package manager `fpm`, and Rust (`cargo`) to build the C library.

```sh
git clone https://github.com/ricemath/ricemath-frame
cd ricemath-frame
cargo build --release -p ricemath-frame-capi
lib="$PWD/target/release"
cd fortran
fpm run --example cantilever --link-flag "-L$lib -Wl,-rpath,$lib"
```

To use it in your own `fpm` project, add this to your `fpm.toml`, with the path of your copy:

```toml
[dependencies]
ricemath_frame = { path = "../ricemath-frame/fortran" }
```

Give the same `--link-flag` when you build your project.

## Example

A steel beam 2 m long is fixed in a wall. A load of 10 kN pushes down on its tip.

```fortran
program cantilever
  use, intrinsic :: iso_c_binding
  use ricemath_frame
  implicit none
  real(c_double), target :: nodes(2, 2)
  type(rm_frame_member), target :: members(1)
  type(rm_frame_support), target :: supports(1)
  type(rm_frame_nodal_load), target :: loads(1)
  type(rm_frame_frame) :: beam
  type(rm_frame_error_detail) :: detail
  real(c_double) :: work(100), disp(6), react(6), out(6)
  integer(c_int32_t) :: code

  ! A steel beam 2 m long, fixed in a wall, with 10 kN down on its tip (units: kN and m).
  nodes(:, 1) = [0.0d0, 0.0d0]
  nodes(:, 2) = [2.0d0, 0.0d0]
  members(1) = rm_frame_member(start=0, end=1, e=200.0d6, area=0.005d0, inertia=8.0d-5, &
      release=RM_FRAME_RELEASE_NEITHER)
  supports(1)%node = 0
  supports(1)%fix = [1, 1, 1]
  loads(1)%node = 1
  loads(1)%force = [0.0d0, -10.0d0, 0.0d0]

  beam%nodes = c_loc(nodes)
  beam%n_nodes = 2
  beam%members = c_loc(members)
  beam%n_members = 1
  beam%supports = c_loc(supports)
  beam%n_supports = 1
  beam%loads = c_loc(loads)
  beam%n_loads = 1

  code = rm_frame_frame_solve(beam, work, size(work, kind=c_size_t), disp, 6_c_size_t, &
      react, 6_c_size_t, detail)
  if (code /= RM_FRAME_OK) then
    print "(2a)", "error: ", rm_frame_chars(detail%reason)
    error stop
  end if
  print "(a,f9.5,a)", "tip moves    ", disp(5), " m"
  print "(a,f9.3,a)", "wall force   ", react(2), " kN"
  print "(a,f9.3,a)", "wall moment  ", react(3), " kN m"

  ! A call that the library rejects: the length is not more than 0.
  code = rm_frame_fef_uniform(-5.0d0, 0.0d0, out, detail)
  print "(6a)", "rejected: ", rm_frame_string(rm_frame_error_kind_name(code)), ", ", &
      rm_frame_chars(detail%field), ": ", rm_frame_chars(detail%reason)
end program cantilever
```

Output:

<!-- expected output of fortran/example/cantilever.f90 -->
```text
tip moves     -0.00167 m
wall force      10.000 kN
wall moment     20.000 kN m
rejected: invalid_input, l: must be finite and greater than 0
```

## How to read an error

Each function gives back a status code. `0` (`RM_FRAME_OK`) means success. A wrong input does not stop your program.

- `rm_frame_error_kind(code)` gives the kind: `RM_FRAME_INVALID_INPUT`, `RM_FRAME_UNSTABLE`, `RM_FRAME_NO_VALUE`, `RM_FRAME_NULL_POINTER`, `RM_FRAME_PANIC` or `RM_FRAME_UNKNOWN_ERROR`.
- `rm_frame_string(rm_frame_error_kind_name(code))` gives the kind as text.
- Pass a `type(rm_frame_error_detail)` as the last argument to learn more. It is optional. `rm_frame_chars(detail%field)` names the wrong input and `rm_frame_chars(detail%reason)` says why.

## Rules for every function

- Numbers are `real(c_double)`. Each function also has a `_f32` form for `real(c_float)`.
- Counts and lengths are `integer(c_size_t)`. Node and member numbers start at 0.
- Tables are flat and row by row: entry `row * columns + column`. Nodes are `nodes(2, n_nodes)`. Member end forces are `out(6, n_members)`.
- Global `x` points right, `y` up, and turns are counterclockwise.
- A model (`rm_frame_frame` or `rm_frame_truss`) holds C pointers. Give your arrays the `target` attribute and set them with `c_loc`, as in the example.
- Use consistent units.

## Functions

In the words below, `NoValue` is the kind `RM_FRAME_NO_VALUE` and `Unstable` is `RM_FRAME_UNSTABLE`.

### work_len

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

Call: `rm_frame_work_len(n, out, detail)`

- **Inputs:** `n`, the count of degrees of freedom (a whole number, from 2 times the number of nodes or 3 times the number of nodes). `n * (n + 1)` must fit in the whole-number type.
- **Result:** the number `n * (n + 1)`.
- **It fails when:** it does not return an error. A very large `n` makes the number too big for the type.

### frame_local_stiffness

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

Call: `rm_frame_frame_local_stiffness(e, a, i, l, out, detail)`

- **Inputs:** `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units.
- **Result:** a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`).

### frame_global_stiffness

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

Call: `rm_frame_frame_global_stiffness(e, a, i, start, end, out, detail)`

- **Inputs:** `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.

### truss_global_stiffness

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

Call: `rm_frame_truss_global_stiffness(e, a, start, end, out, detail)`

- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different.
- **Result:** a 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **It fails when:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.

### released_local_stiffness

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

Call: `rm_frame_released_local_stiffness(e, a, i, l, release, out, detail)`

- **Inputs:** `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`.
- **Result:** a 6 by 6 table in local axes. A hinged end carries no moment.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite.

### fef_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

Call: `rm_frame_fef_uniform(w, l, out, detail)`

- **Inputs:** `w` is the load for each length (finite, force per length). `l` is the member length (more than 0).
- **Result:** six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite.

### fef_partial_uniform

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

Call: `rm_frame_fef_partial_uniform(w, a, b, l, out, detail)`

- **Inputs:** `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite.

### fef_point

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

Call: `rm_frame_fef_point(p, a, l, out, detail)`

- **Inputs:** `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.

### fef_couple

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

Call: `rm_frame_fef_couple(m, a, l, out, detail)`

- **Inputs:** `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.

### fef_linear

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

Call: `rm_frame_fef_linear(w1, w2, a, b, l, out, detail)`

- **Inputs:** `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite.

### fef_axial_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

Call: `rm_frame_fef_axial_uniform(n, l, out, detail)`

- **Inputs:** `n` is the load for each length along the member (finite). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **It fails when:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite.

### fef_axial_point

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

Call: `rm_frame_fef_axial_point(p, a, l, out, detail)`

- **Inputs:** `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.

### fef_thermal

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

Call: `rm_frame_fef_thermal(e, a, i, alpha, dt, dt_grad, depth, out, detail)`

- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0).
- **Result:** six end forces in local axes: an axial pair and a moment pair.
- **It fails when:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite.

### released_fixed_end

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

Call: `rm_frame_released_fixed_end(l, fef, release, out, detail)`

- **Inputs:** `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`.
- **Result:** six end forces for the member with the hinge.
- **It fails when:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite.

### local_load

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

Call: `rm_frame_local_load(qx, qy, start, end, out, detail)`

- **Inputs:** `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each length in local axes.
- **It fails when:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.

### projected_load

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

Call: `rm_frame_projected_load(qy, start, end, out, detail)`

- **Inputs:** `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each member length in local axes.
- **It fails when:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.

### truss_solve

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

Call: `rm_frame_truss_solve(model, work, work_len, disp, disp_len, react, react_len, detail)`

- **Inputs:** `truss` is the model (see `truss_check`). `work` is a list of at least `work_len(n)` numbers, where `n` is 2 times the number of nodes. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units.
- **Result:** `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite.

### bar_forces

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

Call: `rm_frame_bar_forces(model, disp, disp_len, out, out_len, detail)`

- **Inputs:** `truss` is the model. `disp` is the result of `truss_solve` (exactly 2 times the number of nodes numbers). `out` is a list that the function fills, one number for each bar.
- **Result:** `out` holds the axial force of each bar. A pull is positive.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable.

### frame_solve

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

Call: `rm_frame_frame_solve(model, work, work_len, disp, disp_len, react, react_len, detail)`

- **Inputs:** `frame` is the model (see `frame_check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is 3 times the number of nodes. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite.

### member_end_forces

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

Call: `rm_frame_member_end_forces(model, disp, disp_len, out, out_len, detail)`

- **Inputs:** `frame` is the model. `disp` is the result of `frame_solve` (exactly 3 times the number of nodes numbers). `out` is a list of 6-number rows that the function fills, one row for each member.
- **Result:** each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite.

### section_forces

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

Call: `rm_frame_section_forces(q, w, n, l, x, out, detail)`

- **Inputs:** `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** three numbers `[N, V, M]` at `x`.
- **It fails when:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.

### section_deflection

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

Call: `rm_frame_section_deflection(d, e, i, w, l, x, out, detail)`

- **Inputs:** `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** two numbers `[u, v]`: the movement along the member and across it at `x`.
- **It fails when:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.

### truss_check

Call: `rm_frame_truss_check(model, detail)`

- **Inputs:** a truss model.
- **Result:** whether the model is valid.

### frame_check

Call: `rm_frame_frame_check(model, detail)`

- **Inputs:** a frame model.
- **Result:** whether the model is valid.

### frame_solve_with_axial

Call: `rm_frame_frame_solve_with_axial(model, axial, axial_len, work, work_len, disp, disp_len, react, react_len, detail)`

- **Inputs:** a frame model, the axial force of each member (pull is positive), and work and result lists with their lengths.
- **Result:** the node movements and support forces with the effect of the axial forces.

### frame_solve_prescribed

Call: `rm_frame_frame_solve_prescribed(model, prescribed, prescribed_len, work, work_len, disp, disp_len, react, react_len, detail)`

- **Inputs:** a frame model, a given movement for each degree of freedom (used where a support holds it), and work and result lists.
- **Result:** the node movements and support forces.

### frame_solve_p_delta

Call: `rm_frame_frame_solve_p_delta(model, max_iter, tol, axial, axial_len, work, work_len, disp, disp_len, react, react_len, iterations, detail)`

- **Inputs:** a frame model, the largest number of steps, a tolerance, and work and result lists.
- **Result:** the axial forces, movements and support forces of the second-order solution, and the number of steps used.

### truss_solve_imposed

Call: `rm_frame_truss_solve_imposed(model, strain, strain_len, prescribed, prescribed_len, work, work_len, disp, disp_len, react, react_len, detail)`

- **Inputs:** a truss model, the initial strain of each bar, a given movement for each degree of freedom, and work and result lists.
- **Result:** the node movements and support forces.

### bar_forces_imposed

Call: `rm_frame_bar_forces_imposed(model, strain, strain_len, disp, disp_len, out, out_len, detail)`

- **Inputs:** a truss model, the initial strain of each bar and the node movements.
- **Result:** the axial force of each bar (pull is positive).

### frame_local_geometric_stiffness

Call: `rm_frame_frame_local_geometric_stiffness(n, l, out, detail)`

- **Inputs:** axial force `n` (pull is positive) and length `l` (length units).
- **Result:** a 6 by 6 table of the added stiffness in member axes.

### frame_global_geometric_stiffness

Call: `rm_frame_frame_global_geometric_stiffness(n, start, end, out, detail)`

- **Inputs:** axial force `n` and the end points `[x, y]`.
- **Result:** a 6 by 6 table of the added stiffness in global axes.

### timoshenko_local_stiffness

Call: `rm_frame_timoshenko_local_stiffness(e, g, a, a_shear, i, l, out, detail)`

- **Inputs:** modulus `e` and shear modulus `g` (force per area), area `a` and shear area `a_shear`, second moment of area `i` (length to the 4th power), length `l`.
- **Result:** a 6 by 6 stiffness table of a beam that also deforms in shear.

### timoshenko_global_stiffness

Call: `rm_frame_timoshenko_global_stiffness(e, g, a, a_shear, i, start, end, out, detail)`

- **Inputs:** `e`, `g`, `a`, `a_shear`, `i` and the end points.
- **Result:** the same table in global axes.

### spring_local_stiffness

Call: `rm_frame_spring_local_stiffness(e, a, i, l, k1, k2, out, detail)`

- **Inputs:** `e`, `a`, `i`, `l` and the rotational spring stiffness `k1`, `k2` of the ends (moment per radian).
- **Result:** a 6 by 6 stiffness table of a member with spring joints.

### spring_fixed_end

Call: `rm_frame_spring_fixed_end(e, i, l, k1, k2, fef, out, detail)`

- **Inputs:** `e`, `i`, `l`, `k1`, `k2` and six fixed-end forces.
- **Result:** the six fixed-end forces with spring joints.

### section_forces_point

Call: `rm_frame_section_forces_point(q, p, a, l, x, out, detail)`

- **Inputs:** end forces `q`, point load `p` at distance `a`, length `l`, place `x`.
- **Result:** the three numbers `[N, V, M]` at `x`.

### section_forces_linear

Call: `rm_frame_section_forces_linear(q, w1, w2, a, b, l, x, out, detail)`

- **Inputs:** end forces `q`, a load from `w1` to `w2` between `a` and `b`, length `l`, place `x`.
- **Result:** the three numbers `[N, V, M]` at `x`.

### section_forces_couple

Call: `rm_frame_section_forces_couple(q, m, a, l, x, out, detail)`

- **Inputs:** end forces `q`, couple `m` at `a`, length `l`, place `x`.
- **Result:** the three numbers `[N, V, M]` at `x`.

### section_deflection_point

Call: `rm_frame_section_deflection_point(d, e, i, p, a, l, x, out, detail)`

- **Inputs:** end movements `d`, `e`, `i`, point load `p` at `a`, length `l`, place `x`.
- **Result:** the two movements `[u, v]` at `x`.

### section_deflection_linear

Call: `rm_frame_section_deflection_linear(d, e, i, load, l, x, out, detail)`

- **Inputs:** end movements `d`, `e`, `i`, the load `[w1, w2, a, b]`, length `l`, place `x`.
- **Result:** the two movements `[u, v]` at `x`.

### section_deflection_couple

Call: `rm_frame_section_deflection_couple(d, e, i, m, a, l, x, out, detail)`

- **Inputs:** end movements `d`, `e`, `i`, couple `m` at `a`, length `l`, place `x`.
- **Result:** the two movements `[u, v]` at `x`.

### ldlt_solve

Call: `rm_frame_ldlt_solve(a, a_len, b, n, detail)`

- **Inputs:** a symmetric `n` by `n` matrix `a` and a right side `b`.
- **Result:** `b` holds the solution; `a` is overwritten.

### half_bandwidth

Call: `rm_frame_half_bandwidth(a, a_len, n, out, detail)`

- **Inputs:** a symmetric `n` by `n` matrix.
- **Result:** the half bandwidth, a count.

### band_from_dense

Call: `rm_frame_band_from_dense(a, a_len, n, bw, band, band_len, detail)`

- **Inputs:** a symmetric `n` by `n` matrix and its half bandwidth `bw`.
- **Result:** the band storage of the matrix.

### band_ldlt_solve

Call: `rm_frame_band_ldlt_solve(band, band_len, bw, b, n, detail)`

- **Inputs:** a matrix in band storage, `bw`, and a right side `b`.
- **Result:** `b` holds the solution.

### inclined_rotation

Call: `rm_frame_inclined_rotation(cos, sin, out, detail)`

- **Inputs:** the cosine and sine of the support angle.
- **Result:** a 3 by 3 rotation table.

### inclined_restrain

Call: `rm_frame_inclined_restrain(k, k_len, f, n, node, cos, sin, detail)`

- **Inputs:** stiffness `k`, loads `f`, size `n`, node number (from 0), cosine and sine.
- **Result:** `k` and `f` changed for a support on a slope.

### inclined_restore

Call: `rm_frame_inclined_restore(v, n, node, cos, sin, detail)`

- **Inputs:** movements `v`, size `n`, node number, cosine and sine.
- **Result:** `v` turned back to global axes.

### frame3d_rotation

Call: `rm_frame_frame3d_rotation(start, end, up, out, detail)`

- **Inputs:** end points `[x, y, z]` and an up direction.
- **Result:** a 3 by 3 rotation table.

### frame3d_local_stiffness

Call: `rm_frame_frame3d_local_stiffness(e, g, area, iy, iz, j, l, out, detail)`

- **Inputs:** `e`, `g`, area, second moments `iy`, `iz`, torsion constant `j`, length `l`.
- **Result:** a 12 by 12 stiffness table of a member in space.

### frame3d_global_stiffness

Call: `rm_frame_frame3d_global_stiffness(e, g, area, iy, iz, j, start, end, up, out, detail)`

- **Inputs:** `e`, `g`, area, `iy`, `iz`, `j`, end points and up direction.
- **Result:** the 12 by 12 table in global axes.

### frame3d_amplify_p_delta_af

Call: `rm_frame_frame3d_amplify_p_delta_af(first_order, p, p_cr, out, detail)`

- **Inputs:** a first-order value, an axial load `p` and a critical load `p_cr` (both force units).
- **Result:** the enlarged value.

### frame3d_combine

Call: `rm_frame_frame3d_combine(cases, factors, count, len, out, detail)`

- **Inputs:** `count` load cases of `len` numbers each, and one factor for each case.
- **Result:** the weighted sum of the cases.

### check_slices

Call: `rm_frame_check_slices(n, work, disp, react, out, detail)`

- **Inputs:** the size `n` and the lengths of the work, movement and reaction lists.
- **Result:** the needed count, or an error if a list is too short.

### error_kind

Call: `rm_frame_error_kind(code)`

- **Inputs:** a status code.
- **Result:** the kind of error (1 to 6, or 0).

### error_kind_name

Call: `rm_frame_error_kind_name(code)`

- **Inputs:** a status code.
- **Result:** the name of the kind (convert it with `rm_frame_string`).

### version

Call: `rm_frame_version()`

- **Inputs:** nothing.
- **Result:** the version of the library (convert it with `rm_frame_string`).

Not in this language: batch_kernel, fef_couple_batch, fef_point_batch, fef_uniform_batch

## Numbers with an uncertainty

Plain calls do not change. This section is for a program that has a standard deviation for an input.

Plain call: `code = rm_frame_fef_uniform(-5.0d0, 4.0d0, out)`.

Uncertain call: use `ricemath_frame_uncertain` instead of `ricemath_frame` (it gives all the names of the plain module) and give a `measured(value, std_dev)` for each input, in the same order, with a `measured_result` as the output: `code = rm_frame_fef_uniform(measured(-5.0d0, 0.25d0), measured(4.0d0, 0.1d0), res)`. The optional argument `corr` is the correlation matrix. `res%value`, `res%std_dev` and `res%gradient` (outputs by inputs) hold the result.

How to read the note: `res%note(k)` is 0 for output k, or kind + 256 * (input position + 1); `note_kind`, `note_input` and `note_text` read it. Kind 1 is near_limit: the result is valid and the status is 0. Kind 2 is unavailable: value and std_dev are NaN. A negative, infinite or NaN std_dev is an error with status 7.

## Release notes

- 0.1.1: first Fortran binding, with every function of the C library, in `real(c_double)` and `real(c_float)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
