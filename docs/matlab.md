# ricemath.frame, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

In MATLAB and Octave you call each function as `ricemath.frame.<name>(...)`. The library gives displacements, reactions and member forces. It never says that a design is safe.

## Install

This binding is in this repository only. It is in no package registry, so you build it from a checkout. Octave 8 or later builds it on Linux. MATLAB R2018a or later can build it with `mex` (the `-R2018a` API). You need Rust, a C compiler, `mkoctfile` (Octave) or `mex` (MATLAB), and Python 3 for the package list. These steps work today.

### Build with Octave

Use Octave 8 or later, `mkoctfile`, a C compiler, Rust and Python 3 (for enumerating the package index). From the
repository root, these are the Linux build commands used by the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-frame-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_frame_mex.mex
```

In Octave, from the repository root, add absolute paths and run the example or build a package:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
run(fullfile(root, 'matlab', 'examples', 'example.m'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', 'ricemath_frame_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-frame');
```

`build_pkg` returns `ricemath-frame-<version>.tar.gz` under `out_dir`, outside the checkout, and cleans up staging
on return or failure. The archive contains source helpers, generated `+ricemath`, the supplied MEX binary,
DESCRIPTION, INDEX (from `gen_mex.py --list`) and both licences. Rebuild for each host ABI and platform. Remove the
installation with `pkg('uninstall', '-local', 'ricemath-frame')`.

### Build with MATLAB

