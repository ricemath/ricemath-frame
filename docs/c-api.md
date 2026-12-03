# C library

`capi/` is a thin, stateless layer over the Rust crate: it has no formulas of its
own, and every successful numeric result has the bits of the Rust result in the
same precision. It computes linear elastic plane mechanics, with no design checks.
It is not published. The Rust core has no unsafe code; the C boundary uses unsafe
code to access caller memory. The core allocates nothing; model functions in the
C layer allocate to copy C arrays into Rust elements.

## Build and link

Build the static and shared libraries with the default `std` feature:

```sh
cargo build --release -p ricemath-frame-capi
```

Include `ricemath_frame.h` in the C program. On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_frame_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_frame_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For firmware, with the target installed, build the no_std static library:

```sh
cargo rustc --release -p ricemath-frame-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

It contains a panic handler, so firmware links one Rust static library only.
Model checks, solves and force recovery are absent without `std`: they copy C
models into Rust elements. Element, load, section, release, linear algebra and
work-length functions remain available. The header declares the full host API;
do not call the absent model functions from firmware.

The header `capi/include/ricemath_frame.h` is generated, not hand edited:

```sh
python3 -I tools/gen_capi.py
```

## Names, arrays and signs

`rm_frame_<function>` uses `double` (f64); `rm_frame_<function>_f32` uses `float`
(f32). `rm_frame_work_len` and the three fixed functions are precision independent.
Use the argument order in the generated header and the table below. Every
fallible function returns an `int32_t` status and takes `rm_frame_error_detail *`
as its last argument, after the output arguments. Pass `NULL` to omit details.
The fixed functions are `rm_frame_error_kind`, `rm_frame_error_kind_name` and
`rm_frame_version`; none takes a detail argument.

Points and vectors are C arrays; matrices are row-major arrays (entry
`row * columns + column`). Counts and indices are `size_t`, flags and release
codes are `int32_t`. Indices start at zero. Use one consistent set of units.
Global X points right, Y up, and rotations and moments are counterclockwise.
Local x points from start to end; local y is x turned by +90 degrees.
End displacements are `[u1, v1, theta1, u2, v2, theta2]`; end forces on the
member are `[N1, V1, M1, N2, V2, M2]`. Bar force is positive in tension.

| Release constant | Code | End moment release |
|---|---:|---|
| `RM_FRAME_RELEASE_NEITHER` | 0 | Neither |
| `RM_FRAME_RELEASE_START` | 1 | Start |
| `RM_FRAME_RELEASE_END` | 2 | End |
| `RM_FRAME_RELEASE_BOTH` | 3 | Both |

## Models and buffer lengths

The following names use double fields; their `_f32` variants use float fields.
Index, count, flag and release types do not change.

| Struct | Fields in declaration order |
|---|---|
| `rm_frame_bar` | `start`, `end`: node indices; `e`: elastic modulus; `area`: area |
| `rm_frame_member` | `start`, `end`, `e`, `area`; `inertia`: second moment; `release`: code above |
| `rm_frame_support` | `node`: index; `fix[3]`: flags; `spring[3]`: stiffnesses in X, Y, rotation |
| `rm_frame_nodal_load` | `node`: index; `force[3]`: global X force, Y force, moment |
| `rm_frame_member_load` | `member`: index; `fef[6]`: local fixed-end forces before releases |
| `rm_frame_truss` | `nodes`, `n_nodes`, `bars`, `n_bars`, `supports`, `n_supports`, `loads`, `n_loads` |
| `rm_frame_frame` | `nodes`, `n_nodes`, `members`, `n_members`, `supports`, `n_supports`, `loads`, `n_loads`, `member_loads`, `n_member_loads` |

`nodes` points to arrays of two coordinates; the other model pointers point to
arrays of the matching structs. Each `n_` count is the number of records, not
bytes. A model array may be null only when its count is zero. A non-null model
array must remain readable and unchanged throughout the call. The model pointer
itself must always be non-null.

Every `fix` flag is exactly 0 or 1. Spring stiffnesses are finite and nonnegative;
a component cannot be both fixed and on a spring. Several supports at a node
combine: flags OR and springs add. Trusses require zero rotational flags,
springs and nodal moments. Member loads add and the frame solver applies releases.
Coordinates and loads must be finite; elastic modulus, area and inertia are
positive; element endpoints must differ. Model checks report invalid data.

Let `n = 2 * n_nodes` for a truss or `3 * n_nodes` for a frame, with arithmetic
that fits `size_t`. Call `rm_frame_work_len(n, &length, detail)` for the required
work count `n * (n + 1)`; it rejects overflow. `work` has at least that many
values; `disp` and `react` each have exactly `n` values. Their ordering is
`[ux, uy]` per truss node or `[ux, uy, rz]` per frame node. Reactions are support
forces: spring components are `-k * displacement`; free components are zero.
`bar_forces` needs `out_len == n_bars`; `member_end_forces` needs
`out_len == n_members`, with `out` pointing to arrays of six values.

## Functions by module

Each name below has prefix `rm_frame_`. Except `work_len`, each also has an
`_f32` form. The arguments column lists all arguments before the final detail
pointer; `out[N]` means a writable array of N values. Numeric scalar arguments
and arrays use the selected precision. Every result column assumes status 0.

| Module | Function | Arguments before detail | Result |
|---|---|---|---|
| element | `frame_local_stiffness` | `e, a, i, l, out[36]` | Local 6×6 stiffness |
| element | `frame_global_stiffness` | `e, a, i, start[2], end[2], out[36]` | Global 6×6 stiffness |
| element | `truss_global_stiffness` | `e, a, start[2], end[2], out[16]` | Global 4×4 stiffness |
| release | `released_local_stiffness` | `e, a, i, l, release, out[36]` | Condensed stiffness |
| release | `released_fixed_end` | `l, fef[6], release, out[6]` | Condensed fixed-end forces |
| fixed_end | `fef_uniform` | `w, l, out[6]` | Uniform transverse load |
| fixed_end | `fef_partial_uniform` | `w, a, b, l, out[6]` | Uniform load on [a, b] |
| fixed_end | `fef_point` | `p, a, l, out[6]` | Transverse point load |
| fixed_end | `fef_couple` | `m, a, l, out[6]` | Point couple |
| varying | `fef_linear` | `w1, w2, a, b, l, out[6]` | Linear load on [a, b] |
| varying | `fef_axial_uniform` | `n, l, out[6]` | Uniform axial load |
| varying | `fef_axial_point` | `p, a, l, out[6]` | Axial point load |
| thermal | `fef_thermal` | `e, a, i, alpha, dt, dt_grad, depth, out[6]` | Restrained thermal end forces |
| projection | `local_load` | `qx, qy, start[2], end[2], out[2]` | Local [n, w] per member length |
| projection | `projected_load` | `qy, start[2], end[2], out[2]` | Local [n, w] from horizontal projection |
| diagram | `section_forces` | `q[6], w, n, l, x, out[3]` | [N, V, M] at x |
| diagram | `section_deflection` | `d[6], e, i, w, l, x, out[2]` | Local [u, v] at x |
| diagram | `section_forces_point` | `q[6], p, a, l, x, out[3]` | [N, V, M] at x, point load |
| diagram | `section_forces_linear` | `q[6], w1, w2, a, b, l, x, out[3]` | [N, V, M] at x, linear load |
| diagram | `section_forces_couple` | `q[6], m, a, l, x, out[3]` | [N, V, M] at x, couple |
| diagram | `section_deflection_point` | `d[6], e, i, p, a, l, x, out[2]` | Local [u, v] at x, point load |
| diagram | `section_deflection_couple` | `d[6], e, i, m, a, l, x, out[2]` | Local [u, v] at x, couple |
| diagram | `section_deflection_linear` | `d[6], e, i, load[4], l, x, out[2]` | Local [u, v] at x, linear load [w1, w2, a, b] |
| linalg | `ldlt_solve` | `a, a_len, b, n` | Factors in a, solution in b; a_len = n² |
| model | `work_len` | `n, out` | Count through `size_t *out` |
| model | `truss_check`, `frame_check` | `model` | Valid model |
| truss | `truss_solve` | `model, work, work_len, disp, disp_len, react, react_len` | Displacements and reactions |
| truss | `bar_forces` | `model, disp, disp_len, out, out_len` | Axial bar forces |
| truss | `truss_solve_imposed` | `model, strain, strain_len, prescribed, prescribed_len, work, work_len, disp, disp_len, react, react_len` | Solve with initial strains and prescribed displacements |
| truss | `bar_forces_imposed` | `model, strain, strain_len, disp, disp_len, out, out_len` | Axial bar forces with initial strains |
| frame | `frame_solve` | `model, work, work_len, disp, disp_len, react, react_len` | Displacements and reactions |
| frame | `member_end_forces` | `model, disp, disp_len, out, out_len` | Local end forces |
| frame | `frame_solve_with_axial` | `model, axial, axial_len, work, work_len, disp, disp_len, react, react_len` | Solve with known member axial forces |
| frame | `frame_solve_prescribed` | `model, prescribed, prescribed_len, work, work_len, disp, disp_len, react, react_len` | Solve with prescribed displacements |
| frame | `frame_solve_p_delta` | `model, max_iter, tol, axial, axial_len, work, work_len, disp, disp_len, react, react_len, iterations` | P-delta solve; axial is in and out, iterations is a `size_t *` |
| element | `frame_local_geometric_stiffness` | `n, l, out[36]` | Local 6×6 geometric stiffness |
| element | `frame_global_geometric_stiffness` | `n, start[2], end[2], out[36]` | Global 6×6 geometric stiffness |
| release | `timoshenko_local_stiffness` | `e, g, a, a_shear, i, l, out[36]` | Local 6×6 shear-deformable stiffness |
| release | `timoshenko_global_stiffness` | `e, g, a, a_shear, i, start[2], end[2], out[36]` | Global 6×6 shear-deformable stiffness |
| release | `spring_local_stiffness` | `e, a, i, l, k1, k2, out[36]` | Local stiffness with end springs |
| release | `spring_fixed_end` | `e, i, l, k1, k2, fef[6], out[6]` | Fixed-end forces with end springs |
| model | `check_slices` | `n, work, disp, react, out` | Slice lengths in values; `out` is `n` |

## Status codes and error details

Success is `RM_FRAME_OK` (0). For a known argument at zero-based position `k`,
an error code is `kind + 256 * (k + 1)`; otherwise it is just `kind`.
Model fields `nodes`, `bars`, `members`, `supports`, `loads` and `member_loads`
map to the position of the C `model` argument. The detail `field` retains the
core name, so it can be `members` while the code identifies `model`.
For example, `fef_uniform` with zero `l` returns 513 (kind 1, second argument).
These codes and argument positions are stable for bindings of .NET, Java, Perl
and Ada. Null checks precede conversions and the core call.

| Kind | Constant | Name from `rm_frame_error_kind_name` |
|---:|---|---|
| 1 | `RM_FRAME_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_FRAME_UNSTABLE` | `unstable` |
| 3 | `RM_FRAME_NO_VALUE` | `no_value` |
| 4 | `RM_FRAME_NULL_POINTER` | `null_pointer` |
| 5 | `RM_FRAME_PANIC` | `panic` |
| 6 | `RM_FRAME_UNKNOWN_ERROR` | `unknown_error` |

`rm_frame_error_kind(code)` extracts the low eight bits.
`rm_frame_error_kind_name(code)` returns `ok` for success and `unknown` for an
unknown kind. It and `rm_frame_version()` return static nul-terminated strings;
do not free them. `rm_frame_version()` gives the core version.

`rm_frame_error_detail` is shared by both precisions, is 208 bytes, and has this
layout on every supported target:

| Field | C type | Byte offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the return code. `set` selects valid numeric fields:
`RM_FRAME_DETAIL_EXPECTED` (1), `RM_FRAME_DETAIL_FOUND` (2),
`RM_FRAME_DETAIL_INDEX` (4), `RM_FRAME_DETAIL_EXPECTED_VALUE` (8), and
`RM_FRAME_DETAIL_FOUND_VALUE` (16). An unset numeric field is zero. Currently
only the index bit is emitted: `Unstable` puts its global degree of freedom in
`index`, including index zero. A set bit distinguishes zero from an absent value.
`field` and `reason` are nul-terminated UTF-8, truncated at character boundaries,
with zero trailing bytes. On success the entire struct is zeroed.
Use one caller-owned struct for each call in progress, or pass null. It must be
aligned, writable, and must not overlap any other argument. No error state is
stored by the library; read the struct before reusing it for another call.

## Output, pointer, panic and thread rules

Fixed-size outputs and the work-length output change only on success.
Solver slices can change on error according to the Rust core rules; do not use
partial results as a successful solve. LDLT overwrites both matrix and right-hand
side. Required pointers are non-null even for empty slices; only model arrays
with zero counts and the optional detail pointer may be null.
All pointers must be aligned and valid for their declared lengths; slices lie
within one allocation and their byte lengths fit `isize`. Buffers must be disjoint,
including from the model, its arrays and detail. The library does not check
alignment, overlap or accessible memory; invalid pointers violate the C contract.

With `std`, caught Rust panics return kind 5 and then write detail; panic aborts
and allocation failures that abort cannot be converted to codes. Without `std`,
there is no panic catcher; the firmware panic handler spins. The core functions
report errors rather than panic. Calls keep no state and may run in separate
threads with separate writable buffers and detail structs. Caller memory must
not be accessed concurrently while being written by a call.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) solves a
three-bar truss using test numbers in consistent units, recovers bar forces,
prints fixed-end forces in both precisions, then removes supports to show an
instability code and index. The gate links it against both static and shared
libraries and compares their output with this block, copied from a run:

<!-- expected output of capi/examples/example.c -->
```text
disp 0 0 5.83333333333333e-05 0 0.000102404426949529 -8.45446758069887e-05
react -10 2.5 -0 17.5 -0 0
bar forces 11.6666666666667 -21.0323824402066 -3.00462606288666
fef_uniform 0 -20 -13.3333333333333 0 -20 13.3333333333333
fef_uniform_f32 0 -20 -13.3333 0 -20 13.3333
unsupported 2 2 unstable index 3
```
