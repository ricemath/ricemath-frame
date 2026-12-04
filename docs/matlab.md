# MATLAB and Octave functions

## Status

`ricemath.frame` is not published. There is no File Exchange upload or public Octave
package. One MEX gateway binds the C library; the wrappers contain no mechanics formulas.
Results are displacements, reactions and member forces, with no design checks. Use a
consistent set of units. See [the C API](c-api.md) for signs and input rules.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, a C compiler, Rust and Python 3 (for enumerating the
package index). From the repository root, these are the Linux build commands used by the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-frame-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_frame_mex.mex
```

In Octave, from the same directory, add absolute paths (running a script can change the
working directory), then run the example or build a local package:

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

`build_pkg` stages under `out_dir`, removes staging on return or failure, and returns
`ricemath-frame-<version>.tar.gz`. Choose an output directory outside the checkout.
The archive contains the source helpers, generated `+ricemath` namespace, supplied MEX binary,
DESCRIPTION, an INDEX enumerated by `tools/matlab/gen_mex.py --list`, and both licence files.
It is specific to the host ABI and platform of the supplied MEX binary; build again on another
platform. `pkg('uninstall', '-local', 'ricemath-frame')` removes the local installation.

## Build with MATLAB

Build the C static library as above, using a Rust target compatible with MATLAB's compiler.
On Linux, the MATLAB command is:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_frame_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_frame_mex');
```

Add `matlab/src`, `matlab/generated` and `target/matlab` with absolute paths as above.
Adapt system libraries and the static library filename for the host compiler. The gate does
not run MATLAB: no MATLAB licence is available. MATLAB `checkcode` is an owner step (D54).
The Octave package builder and `%!test` runner require Octave; MATLAB uses the source paths.

## API

Use `out = ricemath.frame.function(arguments)` or `[out, err] = ...`. Numeric inputs are
real arrays. All-double arguments select f64; any single argument converts all arguments
to single and selects the C `_f32` export where it exists. `version` and `error_kind` have
no `_f32` C export, and `work_len` is a count operation. No MATLAB function has an `_f32` suffix.

Fixed-size vectors have their length in the first dimension: points are `2×1`, end vectors
are `6×1`, and the linear section load vector is `[w1; w2; a; b]`. Element, load and section
calls accept batches in trailing dimensions; scalar arguments broadcast over these dimensions.
Outputs have shape `result_length × 1 × batch_dimensions`. Stiffness matrices are returned
as 36- or 16-entry columns in C row order; use `reshape(out, 6, 6).'` or
`reshape(out, 4, 4).'` to obtain a matrix. Dynamic model and slice calls accept vectors.
`ldlt_solve` takes a row-order flat matrix and returns only the solution, leaving inputs unchanged.

A model is a flat numeric vector: counts `[n_nodes; n_elements; n_supports; n_loads]`,
plus `n_member_loads` for frames, then all node records, element records, support records,
load records and (frames only) member-load records. Records follow C field order:

| Record | Values per record |
|---|---|
| node | `x, y` |
| bar | `start, end, e, area` |
| member | `start, end, e, area, inertia, release` |
| support | `node, fix_x, fix_y, fix_r, spring_x, spring_y, spring_r` |
| nodal load | `node, fx, fy, moment` |
| member load | `member, N1, V1, M1, N2, V2, M2` |

Indices start at zero; release codes are 0 (neither), 1 (start), 2 (end), 3 (both).
Trusses require zero rotational flags, springs and moments. Flatten records in row order,
for example `reshape(records.', [], 1)`. Work buffers are allocated by the gateway.
Let `n` be two degrees of freedom per truss node or three per frame node and `m` the member count.
Solvers return `[disp; react]` (each length `n`); P-delta adds `[axial; iterations]`.
Force recovery returns one value per bar or six consecutive local values per frame member.
No success result is a struct; the table lists the entries of `out`.

In the table, `rm_frame_` is the C prefix. Each mechanics export also has `_f32`;
`version`, `error_kind` and `work_len` have only the listed C export.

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

For fallible calls, the one-output form throws `ricemath:frame:<kind_name>` with the Rust
error text. The two-output form returns `out = []` and an error struct on a C failure;
`err = []` on success. Shape, type and gateway validation errors still throw in either form.
Identifiers use `invalid_input`, `unstable`, `no_value`, `null_pointer`, `panic` or
`unknown_error`. The error struct has `status`, `kind_name`, `argument` (zero-based C
argument position, or -1), `field`, `reason` and `message`. Only numeric detail fields
selected by the C detail mask exist: `expected`, `found`, `index`, `expected_value`,
`found_value`. Integer detail fields use uint64; scalar value details use double.
The C `rm_frame_error_kind_name` supplies `kind_name`; it has no separate MATLAB wrapper.

## Bits

All mechanics calculations happen in the C library and Rust core. Numeric conversions at
the boundary select the precision; the wrappers add no numerical formulas. The replay
in `matlab/tests/test_replay.m` compares every native fixture record, result bits, status
codes and detail fields in both precisions with the Rust core. It reads generated native
records from `RICEMATH_FRAME_RESULTS`; fixture values are never copied into these tests.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`, run `mh_style matlab`, `mh_lint matlab` and
`mh_metric --ci matlab`, lint the C gateway with GCC and available clang-tidy/cppcheck,
build the MEX gateway and replay fixtures. An Octave run discovers every `test_*.m` file:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-frame-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FRAME_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

The documentation test compares the example source and printed output with this document,
checks every name from `--list`, and proves an altered output line is rejected with its line
number. The package test builds, installs, loads, calls and uninstalls in a separate Octave
process with a temporary prefix and package list. Its `onCleanup` handlers remove temporary
folders. This leaves user package settings untouched. These Octave tests run in under one minute.

Lint exceptions, when justified, use `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. Gateway exceptions use `// NOLINT(<check>): <reason>`
or `// cppcheck-suppress <id> ; <reason>`. This row needs no exceptions.

## Example

The script [example.m](../matlab/examples/example.m) uses test numbers, four typical calls
from different modules and a two-output error. `%.12g` fixes the numeric print format.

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