Build the C static library as above, using a Rust target compatible with MATLAB's compiler. On Linux, the MATLAB
command is:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_frame_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_frame_mex');
```

Add the absolute source paths as above; adapt libraries for the host compiler. MATLAB is not run by the gate (no
licence); `checkcode` is an owner step (D54). The package builder and `%!test` runner require Octave.

After `addpath` (or `pkg('load', 'ricemath-frame')` in Octave) there is no import line. Call the functions by their full package name, for example `ricemath.frame.fef_uniform(10, 4)`.

## Quick start

This program gets four results and then shows an error. It uses test numbers in one set of units. `%.12g` fixes the print format.

```matlab
% EXAMPLE  Plane mechanics with test numbers in a consistent set of units.
% Copyright (c) 2026 Kevin J. Rice
k = ricemath.frame.frame_local_stiffness(100, 2, 4, 2);
fprintf('axial stiffness %.12g\n', k(1));
f = ricemath.frame.fef_uniform(10, 4);
fprintf('fixed-end forces %.12g %.12g %.12g %.12g %.12g %.12g\n', f);
q = ricemath.frame.section_forces(f, 10, 0, 4, 2);
fprintf('section forces %.12g %.12g %.12g\n', q);
p = ricemath.frame.local_load(single(0), single(-10), single([0; 0]), single([3; 4]));
fprintf('local load %.12g %.12g\n', p);
[out, err] = ricemath.frame.fef_uniform(1, 0);
fprintf('error %.12g %s %s empty %.12g\n', err.status, err.kind_name, err.field, isempty(out));
```

<!-- expected output of matlab/examples/example.m -->
```text
axial stiffness 100
fixed-end forces 0 -20 -13.3333333333 0 -20 13.3333333333
section forces -0 0 -6.66666666667
local load -8 -6
error 513 invalid_input l empty 1
```

The file is [example.m](https://github.com/ricemath/ricemath-frame/blob/main/matlab/examples/example.m).

## Functions

All functions are in the package `ricemath.frame`. Use `out = ricemath.frame.name(arguments)` or `[out, err] = ricemath.frame.name(arguments)`.

### Models

Arguments are real numeric arrays. All-double arguments
select f64; any single argument converts all to single and selects `_f32`. `version` and `error_kind` have no
`_f32` export; `work_len` counts. MATLAB names have no `_f32` suffix. Fixed-size vectors are columns: points `2×1`,
end vectors `6×1`, linear loads `[w1; w2; a; b]`. Element, load and section calls batch over trailing dimensions,
broadcasting scalars; outputs have shape `result_length × 1 × batch_dimensions`. Stiffness matrices are columns in
C row order: use `reshape(out, 6, 6).'` or `reshape(out, 4, 4).'` for matrices. Dynamic model and slice calls
accept vectors; `ldlt_solve` takes a flat row-order matrix and returns only the solution, leaving inputs unchanged.

A flat model starts with `[n_nodes; n_elements; n_supports; n_loads]` (plus `n_member_loads` for frames), then
node, element, support, nodal-load and member-load records in this C order:

| Record | Values per record |
|---|---|
| node | `x, y` |
| bar | `start, end, e, area` |
| member | `start, end, e, area, inertia, release` |
| support | `node, fix_x, fix_y, fix_r, spring_x, spring_y, spring_r` |
| nodal load | `node, fx, fy, moment` |
| member load | `member, N1, V1, M1, N2, V2, M2` |

Indices are zero-based; releases are 0 (neither), 1 (start), 2 (end), 3 (both). Trusses require zero rotational
flags, springs and moments. Flatten records with `reshape(records.', [], 1)`; the gateway allocates work buffers.
Solvers return `[disp; react]`, each with two entries per truss node or three per frame node;
P-delta adds `[axial; iterations]`. Force recovery returns one value per bar or six per member. A success result is never a struct.

Index of functions:

- [`bar_forces`](#bar_forces)
- [`bar_forces_imposed`](#bar_forces_imposed)
- [`check_slices`](#check_slices)
- [`error_kind`](#error_kind)
- [`fef_axial_point`](#fef_axial_point)
- [`fef_axial_uniform`](#fef_axial_uniform)
- [`fef_couple`](#fef_couple)
- [`fef_linear`](#fef_linear)
- [`fef_partial_uniform`](#fef_partial_uniform)
- [`fef_point`](#fef_point)
- [`fef_thermal`](#fef_thermal)
- [`band_from_dense`](#band_from_dense)
- [`band_ldlt_solve`](#band_ldlt_solve)
- [`half_bandwidth`](#half_bandwidth)
- [`inclined_restore`](#inclined_restore)
- [`inclined_restrain`](#inclined_restrain)
- [`inclined_rotation`](#inclined_rotation)
- [`fef_uniform`](#fef_uniform)
- [`frame3d_amplify_p_delta_af`](#frame3d_amplify_p_delta_af)
- [`frame3d_combine`](#frame3d_combine)
- [`frame3d_global_stiffness`](#frame3d_global_stiffness)
- [`frame3d_local_stiffness`](#frame3d_local_stiffness)
- [`frame3d_rotation`](#frame3d_rotation)
- [`frame_check`](#frame_check)
- [`frame_global_geometric_stiffness`](#frame_global_geometric_stiffness)
- [`frame_global_stiffness`](#frame_global_stiffness)
- [`frame_local_geometric_stiffness`](#frame_local_geometric_stiffness)
- [`frame_local_stiffness`](#frame_local_stiffness)
- [`frame_solve`](#frame_solve)
- [`frame_solve_p_delta`](#frame_solve_p_delta)
- [`frame_solve_prescribed`](#frame_solve_prescribed)
- [`frame_solve_with_axial`](#frame_solve_with_axial)
- [`ldlt_solve`](#ldlt_solve)
- [`local_load`](#local_load)
- [`member_end_forces`](#member_end_forces)
- [`projected_load`](#projected_load)
- [`released_fixed_end`](#released_fixed_end)
- [`released_local_stiffness`](#released_local_stiffness)
- [`section_deflection`](#section_deflection)
- [`section_deflection_couple`](#section_deflection_couple)
- [`section_deflection_linear`](#section_deflection_linear)
- [`section_deflection_point`](#section_deflection_point)
- [`section_forces`](#section_forces)
- [`section_forces_couple`](#section_forces_couple)
- [`section_forces_linear`](#section_forces_linear)
- [`section_forces_point`](#section_forces_point)
- [`spring_fixed_end`](#spring_fixed_end)
- [`spring_local_stiffness`](#spring_local_stiffness)
- [`timoshenko_global_stiffness`](#timoshenko_global_stiffness)
- [`timoshenko_local_stiffness`](#timoshenko_local_stiffness)
- [`truss_check`](#truss_check)
- [`truss_global_stiffness`](#truss_global_stiffness)
- [`truss_solve`](#truss_solve)
- [`truss_solve_imposed`](#truss_solve_imposed)
- [`version`](#version)
- [`work_len`](#work_len)

### `bar_forces`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

- **Call:** `out = ricemath.frame.bar_forces(model, disp)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `disp` | double column vector one entry per degree of freedom, or single | length, radians for frames | Displacement range, n values | none |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Bar forces as a column (force). Entries of `out`: axial bar forces.
- **Errors:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [3; 3; 2; 1; 0; 0; 4; 0; 2; 3; 0; 1; 100; 2; 0; 2; 100; 2; 1; 2; 100; 2; 0; 1; 1; 0; 0; 0; 0; 1; 0; 1; 0; 0; 0; 0; 2; 0; -10; 0];
out = ricemath.frame.bar_forces(model, [0; 0; 0.001; 0; 0.0005; -0.002]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.05 -0.0769230769231 -0.0769230769231
```

- **Method:** It multiplies the stiffness of each bar by the change of its length.

### `bar_forces_imposed`

**In plain words:** Tells you the axial force in each truss bar when the bars have an initial strain.

- **Call:** `out = ricemath.frame.bar_forces_imposed(model, strain, disp)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `strain` | double column vector one entry per bar, or single | unitless | One finite initial strain per bar | elongation positive |
  | `disp` | double column vector one entry per degree of freedom, or single | length, radians for frames | Displacement range, n values | none |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Bar forces as a column (force). Entries of `out`: axial bar forces.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [3; 3; 2; 1; 0; 0; 4; 0; 2; 3; 0; 1; 100; 2; 0; 2; 100; 2; 1; 2; 100; 2; 0; 1; 1; 0; 0; 0; 0; 1; 0; 1; 0; 0; 0; 0; 2; 0; -10; 0];
out = ricemath.frame.bar_forces_imposed(model, [0; 0; 0], [0; 0; 0.001; 0; 0.0005; -0.002]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.05 -0.0769230769231 -0.0769230769231
```

- **Method:** It multiplies the elastic strain of each bar by `E A`, with the initial strain taken out.

### `band_from_dense`

**In plain words:** Copies the lower band of a symmetric matrix.

- **Call:** `out = ricemath.frame.band_from_dense(a, n, bw)`. Pass a `single` argument to run in single precision.
- **Inputs:** `a` has n² values in row order, `n` is the order, `bw` is the half-bandwidth.
- **Result:** n (bw + 1) values; row i holds A[i][i-d] at i (bw + 1) + d.
- **Errors:** the inputs are not valid. Identifiers: `ricemath:frame:<kind name>`.

### `band_ldlt_solve`

**In plain words:** Solves a symmetric positive definite banded system.

- **Call:** `out = ricemath.frame.band_ldlt_solve(band, bw, b)`. Pass a `single` argument to run in single precision.
- **Inputs:** `band` is as `band_from_dense` returns it; `b` has n values.
- **Result:** one column with the solution.
- **Errors:** the inputs are not valid. Identifiers: `ricemath:frame:<kind name>`.

### `half_bandwidth`

**In plain words:** Finds the half-bandwidth of a matrix.

- **Call:** `out = ricemath.frame.half_bandwidth(a, n)`. Pass a `single` argument to run in single precision.
- **Inputs:** `a` has n² values in row order.
- **Result:** one integer value.
- **Errors:** the inputs are not valid. Identifiers: `ricemath:frame:<kind name>`.

### `inclined_restore`

**In plain words:** Turns the values of a node from local to global axes.

- **Call:** `out = ricemath.frame.inclined_restore(v, node, cos, sin)`. Pass a `single` argument to run in single precision.
- **Inputs:** `v` has n values, `node` starts at zero, cos² + sin² = 1.
- **Result:** n values.
- **Errors:** the inputs are not valid. Identifiers: `ricemath:frame:<kind name>`.

### `inclined_restrain`

**In plain words:** Fixes the local y direction of a node on an inclined support.

- **Call:** `out = ricemath.frame.inclined_restrain(k, f, node, cos, sin)`. Pass a `single` argument to run in single precision.
- **Inputs:** `k` has n² values, `f` has n values, `node` starts at zero.
- **Result:** the new k in row order, then the new f.
- **Errors:** the inputs are not valid. Identifiers: `ricemath:frame:<kind name>`.

### `inclined_rotation`

**In plain words:** Builds the rotation matrix of an inclined support.

- **Call:** `out = ricemath.frame.inclined_rotation(cos, sin)`. Pass a `single` argument to run in single precision.
- **Inputs:** cos² + sin² = 1.
- **Result:** 9 values in row order.
- **Errors:** the inputs are not valid. Identifiers: `ricemath:frame:<kind name>`.

### `check_slices`

**In plain words:** Checks that the work, displacement and reaction lists are long enough for a solver.

- **Call:** `out = ricemath.frame.check_slices(n, work, disp, react)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | double scalar, or single | consistent units | Unitless degree-of-freedom count, safe nonnegative integer | see meaning |
  | `work` | double column vector n(n+1) entries, or single | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | double column vector one entry per degree of freedom, or single | length, radians | Displacement range, n values | none |
  | `react` | double column vector one entry per degree of freedom, or single | force, force times length | Reaction range, n values | none |

- **Result:** type double column vector (single when any input is single). Meaning and unit: TRUE when buffer lengths match (unitless). Entries of `out`: checked `n`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.check_slices(2, [0; 0; 0; 0; 0; 0], [0; 0], [0; 0]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
2
```

- **Method:** It compares each list length with the length that `n` needs.

### `error_kind`

**In plain words:** Tells you the kind of an error from its status code.

- **Call:** `out = ricemath.frame.error_kind(code)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. This function has one precision only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `code` | double scalar, or single | none | Status code from an error struct | whole number |

- **Result:** type double column vector (single when any input is single). Meaning and unit: low eight bits of status. Entries of `out`: low eight bits of status.
- **Errors:** none from the calculation. A wrong argument class or size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.error_kind(513);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1
```

- **Method:** It keeps the low eight bits of the status code.

### `fef_axial_point`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

- **Call:** `out = ricemath.frame.fef_axial_point(p, a, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | double scalar, or single | force | Point force | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance from start | finite in [0,l] |
  | `l` | double scalar, or single | length | Member length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_axial_point(10, 2, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-5 0 0 -5 0 0
```

- **Method:** It shares the force between the two ends in the ratio of the distances.

### `fef_axial_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

- **Call:** `out = ricemath.frame.fef_axial_uniform(n, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | double scalar, or single | force/length | Axial distributed load | finite |
  | `l` | double scalar, or single | length | Member length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_axial_uniform(10, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-20 0 0 -20 0 0
```

- **Method:** It shares the total load `n·l` equally between the two ends.

### `fef_couple`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

- **Call:** `out = ricemath.frame.fef_couple(m, a, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | double scalar, or single | force times length | Couple | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance | finite in [0,l] |
  | `l` | double scalar, or single | length units | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_couple(10, 2, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 3.75 2.5 0 -3.75 2.5
```

- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### `fef_linear`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

- **Call:** `out = ricemath.frame.fef_linear(w1, w2, a, b, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | double scalar, or single | force/length | Load at a | finite |
  | `w2` | double scalar, or single | force/length | Load at b | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Load start | finite and nonnegative, a < b |
  | `b` | double column vector n×1, or single | length | Load end | finite with a < b <= l |
  | `l` | double scalar, or single | length | Member length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_linear(10, 20, 1, 3, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -13.8125 -13.0416666667 0 -16.1875 14.4583333333
```

- **Method:** It integrates the straight-line load against the beam shape functions.

### `fef_partial_uniform`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

- **Call:** `out = ricemath.frame.fef_partial_uniform(w, a, b, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | double scalar, or single | force/length | Local transverse load | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Start distance | finite in [0,l] |
  | `b` | double column vector n×1, or single | length | End distance | finite in (a,l] |
  | `l` | double scalar, or single | length units | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_partial_uniform(10, 1, 3, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -10 -9.16666666667 0 -10 9.16666666667
```

- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### `fef_point`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

- **Call:** `out = ricemath.frame.fef_point(p, a, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | double scalar, or single | force | Local transverse force | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance | finite in [0,l] |
  | `l` | double scalar, or single | length units | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_point(10, 2, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -5 -5 0 -5 5
```

- **Method:** It uses the beam shape functions at the place of the force.

### `fef_thermal`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

- **Call:** `out = ricemath.frame.fef_thermal(e, a, i, alpha, dt, dt_grad, depth)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | length² | Area | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `alpha` | double scalar, or single | inverse temperature | Thermal expansion coefficient | finite |
  | `dt` | double scalar, or single | temperature | Uniform temperature change | finite |
  | `dt_grad` | double scalar, or single | temperature | Top minus bottom temperature change | finite |
  | `depth` | double scalar, or single | length | Section depth | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_thermal(200, 3, 4, 0.01, 2, 0, 2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
12 0 -0 -12 0 0
```

- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### `fef_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

- **Call:** `out = ricemath.frame.fef_uniform(w, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | double scalar, or single | force/length | Local transverse load | finite |
  | `l` | double scalar, or single | length units | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.fef_uniform(10, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -20 -13.3333333333 0 -20 13.3333333333
```

- **Method:** It uses the closed formula for a beam with both ends held.

### `frame3d_amplify_p_delta_af`

**In plain words:** Makes a sway result larger to allow for the effect of a squeezing load.

- **Call:** `out = ricemath.frame.frame3d_amplify_p_delta_af(first_order, p, p_cr)`. Pass a `single` argument to run in single precision.
- **Inputs:** `first_order` is a sway deflection or moment from a first-order solve. `p` is the compression force and `p_cr` is the elastic critical load of the same sway mode, with `0 <= p < p_cr`.
- **Result:** `first_order / (1 - p / p_cr)`, in the unit of `first_order`. It is an approximation for sway results only.
- **Errors:** an input is out of range or the result is not finite. Identifiers: `ricemath:frame:<kind name>`.
- **Example:**

```matlab
out = ricemath.frame.frame3d_amplify_p_delta_af(10, 25, 100);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
13.3333333333
```

### `frame3d_combine`

**In plain words:** Adds the results of several load cases, each times its own factor.

- **Call:** `out = ricemath.frame.frame3d_combine(factors, cases)`. Pass a `single` argument to run in single precision.
- **Inputs:** `factors` has one value per load case. `cases` is one column that holds the values of the first case, then of the second case, and so on. All cases have the same length.
- **Result:** one column with the length of one case.
- **Errors:** the inputs are not valid or the result is not finite. Identifiers: `ricemath:frame:<kind name>`.
- **Example:**

```matlab
out = ricemath.frame.frame3d_combine([1.5; 2], [1; 2; 3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
7.5 11
```

### `frame3d_global_stiffness`

**In plain words:** Builds the stiffness table of one member of a space frame, in the global axes.

- **Call:** `out = ricemath.frame.frame3d_global_stiffness(e, g, area, iy, iz, j, start_point, end_point, up)`. Pass a `single` argument to run in single precision.
- **Inputs:** `e` and `g` are moduli (force/length²), `area` is in length², `iy`, `iz` and `j` are in length⁴, all greater than 0. `start_point`, `end_point` and `up` are `3×1` columns; `up` must not be along the member.
- **Result:** 144 values, the 12×12 matrix in row order.
- **Errors:** an input is out of range or a result is not finite. Identifiers: `ricemath:frame:<kind name>`.
- **Example:** it shows four diagonal entries.

```matlab
out = ricemath.frame.frame3d_global_stiffness(200, 80, 10, 3, 4, 2, [0; 0; 0], [0; 0; 2], [1; 0; 0]);
disp(strtrim(sprintf('%.12g ', out([1 14 27 40]))));
```

```text
1200 900 1000 1200
```

### `frame3d_local_stiffness`

**In plain words:** Builds the stiffness table of one member of a space frame, in the axes of the member.

- **Call:** `out = ricemath.frame.frame3d_local_stiffness(e, g, area, iy, iz, j, l)`. Pass a `single` argument to run in single precision.
- **Inputs:** `e` and `g` are moduli (force/length²), `area` is in length², `iy`, `iz` and `j` are in length⁴, `l` is the member length. All are greater than 0.
- **Result:** 144 values, the 12×12 matrix in row order. The order is `[u, v, w, rx, ry, rz]` of the start end, then of the end end.
- **Errors:** an input is out of range or a result is not finite. Identifiers: `ricemath:frame:<kind name>`.
- **Example:** it shows four diagonal entries.

```matlab
out = ricemath.frame.frame3d_local_stiffness(200, 80, 10, 3, 4, 2, 2);
disp(strtrim(sprintf('%.12g ', out([1 14 27 40]))));
```

```text
1000 1200 900 80
```

### `frame3d_rotation`

**In plain words:** Gives the three axis directions of a member of a space frame.

- **Call:** `out = ricemath.frame.frame3d_rotation(start_point, end_point, up)`. Pass a `single` argument to run in single precision.
- **Inputs:** three `3×1` columns. The two points must differ and `up` must not be along the member.
- **Result:** 9 values, the rows `x`, `y`, `z` of the rotation matrix.
- **Errors:** an input is not finite, the length is zero, or `up` is along the member. Identifiers: `ricemath:frame:<kind name>`.
- **Example:**

```matlab
out = ricemath.frame.frame3d_rotation([0; 0; 0], [4; 0; 0], [0; 0; 1]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1 0 0 0 0 1 0 -1 0
```

### `frame_check`

**In plain words:** Checks that a frame description is complete and makes sense. Use it before you trust the data of a model.

- **Call:** `out = ricemath.frame.frame_check(model)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | see Models | model | see Models |

- **Result:** type double column vector (single when any input is single). Meaning and unit: zero on success. Entries of `out`: zero on success.
- **Errors:** a number is not finite, a node or member number does not exist, a member has no valid length or property, or a support is both fixed and on a spring. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [2; 1; 1; 1; 0; 0; 0; 4; 0; 0; 1; 100; 2; 4; 0; 0; 1; 1; 1; 0; 0; 0; 1; 0; -10; 0];
out = ricemath.frame.frame_check(model);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0
```

- **Method:** It tests each part of the model in a fixed order and stops at the first fault.

### `frame_global_geometric_stiffness`

**In plain words:** Tells you the extra stiffness that an axial force gives to one beam at any angle, in global axes.

- **Call:** `out = ricemath.frame.frame_global_geometric_stiffness(n, start_point, end_point)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | double scalar, or single | force | Axial force | finite, positive in tension |
  | `start_point` | double column vector 2×1, or single | length | Start [x, y] | finite, read row by row |
  | `end_point` | double column vector 2×1, or single | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Entries as a column (force/length, force, force times length), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.frame_global_geometric_stiffness(10, [0; 0], [3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1.536 -1.152 -0.8 -1.536 1.152 -0.8 -1.152 0.864 0.6 1.152 -0.864 0.6 -0.8 0.6 6.66666666667 0.8 -0.6 -1.66666666667 -1.536 1.152 0.8 1.536 -1.152 0.8 1.152 -0.864 -0.6 -1.152 0.864 -0.6 -0.8 0.6 -1.66666666667 0.8 -0.6 6.66666666667
```

- **Method:** It builds the local geometric table and turns it into global axes with the angle of the beam.

### `frame_global_stiffness`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

- **Call:** `out = ricemath.frame.frame_global_stiffness(e, a, i, start_point, end_point)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | kN/m² | Elastic modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | m² | Area | finite and positive |
  | `i` | double scalar, or single | m⁴ | Second moment of area | finite and positive |
  | `start_point` | double column vector 2×1, or single | m | Start coordinates [x, y] | finite, read row by row |
  | `end_point` | double column vector 2×1, or single | m | End coordinates [x, y] | finite and distinct from start, read row by row |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.frame_global_stiffness(100, 2, 4, [0; 0], [3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
38.976 0.768 -76.8 -38.976 -0.768 -76.8 0.768 39.424 57.6 -0.768 -39.424 57.6 -76.8 57.6 320 76.8 -57.6 160 -38.976 -0.768 76.8 38.976 0.768 76.8 -0.768 -39.424 -57.6 0.768 39.424 -57.6 -76.8 57.6 160 76.8 -57.6 320
```

- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### `frame_local_geometric_stiffness`

**In plain words:** Tells you the extra stiffness that an axial force gives to one beam, in the axes of the beam.

- **Call:** `out = ricemath.frame.frame_local_geometric_stiffness(n, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | double scalar, or single | force units | Axial force | finite, positive in tension |
  | `l` | double scalar, or single | length units | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Row-major stiffness entries as a column (force/length, force, force times length). Entries of `out`: 36 row-order entries (6×6).
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.frame_local_geometric_stiffness(10, 4);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 -0 0 0 0 3 1 0 -3 1 0 1 5.33333333333 0 -1 -1.33333333333 -0 0 0 0 0 0 0 -3 -1 0 3 -1 0 1 -1.33333333333 0 -1 5.33333333333
```

- **Method:** It builds the geometric stiffness table from the axial force and the length.

### `frame_local_stiffness`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

- **Call:** `out = ricemath.frame.frame_local_stiffness(e, a, i, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | kN/m² | Elastic modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | m² | Area | finite and positive |
  | `i` | double scalar, or single | m⁴ | Second moment of area | finite and positive |
  | `l` | double scalar, or single | m | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`). Identifiers: `ricemath:frame:invalid_input`, `ricemath:frame:no_value`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.frame_local_stiffness(100, 2, 4, 2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
100 0 0 -100 0 0 0 600 600 0 -600 600 0 600 800 0 -600 400 -100 0 0 100 0 0 0 -600 -600 0 600 -600 0 600 400 0 -600 800
```

- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### `frame_solve`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

- **Call:** `out = ricemath.frame.frame_solve(model)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3 | see meaning |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row: disp (length, radians), then react (force, force times length). Entries of `out`: `[disp; react]`.
- **Errors:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite. Identifiers: `ricemath:frame:invalid_input`, `ricemath:frame:unstable`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [2; 1; 1; 1; 0; 0; 0; 4; 0; 0; 1; 100; 2; 4; 0; 0; 1; 1; 1; 0; 0; 0; 1; 0; -10; 0];
out = ricemath.frame.frame_solve(model);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 0 -0.533333333333 -0.2 0 10 40 -0 0 0
```

- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `frame_solve_p_delta`

**In plain words:** Solves a frame again and again, until the axial forces stop changing, to include the extra bending that the axial forces cause.

- **Call:** `out = ricemath.frame.frame_solve_p_delta(model, max_iter, tol, axial)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags | see meaning |
  | `max_iter` | double scalar, or single | unitless | Solve limit | integer from 1 to 4294967295 |
  | `tol` | double scalar, or single | unitless | Relative displacement tolerance | finite and positive |
  | `axial` | double column vector one entry per member, or single | force | One finite initial value per member | ; iteration starts from zero |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row: disp (length, radians for frames), react (force, force times length for frames), axial (force), iterations (unitless integer). Entries of `out`: `[disp; react; axial; iterations]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [2; 1; 1; 1; 0; 0; 0; 4; 0; 0; 1; 100; 2; 4; 0; 0; 1; 1; 1; 0; 0; 0; 1; 0; -10; 0];
out = ricemath.frame.frame_solve_p_delta(model, 20, 0.001, [0]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 0 -0.533333333333 -0.2 0 10 40 -0 0 0 0 2
```

- **Method:** It repeats the solve with the new axial forces until the relative change of the displacements is below `tol` or `max_iter` is reached.

### `frame_solve_prescribed`

**In plain words:** Solves a frame when some supports move by a given distance.

- **Call:** `out = ricemath.frame.frame_solve_prescribed(model, prescribed)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags | see meaning |
  | `prescribed` | double column vector one entry per degree of freedom, or single | length, radians for frames | Finite displacement per dof | nonzero only at fixed components |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row: disp (length, radians for frames), react (force, force times length for frames). Entries of `out`: `[disp; react]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [2; 1; 1; 1; 0; 0; 0; 4; 0; 0; 1; 100; 2; 4; 0; 0; 1; 1; 1; 0; 0; 0; 1; 0; -10; 0];
out = ricemath.frame.frame_solve_prescribed(model, [0; 0; 0; 0; 0; 0]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 0 -0.533333333333 -0.2 0 10 40 -0 0 0
```

- **Method:** It moves the fixed degrees of freedom by the given values and solves for the others.

### `frame_solve_with_axial`

**In plain words:** Solves a frame when each member has a known axial force that changes its stiffness.

- **Call:** `out = ricemath.frame.frame_solve_with_axial(model, axial)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3 | see meaning |
  | `axial` | double column vector one entry per member, or single | force | One finite tension-positive axial force per member | none |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row: disp (length, radians), then react (force, force times length). Entries of `out`: `[disp; react]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [2; 1; 1; 1; 0; 0; 0; 4; 0; 0; 1; 100; 2; 4; 0; 0; 1; 1; 1; 0; 0; 0; 1; 0; -10; 0];
out = ricemath.frame.frame_solve_with_axial(model, [5]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 0 -0.493842301599 -0.184577648321 0 10 37.530788492 -0 0 0
```

- **Method:** It adds the geometric stiffness of each member to the stiffness of the structure and solves once.

### `ldlt_solve`

**In plain words:** Solves a set of linear equations `A x = b` for `x`. `A` must be symmetric.

- **Call:** `out = ricemath.frame.ldlt_solve(a, b)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | double column vector n×n entries in row order, or single | consistent units | Row-major matrix range, at least n² values; lower triangle read; units consistent with Ax=b | see meaning |
  | `b` | double column vector n×1, or single | consistent units | Right-hand side range, n values; units consistent with Ax=b | see meaning |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Solution x as a column, units consistent with Ax=b. Entries of `out`: solution `b`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.ldlt_solve([4; 1; 1; 3], [1; 2]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
2
```

- **Method:** It factors the lower triangle of `A` as `L D L^T` and then solves by substitution.

### `local_load`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

- **Call:** `out = ricemath.frame.local_load(qx, qy, start_point, end_point)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qx` | double scalar, or single | force/member length | Global X load | finite |
  | `qy` | double scalar, or single | force/member length | Global Y load | finite |
  | `start_point` | double column vector 2×1, or single | length | Start [x, y] | finite, read row by row |
  | `end_point` | double column vector 2×1, or single | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Column [wx, wy] (force/member length). Entries of `out`: `[n; w]`.
- **Errors:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.local_load(0, -10, [0; 0], [3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-8 -6
```

- **Method:** It rotates the load by the angle of the member.

### `member_end_forces`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

- **Call:** `out = ricemath.frame.member_end_forces(model, disp)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3 | see meaning |
  | `disp` | double column vector one entry per degree of freedom, or single | length, radians | Displacement range, n values | none |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: six local forces per member.
- **Errors:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [2; 1; 1; 1; 0; 0; 0; 4; 0; 0; 1; 100; 2; 4; 0; 0; 1; 1; 1; 0; 0; 0; 1; 0; -10; 0];
out = ricemath.frame.member_end_forces(model, [0; 0; 0; 0; -0.01; 0.001]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0.9 1.7 0 -0.9 1.9
```

- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### `projected_load`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

- **Call:** `out = ricemath.frame.projected_load(qy, start_point, end_point)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qy` | double scalar, or single | force/horizontal length | Vertical load | finite |
  | `start_point` | double column vector 2×1, or single | length | Start [x, y] | finite, read row by row |
  | `end_point` | double column vector 2×1, or single | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Column [wx, wy] (force/member length). Entries of `out`: `[n; w]`.
- **Errors:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.projected_load(-10, [0; 0], [3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-4.8 -3.6
```

- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### `released_fixed_end`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

- **Call:** `out = ricemath.frame.released_fixed_end(l, fef, release)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | double scalar, or single | length units | Length | finite and positive |
  | `fef` | double column vector 6×1, or single | force, force times length | Six finite local entries [N1,V1,M1,N2,V2,M2] | none |
  | `release` | double scalar, or single | consistent units | Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both | see meaning |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.released_fixed_end(4, [0; -20; -13; 0; -20; 13], 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -15.125 0 0 -24.875 19.5
```

- **Method:** It removes the moment of each hinged end by static condensation.

### `released_local_stiffness`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

- **Call:** `out = ricemath.frame.released_local_stiffness(e, a, i, l, release)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | length² | Area | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `l` | double scalar, or single | length units | Length | finite and positive |
  | `release` | double scalar, or single | consistent units | Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both | see meaning |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Entries as a column (force/length, force, force times length), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.released_local_stiffness(100, 2, 4, 2, 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
100 0 0 -100 0 0 0 150 0 0 -150 300 0 0 0 0 0 0 -100 0 0 100 0 0 0 -150 0 0 150 -300 0 300 0 0 -300 600
```

- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### `section_deflection`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

- **Call:** `out = ricemath.frame.section_deflection(d, e, i, w, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | double column vector 6×1, or single | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `w` | double scalar, or single | force/length | Transverse load | finite |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [u,v] in local axes (length). Entries of `out`: `[u; v]`.
- **Errors:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_deflection([0; 0; 0; 0; 0.001; 0.0005], 200, 4, 10, 4, 2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0.00858333333333
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

### `section_deflection_couple`

**In plain words:** Tells you how far a place along a beam moves, when the beam has a couple.

- **Call:** `out = ricemath.frame.section_deflection_couple(d, e, i, m, a, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | double column vector 6×1, or single | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `m` | double scalar, or single | force times length | Counterclockwise couple | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance from start | finite in [0,l] |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [u,v] in local axes (length). Entries of `out`: `[u; v]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_deflection_couple([0; 0; 0; 0; 0.001; 0.0005], 200, 4, 10, 2, 4, 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -0.00071875
```

- **Method:** It integrates the beam equation from the end displacements and adds the couple.

### `section_deflection_linear`

**In plain words:** Tells you how far a place along a beam moves, when the beam has a load that changes in a straight line.

- **Call:** `out = ricemath.frame.section_deflection_linear(d, e, i, load, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | double column vector 6×1, or single | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `load` | double column vector 4×1, or single | force/length | Range [w1,w2,a,b]: finite loads | distances (length), 0 <= a < b <= l |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [u,v] in local axes (length). Entries of `out`: `[u; v]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_deflection_linear([0; 0; 0; 0; 0.001; 0.0005], 200, 4, [10; 20; 1; 3], 4, 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0.0053359375
```

- **Method:** It integrates the beam equation from the end displacements and the linear load.

### `section_deflection_point`

**In plain words:** Tells you how far a place along a beam moves, when the beam has a point load.

- **Call:** `out = ricemath.frame.section_deflection_point(d, e, i, p, a, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | double column vector 6×1, or single | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `p` | double scalar, or single | force | Point force | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance from start | finite in [0,l] |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [u,v] in local axes (length). Entries of `out`: `[u; v]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_deflection_point([0; 0; 0; 0; 0.001; 0.0005], 200, 4, 10, 2, 4, 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0.00214583333333
```

- **Method:** It integrates the beam equation from the end displacements and adds the point load.

### `section_forces`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

- **Call:** `out = ricemath.frame.section_forces(q, w, n, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | double column vector 6×1, or single | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `w` | double scalar, or single | force/length | Transverse load | finite |
  | `n` | double scalar, or single | force/length | Axial distributed load | finite |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [N,V,M] (force, force, force times length), N positive in tension. Entries of `out`: `[N; V; M]`.
- **Errors:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_forces([0; -20; -13; 0; -20; 13], 10, 0, 4, 2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0 0 -7
```

- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### `section_forces_couple`

**In plain words:** Tells you the axial force, shear force and moment at one place along a beam that has a couple.

- **Call:** `out = ricemath.frame.section_forces_couple(q, m, a, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | double column vector 6×1, or single | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `m` | double scalar, or single | force times length | Counterclockwise couple | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance from start | finite in [0,l] |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [N,V,M] (force, force, force times length), N positive in tension. Entries of `out`: `[N; V; M]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_forces_couple([0; -20; -13; 0; -20; 13], 10, 2, 4, 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0 -20 -7
```

- **Method:** It carries the end forces along the member and adds the jump of the couple.

### `section_forces_linear`

**In plain words:** Tells you the axial force, shear force and moment at one place along a beam that has a load that changes in a straight line.

- **Call:** `out = ricemath.frame.section_forces_linear(q, w1, w2, a, b, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | double column vector 6×1, or single | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `w1` | double scalar, or single | force/length | Load at a | finite |
  | `w2` | double scalar, or single | force/length | Load at b | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance from start | finite in [0,l] |
  | `b` | double column vector n×1, or single | length | Load end | finite with a < b <= l |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [N,V,M] (force, force, force times length), N positive in tension. Entries of `out`: `[N; V; M]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_forces_linear([0; -20; -13; 0; -20; 13], 10, 20, 1, 3, 4, 2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0 -7.5 -21.1666666667
```

- **Method:** It carries the end forces along the member and integrates the linear load.

### `section_forces_point`

**In plain words:** Tells you the axial force, shear force and moment at one place along a beam that has a point load.

- **Call:** `out = ricemath.frame.section_forces_point(q, p, a, l, x)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | double column vector 6×1, or single | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `p` | double scalar, or single | force | Point force | finite |
  | `a` | double column vector n×n entries in row order, or single | length | Distance from start | finite in [0,l] |
  | `l` | double scalar, or single | length | Member length | finite and positive |
  | `x` | double scalar, or single | length | Station from start | finite in [0,l] |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row [N,V,M] (force, force, force times length), N positive in tension. Entries of `out`: `[N; V; M]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.section_forces_point([0; -20; -13; 0; -20; 13], 10, 2, 4, 1);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0 -20 -7
```

- **Method:** It carries the end forces along the member and adds the effect of the point load.

### `spring_fixed_end`

**In plain words:** Tells you the fixed-end forces of a beam when its ends are held by rotation springs.

- **Call:** `out = ricemath.frame.spring_fixed_end(e, i, l, k1, k2, fef)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `l` | double scalar, or single | length units | Length | finite and positive |
  | `k1` | double scalar, or single | force times length | Start rotational stiffness | finite and nonnegative |
  | `k2` | double scalar, or single | force times length | End rotational stiffness | finite and nonnegative |
  | `fef` | double column vector 6×1, or single | force, force times length | Six finite local entries [N1,V1,M1,N2,V2,M2] | none |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. Entries of `out`: `[N1; V1; M1; N2; V2; M2]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.spring_fixed_end(200, 4, 2, 50, 60, [0; -20; -13; 0; -20; 13]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -19.9256788947 -0.761791329204 0 -20.0743211053 0.910433539781
```

- **Method:** It reduces the fixed-end forces with the spring stiffness at each end.

### `spring_local_stiffness`

**In plain words:** Tells you how stiff one beam is when its ends are held by rotation springs.

- **Call:** `out = ricemath.frame.spring_local_stiffness(e, a, i, l, k1, k2)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | length² | Area | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `l` | double scalar, or single | length units | Length | finite and positive |
  | `k1` | double scalar, or single | force times length | Start rotational stiffness | finite and nonnegative |
  | `k2` | double scalar, or single | force times length | End rotational stiffness | finite and nonnegative |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Entries as a column (force/length, force, force times length), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.spring_local_stiffness(200, 3, 4, 2, 50, 60);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
300 0 0 -300 0 0 0 26.8699380657 24.5831348261 0 -26.8699380657 29.1567413054 0 24.5831348261 48.0228680324 0 -24.5831348261 1.14340161982 -300 0 0 300 0 0 0 -26.8699380657 -24.5831348261 0 26.8699380657 -29.1567413054 0 29.1567413054 1.14340161982 0 -29.1567413054 57.1700809909
```

- **Method:** It builds the beam table with a spring in series at each end.

### `timoshenko_global_stiffness`

**In plain words:** Tells you how stiff one thick beam is, at any angle in the structure.

- **Call:** `out = ricemath.frame.timoshenko_global_stiffness(e, g, a, a_shear, i, start_point, end_point)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `g` | double scalar, or single | force/length² | Shear modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | length² | Area | finite and positive |
  | `a_shear` | double scalar, or single | length² | Shear area | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `start_point` | double column vector 2×1, or single | length | Start [x, y] | finite, read row by row |
  | `end_point` | double column vector 2×1, or single | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Entries as a column (force/length, force, force times length), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.timoshenko_global_stiffness(200, 80, 3, 2, 4, [0; 0], [3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
57.6564705882 46.7576470588 -45.1764705882 -57.6564705882 -46.7576470588 -45.1764705882 46.7576470588 84.9317647059 33.8823529412 -46.7576470588 -84.9317647059 33.8823529412 -45.1764705882 33.8823529412 301.176470588 45.1764705882 -33.8823529412 -18.8235294118 -57.6564705882 -46.7576470588 45.1764705882 57.6564705882 46.7576470588 45.1764705882 -46.7576470588 -84.9317647059 -33.8823529412 46.7576470588 84.9317647059 -33.8823529412 -45.1764705882 33.8823529412 -18.8235294118 45.1764705882 -33.8823529412 301.176470588
```

- **Method:** It builds the local Timoshenko table and turns it into global axes.

### `timoshenko_local_stiffness`

**In plain words:** Tells you how stiff one thick beam is, in the axes of the beam. It includes the bending that shear causes.

- **Call:** `out = ricemath.frame.timoshenko_local_stiffness(e, g, a, a_shear, i, l)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | force/length² | Elastic modulus | finite and positive |
  | `g` | double scalar, or single | force/length² | Shear modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | length² | Area | finite and positive |
  | `a_shear` | double scalar, or single | length² | Shear area | finite and positive |
  | `i` | double scalar, or single | length⁴ | Second moment of area | finite and positive |
  | `l` | double scalar, or single | length units | Length | finite and positive |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Entries as a column (force/length, force, force times length), consistent units. Entries of `out`: 36 row-order entries (6×6).
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.timoshenko_local_stiffness(200, 80, 3, 2, 4, 2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
300 0 0 -300 0 0 0 75 75 0 -75 75 0 75 475 0 -75 -325 -300 0 0 300 0 0 0 -75 -75 0 75 -75 0 75 -325 0 -75 475
```

- **Method:** It builds the Timoshenko beam table from `E`, `G`, the area, the shear area, the inertia and the length.

### `truss_check`

**In plain words:** Checks that a truss description is complete and makes sense. Use it before you trust the data of a model.

- **Call:** `out = ricemath.frame.truss_check(model)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | see Models | model | see Models |

- **Result:** type double column vector (single when any input is single). Meaning and unit: zero on success. Entries of `out`: zero on success.
- **Errors:** a number is not finite, a node number does not exist, a bar has no valid length or property, a support has a rotation, or a load has a moment. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [3; 3; 2; 1; 0; 0; 4; 0; 2; 3; 0; 1; 100; 2; 0; 2; 100; 2; 1; 2; 100; 2; 0; 1; 1; 0; 0; 0; 0; 1; 0; 1; 0; 0; 0; 0; 2; 0; -10; 0];
out = ricemath.frame.truss_check(model);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0
```

- **Method:** It tests each part of the model in a fixed order and stops at the first fault.

### `truss_global_stiffness`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

- **Call:** `out = ricemath.frame.truss_global_stiffness(e, a, start_point, end_point)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | double scalar, or single | kN/m² | Elastic modulus | finite and positive |
  | `a` | double column vector n×n entries in row order, or single | m² | Area | finite and positive |
  | `start_point` | double column vector 2×1, or single | m | Start coordinates [x, y] | finite, read row by row |
  | `end_point` | double column vector 2×1, or single | m | End coordinates [x, y] | finite and distinct from start, read row by row |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Row-major stiffness entries as a column (kN/m), consistent units. Entries of `out`: 16 row-order entries (4×4).
- **Errors:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.truss_global_stiffness(100, 2, [0; 0], [3; 4]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
14.4 19.2 -14.4 -19.2 19.2 25.6 -19.2 -25.6 -14.4 -19.2 14.4 19.2 -19.2 -25.6 19.2 25.6
```

- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### `truss_solve`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

- **Call:** `out = ricemath.frame.truss_solve(model)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row: disp (length, radians for frames), react (force, force times length for frames). Entries of `out`: `[disp; react]`.
- **Errors:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite. Identifiers: `ricemath:frame:invalid_input`, `ricemath:frame:unstable`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [3; 3; 2; 1; 0; 0; 4; 0; 2; 3; 0; 1; 100; 2; 0; 2; 100; 2; 1; 2; 100; 2; 0; 1; 1; 0; 0; 0; 0; 1; 0; 1; 0; 0; 0; 0; 2; 0; -10; 0];
out = ricemath.frame.truss_solve(model);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0.0666666666667 0 0.0333333333333 -0.152422684947 0 5 -0 5 -0 0
```

- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `truss_solve_imposed`

**In plain words:** Solves a truss when the bars have an initial strain, for example from a temperature change, or when supports move.

- **Call:** `out = ricemath.frame.truss_solve_imposed(model, strain, prescribed)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. 
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | double column vector n×1 (flat model, see Models), or single | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `strain` | double column vector one entry per bar, or single | unitless | One finite initial strain per bar | elongation positive |
  | `prescribed` | double column vector one entry per degree of freedom, or single | length, radians for frames | Finite displacement per dof | nonzero only at fixed components |

- **Result:** type double column vector (single when any input is single). Meaning and unit: One row: disp (length, radians for frames), react (force, force times length for frames). Entries of `out`: `[disp; react]`.
- **Errors:** The inputs are not valid. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
model = [3; 3; 2; 1; 0; 0; 4; 0; 2; 3; 0; 1; 100; 2; 0; 2; 100; 2; 1; 2; 100; 2; 0; 1; 1; 0; 0; 0; 0; 1; 0; 1; 0; 0; 0; 0; 2; 0; -10; 0];
out = ricemath.frame.truss_solve_imposed(model, [0; 0; 0], [0; 0; 0; 0; 0; 0]);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0.0666666666667 0 0.0333333333333 -0.152422684947 0 5 -0 5 -0 0
```

- **Method:** It adds the force of the initial strain of each bar to the loads and solves.

### `version`

**In plain words:** Tells you the version of the library.

- **Call:** `out = ricemath.frame.version()`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. This function has one precision only.
- **Inputs:**

  none

- **Result:** type double column vector (single when any input is single). Meaning and unit: version text. Entries of `out`: version text.
- **Errors:** none from the calculation. A wrong argument class or size throws a gateway error.
- **Example:**

```matlab
disp(ricemath.frame.version())
```

```text
0.1.1
```

- **Method:** It returns the version text of the library.

### `work_len`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

- **Call:** `out = ricemath.frame.work_len(n)`. Pass a `single` argument to run in single precision: then every argument becomes `single` and the result is `single`. This function has one precision only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | double scalar, or single | consistent units | Unitless count, integer from 0 to 65535; result must fit 32 bits | see meaning |

- **Result:** type double column vector (single when any input is single). Meaning and unit: Workspace value count (unitless integer). Entries of `out`: count `n*(n+1)`.
- **Errors:** it does not return an error. A very large `n` makes the number too big for the type. Identifiers: `ricemath:frame:invalid_input`. Correct the input that `err.field` names (use the two-output call to read it). A wrong class or array size throws a gateway error.
- **Example:**

```matlab
out = ricemath.frame.work_len(6);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
42
```

- **Method:** It multiplies `n` by `n + 1`.

## Errors

Octave and MATLAB give the same identifiers. A one-output call throws an error with the identifier `ricemath:frame:<kind>` and the library text as message. A two-output call returns `out = []` and an error struct instead.

Fallible one-output calls throw `ricemath:frame:<kind_name>` with Rust error text. Two-output calls
return `out = []` and an error struct on C failure, or `err = []` on success. Shape, type and gateway validation errors throw in
either form. Identifiers use `invalid_input`, `unstable`, `no_value`, `null_pointer`, `panic` or `unknown_error`.
The error struct contains `status`, `kind_name`, `argument` (zero-based C position, or -1), `field`, `reason`,
`message`, and mask-selected details: `expected`, `found`, `index` (uint64), `expected_value`, `found_value`
(double). C `rm_frame_error_kind_name` supplies `kind_name` without a separate MATLAB wrapper.

Catch an error with `try` and read `err.identifier`:

```matlab
try
  ricemath.frame.fef_uniform(1, 0);
catch err
  disp(err.identifier);
end
```

## Number types

- `double` arguments run in double precision (`f64`).
- If one argument is `single`, all arguments become `single` and the call runs in single precision (`f32`).
- Arguments are real numeric arrays. Complex numbers, text and logical values are errors.
- Fixed-size vectors are columns. A result is a column of size `result_length × 1` (and trailing batch dimensions).
- Octave and MATLAB differ in how you build and load the code: Octave builds a MEX file with `mkoctfile` and can install a package with `pkg`. MATLAB builds with `mex` and uses `addpath`. The calls are the same.

## Accuracy

The gateway calls the C library, and the C library calls the Rust core. The tests compare every result of every test record with the native Rust build, in both precisions, bit by bit. The largest difference is zero bits.

## Release notes

- **Unreleased:** MATLAB and Octave have a page that shows how to build the binding from a checkout. It is in no package registry.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-frame/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

## Technical notes

### C exports and MATLAB calls

| C export | MATLAB call (arguments in order) | Result entries or fields |
|---|---|---|
| `rm_frame_bar_forces` | `ricemath.frame.bar_forces(model, disp)` | axial bar forces |
| `rm_frame_bar_forces_imposed` | `ricemath.frame.bar_forces_imposed(model, strain, disp)` | axial bar forces |
| `rm_frame_check_slices` | `ricemath.frame.check_slices(n, work, disp, react)` | checked `n` |
| `rm_frame_error_kind` | `ricemath.frame.error_kind(code)` | low eight bits of status |
| `rm_frame_fef_axial_point` | `ricemath.frame.fef_axial_point(p, a, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_axial_uniform` | `ricemath.frame.fef_axial_uniform(n, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_couple` | `ricemath.frame.fef_couple(m, a, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_linear` | `ricemath.frame.fef_linear(w1, w2, a, b, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_partial_uniform` | `ricemath.frame.fef_partial_uniform(w, a, b, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_point` | `ricemath.frame.fef_point(p, a, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_thermal` | `ricemath.frame.fef_thermal(e, a, i, alpha, dt, dt_grad, depth)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_fef_uniform` | `ricemath.frame.fef_uniform(w, l)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_frame_check` | `ricemath.frame.frame_check(model)` | zero on success |
| `rm_frame_frame_global_geometric_stiffness` | `ricemath.frame.frame_global_geometric_stiffness(n, start_point, end_point)` | 36 row-order entries (6×6) |
| `rm_frame_frame_global_stiffness` | `ricemath.frame.frame_global_stiffness(e, a, i, start_point, end_point)` | 36 row-order entries (6×6) |
| `rm_frame_frame_local_geometric_stiffness` | `ricemath.frame.frame_local_geometric_stiffness(n, l)` | 36 row-order entries (6×6) |
| `rm_frame_frame_local_stiffness` | `ricemath.frame.frame_local_stiffness(e, a, i, l)` | 36 row-order entries (6×6) |
| `rm_frame_frame_solve` | `ricemath.frame.frame_solve(model)` | `[disp; react]` |
| `rm_frame_frame_solve_p_delta` | `ricemath.frame.frame_solve_p_delta(model, max_iter, tol, axial)` | `[disp; react; axial; iterations]` |
| `rm_frame_frame_solve_prescribed` | `ricemath.frame.frame_solve_prescribed(model, prescribed)` | `[disp; react]` |
| `rm_frame_frame_solve_with_axial` | `ricemath.frame.frame_solve_with_axial(model, axial)` | `[disp; react]` |
| `rm_frame_ldlt_solve` | `ricemath.frame.ldlt_solve(a, b)` | solution `b` |
| `rm_frame_local_load` | `ricemath.frame.local_load(qx, qy, start_point, end_point)` | `[n; w]` |
| `rm_frame_member_end_forces` | `ricemath.frame.member_end_forces(model, disp)` | six local forces per member |
| `rm_frame_projected_load` | `ricemath.frame.projected_load(qy, start_point, end_point)` | `[n; w]` |
| `rm_frame_released_fixed_end` | `ricemath.frame.released_fixed_end(l, fef, release)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_released_local_stiffness` | `ricemath.frame.released_local_stiffness(e, a, i, l, release)` | 36 row-order entries (6×6) |
| `rm_frame_section_deflection` | `ricemath.frame.section_deflection(d, e, i, w, l, x)` | `[u; v]` |
| `rm_frame_section_deflection_couple` | `ricemath.frame.section_deflection_couple(d, e, i, m, a, l, x)` | `[u; v]` |
| `rm_frame_section_deflection_linear` | `ricemath.frame.section_deflection_linear(d, e, i, load, l, x)` | `[u; v]` |
| `rm_frame_section_deflection_point` | `ricemath.frame.section_deflection_point(d, e, i, p, a, l, x)` | `[u; v]` |
| `rm_frame_section_forces` | `ricemath.frame.section_forces(q, w, n, l, x)` | `[N; V; M]` |
| `rm_frame_section_forces_couple` | `ricemath.frame.section_forces_couple(q, m, a, l, x)` | `[N; V; M]` |
| `rm_frame_section_forces_linear` | `ricemath.frame.section_forces_linear(q, w1, w2, a, b, l, x)` | `[N; V; M]` |
| `rm_frame_section_forces_point` | `ricemath.frame.section_forces_point(q, p, a, l, x)` | `[N; V; M]` |
| `rm_frame_spring_fixed_end` | `ricemath.frame.spring_fixed_end(e, i, l, k1, k2, fef)` | `[N1; V1; M1; N2; V2; M2]` |
| `rm_frame_spring_local_stiffness` | `ricemath.frame.spring_local_stiffness(e, a, i, l, k1, k2)` | 36 row-order entries (6×6) |
| `rm_frame_timoshenko_global_stiffness` | `ricemath.frame.timoshenko_global_stiffness(e, g, a, a_shear, i, start_point, end_point)` | 36 row-order entries (6×6) |
| `rm_frame_timoshenko_local_stiffness` | `ricemath.frame.timoshenko_local_stiffness(e, g, a, a_shear, i, l)` | 36 row-order entries (6×6) |
| `rm_frame_truss_check` | `ricemath.frame.truss_check(model)` | zero on success |
| `rm_frame_truss_global_stiffness` | `ricemath.frame.truss_global_stiffness(e, a, start_point, end_point)` | 16 row-order entries (4×4) |
| `rm_frame_truss_solve` | `ricemath.frame.truss_solve(model)` | `[disp; react]` |
| `rm_frame_truss_solve_imposed` | `ricemath.frame.truss_solve_imposed(model, strain, prescribed)` | `[disp; react]` |
| `rm_frame_version` | `ricemath.frame.version()` | version text |
| `rm_frame_work_len` | `ricemath.frame.work_len(n)` | count `n*(n+1)` |

The C library and Rust core perform all mechanics calculations. The test `matlab/tests/test_replay.m` compares every fixture
record, result bits, status and detail fields in both precisions with generated Rust records from
`RICEMATH_FRAME_RESULTS`.

Run `tools/gate.sh` from the repository root. Its MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`, run `mh_style matlab`, `mh_lint matlab` and `mh_metric --ci matlab`, lint the C
gateway with GCC and available clang-tidy/cppcheck, build the MEX gateway and replay fixtures. An Octave run
discovers every `test_*.m` file:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-frame-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FRAME_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

The documentation test checks the example source, output and every `--list` name; an altered output line must fail
with its line number. The package test builds, installs, loads, calls and uninstalls in a separate process with a
temporary prefix and package list. `onCleanup` removes temporary folders. These tests run in under one minute.

Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. Gateway exceptions use `// NOLINT(<check>): <reason>`
or `// cppcheck-suppress <id> ; <reason>`.

Per-function examples: the page test runs each `matlab` block that a `text` block follows, and compares the printed output with the page.

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel
