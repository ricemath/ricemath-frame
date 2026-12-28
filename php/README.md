# ricemath-frame for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This package calls the ricemath-frame C library from PHP 8.2 or later. You can find the end forces of a beam, the stiffness of a member, and the movement of a truss or a frame. Use your own units. Keep the same units for every number in one call. A `float` form and an uncertain form share the description of the plain function when the C library has those forms.

## Install

Copy the `php` folder next to your program. Build the C library from the repository root:

```text
cargo build --release -p ricemath-frame-capi
```

Set `RICEMATH_FRAME_LIB` to the built library file (`target/release/libricemath_frame_capi.so` on Linux). You can also copy that file into `php/lib/`. The loader tries `RICEMATH_FRAME_LIB` first, then `php/lib/`, then the system library search. If every try fails, the exception lists each path.

In the Composer file of your program, add a path repository and require this package. Use version `*`. Then run `composer update`.

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/frame": "*"}
}
```

A command-line program must start PHP with `php -d ffi.enable=1`. A web server must set `ffi.enable` to `preload` and must preload `php/src/bootstrap.php` before it serves a page. With `preload`, PHP allows FFI only in that preload file.

## Example

Save this complete program as `example.php` inside the `php` folder, or set `RICEMATH_FRAME_HOME` to that folder.

```php
<?php
declare(strict_types=1);
use RiceMath\Frame\Frame;
use RiceMath\Frame\FrameException;
$home = getenv('RICEMATH_FRAME_HOME');
if ($home === false || $home === '') {
    $home = __DIR__;
}
require $home . '/src/bootstrap.php';
$values = Frame::fefUniform(-2.0, 3.0);
$text = [];
foreach ($values as $value) {
    $text[] = rtrim(rtrim(sprintf('%.6F', $value), '0'), '.');
}
echo implode(' ', $text), "\n";
try {
    Frame::fefUniform(1.0, -1.0);
} catch (FrameException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

```text
0 3 1.5 0 3 -1.5
InvalidInput: l
```

Run it with `RICEMATH_FRAME_LIB` set to the built library:

```text
php -d ffi.enable=1 -d error_reporting=E_ALL example.php
```

## Errors

A bad call throws `RiceMath\Frame\FrameException`. Read `kind` first. It is an `ErrorKind` value: InvalidInput, Unstable, NoValue, NullPointer, Panic, UnknownError, BadStdDev, BadCorrelation, or Unavailable. `code` is the C status. `field` is the input name. `reason` is the short text. `set`, `expected`, `found`, `index`, `expectedValue`, and `foundValue` copy the C error detail. A set bit of 1, 2, 4, 8, or 16 means the matching detail field is valid.

## A result with a standard deviation

An uncertain call takes `Measured` values. `value` is the number. `stdDev` is the standard deviation. A standard deviation of 0 means the input is exact. The result is a `MeasuredOut`, or a list of them. Each result has `value`, `stdDev`, and `note`. A note of 0 means there is nothing to report. A note of 1 means near limit: the result is valid, and the nominal value plus or minus 2 standard deviations of one input leaves the allowed range. A note of 2 means unavailable: `value` and `stdDev` are not numbers. `Frame::noteText` returns the text of a note. A warning still returns success. Read `note` after every uncertain call.

## Functions

Each plain function has one row. The float form and the uncertain form use that row. A batch call has its own row. Inputs and the result use the units named in the row.

<!-- functions:start -->
Each row is one function. The float form and the uncertain form share that row.
A batch call has its own row.

| Function | Inputs | Result |
| --- | --- | --- |
| `error_kind` | `code` (consistent caller units) | one code |
| `error_kind_name` | `code` (consistent caller units) | text |
| `version` | no inputs | text |
| `frame_local_stiffness` | `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units. | a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end. Float and uncertain forms use this result unit. |
| `frame_global_stiffness` | `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point. | a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`. Float and uncertain forms use this result unit. |
| `truss_global_stiffness` | `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different. | a 4 by 4 table in the order `[x1, y1, x2, y2]`. Float and uncertain forms use this result unit. |
| `released_local_stiffness` | `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`. | a 6 by 6 table in local axes. A hinged end carries no moment. Float and uncertain forms use this result unit. |
| `released_fixed_end` | `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`. | six end forces for the member with the hinge. Float and uncertain forms use this result unit. |
| `local_load` | `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different). | two numbers `[along, across]`, the load for each length in local axes. Float and uncertain forms use this result unit. |
| `projected_load` | `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different). | two numbers `[along, across]`, the load for each member length in local axes. Float and uncertain forms use this result unit. |
| `fef_uniform` | `w` is the load for each length (finite, force per length). `l` is the member length (more than 0). | six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end. Float and uncertain forms use this result unit. |
| `fef_partial_uniform` | `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0). | six end forces. Float and uncertain forms use this result unit. |
| `fef_point` | `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0). | six end forces. Float and uncertain forms use this result unit. |
| `fef_couple` | `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0). | six end forces. Float and uncertain forms use this result unit. |
| `fef_linear` | `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0). | six end forces. Float and uncertain forms use this result unit. |
| `fef_axial_uniform` | `n` is the load for each length along the member (finite). `l` is the length (more than 0). | six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign. Float and uncertain forms use this result unit. |
| `fef_axial_point` | `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0). | six end forces. Only the two axial values are not zero. Float and uncertain forms use this result unit. |
| `fef_thermal` | `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0). | six end forces in local axes: an axial pair and a moment pair. Float and uncertain forms use this result unit. |
| `section_forces` | `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`). | three numbers `[N, V, M]` at `x`. Float and uncertain forms use this result unit. |
| `section_deflection` | `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`). | two numbers `[u, v]`: the movement along the member and across it at `x`. Float and uncertain forms use this result unit. |
| `section_forces_point` | `q` (force), `p` (force), `a` (length), `l` (length), `x` (length) | 3 numbers Float and uncertain forms use this result unit. |
| `section_forces_linear` | `q` (force), `w1` (force per length), `w2` (force per length), `a` (length), `b` (length), `l` (length), `x` (length) | 3 numbers Float and uncertain forms use this result unit. |
| `section_forces_couple` | `q` (force), `m` (force times length), `a` (length), `l` (length), `x` (length) | 3 numbers Float and uncertain forms use this result unit. |
| `section_deflection_point` | `d` (length), `e` (force per area), `i` (length to the 4th power), `p` (force), `a` (length), `l` (length), `x` (length) | 2 numbers Float and uncertain forms use this result unit. |
| `section_deflection_couple` | `d` (length), `e` (force per area), `i` (length to the 4th power), `m` (force times length), `a` (length), `l` (length), `x` (length) | 2 numbers Float and uncertain forms use this result unit. |
| `section_deflection_linear` | `d` (length), `e` (force per area), `i` (length to the 4th power), `load` (force per length), `l` (length), `x` (length) | 2 numbers Float and uncertain forms use this result unit. |
| `ldlt_solve` | `a` (length), `a_len` (consistent caller units), `b` (length), `n` (force) | one code Float and uncertain forms use this result unit. |
| `frame3d_rotation` | `start` (length), `end` (length), `up` (direction) | 9 numbers Float and uncertain forms use this result unit. |
| `frame3d_local_stiffness` | `e` (force per area), `g` (force per area), `area` (area), `iy` (length to the 4th power), `iz` (length to the 4th power), `j` (length to the 4th power), `l` (length) | 144 numbers Float and uncertain forms use this result unit. |
| `frame3d_global_stiffness` | `e` (force per area), `g` (force per area), `area` (area), `iy` (length to the 4th power), `iz` (length to the 4th power), `j` (length to the 4th power), `start` (length), `end` (length), `up` (direction) | 144 numbers Float and uncertain forms use this result unit. |
| `frame3d_amplify_p_delta_af` | `first_order` (number), `p` (force), `p_cr` (force) | one number Float and uncertain forms use this result unit. |
| `frame3d_combine` | `cases` (consistent caller units), `factors` (consistent caller units), `count` (count), `len` (count), `out` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `inclined_rotation` | `cos` (number), `sin` (number) | 9 numbers Float and uncertain forms use this result unit. |
| `inclined_restrain` | `k` (consistent caller units), `k_len` (consistent caller units), `f` (consistent caller units), `n` (force), `node` (count), `cos` (number), `sin` (number) | one code Float and uncertain forms use this result unit. |
| `inclined_restore` | `v` (consistent caller units), `n` (force), `node` (count), `cos` (number), `sin` (number) | one code Float and uncertain forms use this result unit. |
| `half_bandwidth` | `a` (length), `a_len` (consistent caller units), `n` (force) | one count Float and uncertain forms use this result unit. |
| `band_from_dense` | `a` (length), `a_len` (consistent caller units), `n` (force), `bw` (count), `band` (consistent caller units), `band_len` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `band_ldlt_solve` | `band` (consistent caller units), `band_len` (consistent caller units), `bw` (count), `b` (length), `n` (force) | one code Float and uncertain forms use this result unit. |
| `work_len` | `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type. | the number `n * (n + 1)`. |
| `frame_local_geometric_stiffness` | `n` (force), `l` (length) | 36 numbers Float and uncertain forms use this result unit. |
| `frame_global_geometric_stiffness` | `n` (force), `start` (length), `end` (length) | 36 numbers Float and uncertain forms use this result unit. |
| `timoshenko_local_stiffness` | `e` (force per area), `g` (force per area), `a` (area), `a_shear` (area), `i` (length to the 4th power), `l` (length) | 36 numbers Float and uncertain forms use this result unit. |
| `timoshenko_global_stiffness` | `e` (force per area), `g` (force per area), `a` (area), `a_shear` (area), `i` (length to the 4th power), `start` (length), `end` (length) | 36 numbers Float and uncertain forms use this result unit. |
| `spring_local_stiffness` | `e` (force per area), `a` (area), `i` (length to the 4th power), `l` (length), `k1` (moment per radian), `k2` (moment per radian) | 36 numbers Float and uncertain forms use this result unit. |
| `spring_fixed_end` | `e` (force per area), `i` (length to the 4th power), `l` (length), `k1` (moment per radian), `k2` (moment per radian), `fef` (force) | 6 numbers Float and uncertain forms use this result unit. |
| `check_slices` | `n` (force), `work` (consistent caller units), `disp` (consistent caller units), `react` (consistent caller units) | one count Float and uncertain forms use this result unit. |
| `truss_check` | `model` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `frame_check` | `model` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `truss_solve` | `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units. | `disp` holds the movement of each node. `react` holds the support force at each degree of freedom. Float and uncertain forms use this result unit. |
| `bar_forces` | `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar. | `out` holds the axial force of each bar. A pull is positive. Float and uncertain forms use this result unit. |
| `frame_solve` | `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node. | `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom. Float and uncertain forms use this result unit. |
| `member_end_forces` | `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member. | each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end. Float and uncertain forms use this result unit. |
| `frame_solve_with_axial` | `model` (consistent caller units), `axial` (consistent caller units), `axial_len` (consistent caller units), `work` (consistent caller units), `work_len` (consistent caller units), `disp` (consistent caller units), `disp_len` (consistent caller units), `react` (consistent caller units), `react_len` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `frame_solve_prescribed` | `model` (consistent caller units), `prescribed` (consistent caller units), `prescribed_len` (consistent caller units), `work` (consistent caller units), `work_len` (consistent caller units), `disp` (consistent caller units), `disp_len` (consistent caller units), `react` (consistent caller units), `react_len` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `truss_solve_imposed` | `model` (consistent caller units), `strain` (consistent caller units), `strain_len` (consistent caller units), `prescribed` (consistent caller units), `prescribed_len` (consistent caller units), `work` (consistent caller units), `work_len` (consistent caller units), `disp` (consistent caller units), `disp_len` (consistent caller units), `react` (consistent caller units), `react_len` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `bar_forces_imposed` | `model` (consistent caller units), `strain` (consistent caller units), `strain_len` (consistent caller units), `disp` (consistent caller units), `disp_len` (consistent caller units), `out` (consistent caller units), `out_len` (consistent caller units) | one code Float and uncertain forms use this result unit. |
| `frame_solve_p_delta` | `model` (consistent caller units), `max_iter` (count), `tol` (number), `axial` (consistent caller units), `axial_len` (consistent caller units), `work` (consistent caller units), `work_len` (consistent caller units), `disp` (consistent caller units), `disp_len` (consistent caller units), `react` (consistent caller units), `react_len` (consistent caller units), `iterations` (consistent caller units) | one count Float and uncertain forms use this result unit. |
| `note_text` | `note` (consistent caller units) | text |
| `fef_uniform_batch` | `w` and `l` are slices of the same length as the output slice. | one result for each member: six end forces or the error of `fef_uniform`. |
| `fef_point_batch` | `p`, `a` and `l` are slices of the same length as the output slice. | one result for each member: six end forces or the error of `fef_point`. |
| `fef_couple_batch` | `m`, `a` and `l` are slices of the same length as the output slice. | one result for each member: six end forces or the error of `fef_couple`. |
| `batch_kernel` | see the plain words below | the text `scalar` when the `simd` feature is off or the processor does not support it; `avx2` (x86-64) or `neon` (ARM64) when the `simd` feature is on and the processor supports it. |

### work_len

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

### frame_local_stiffness

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

### frame_global_stiffness

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

### truss_global_stiffness

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

### released_local_stiffness

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

### fef_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

### fef_partial_uniform

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

### fef_point

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

### fef_couple

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

### fef_uniform_batch

**In plain words:** Does the work of `fef_uniform` for many members in one call. Each result has the same bits as the single call.

### fef_point_batch

**In plain words:** Does the work of `fef_point` for many members in one call. Each result has the same bits as the single call.

### fef_couple_batch

**In plain words:** Does the work of `fef_couple` for many members in one call. Each result has the same bits as the single call.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use. It gives the text `scalar`, `avx2` or `neon`.

### fef_linear

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

### fef_axial_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

### fef_axial_point

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

### fef_thermal

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

### released_fixed_end

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

### local_load

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

### projected_load

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

### truss_solve

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

### bar_forces

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

### frame_solve

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

### member_end_forces

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

### section_forces

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

### section_deflection

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
<!-- functions:end -->

## Release notes

### 0.2.0

The first PHP package. It calls the C library of the same version.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
