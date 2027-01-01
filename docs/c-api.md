# ricemath-frame, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

The C library is a thin layer over the Rust crate. It has no formulas of its own, and every successful result has the same bits as the Rust result. The header `capi/include/ricemath_frame.h` also works in C++: it has `extern "C"` guards. Build the library from a checkout with Cargo.

## Install

Build the library from a checkout of the repository with Cargo (the Rust build tool). You need a Rust toolchain and a C compiler. The commands below are for Linux.



- Include line: `#include "ricemath_frame.h"` with `-I capi/include`.
- Platforms: the commands above are for Linux. The library has no state, so threads can call it at the same time with separate buffers.

## Prebuilt archives

Get the versioned C archives from <https://github.com/ricemath/ricemath-frame/releases>.
Select the archive for your operating system and processor.
The archive name is `ricemath-frame-capi-<version>-<target>.tar.gz`. Windows uses `ricemath-frame-capi-<version>-<target>.zip`.

| Archive | System | Processor | Use |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux with glibc | x86-64 | Normal. Recommended. |
| `aarch64-unknown-linux-gnu` | Linux with glibc | ARM64 | Normal. Recommended. |
| `x86_64-apple-darwin` | macOS | Intel | Normal. Recommended. |
| `aarch64-apple-darwin` | macOS | Apple silicon | Normal. Recommended. |
| `x86_64-pc-windows-msvc` | Windows with MSVC | x86-64 | Normal. Recommended. |
| `aarch64-pc-windows-msvc` | Windows with MSVC | ARM64 | Normal. Recommended. |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux with glibc | x86-64-v3 | Fixed processor level. |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux with glibc | x86-64-v4 | Fixed processor level. |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows with MSVC | x86-64-v3 | Fixed processor level. |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows with MSVC | x86-64-v4 | Fixed processor level. |

The normal archive works on every processor of its kind. Use it unless you need a fixed level.
A level archive is named `ricemath-frame-capi-<version>-<target>-<level>`. It gives the same results as the normal archive, bit for bit.
A program stops on a processor below the level of its archive.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help` and read the lines `x86-64-v3 (supported, searched)` and `x86-64-v4`.
The release text says when a level archive was built and not run because the build machine lacked the level.

Each archive contains `include/ricemath_frame.h` and the shared and static libraries in `lib/`.
On Windows, it also contains the DLL import library.
The archive includes `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

Download `SHA256SUMS.txt` and all ten archives from the same release.
Put these files in one folder.
Run this command in that folder:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK` before you extract it.
Add the extracted `include/` folder to your compiler's header search path.
Add the extracted `lib/` folder to your linker's library search path.
For a shared library, a program finds it by its short name (`libricemath_frame_capi.so` on Linux, `@rpath/libricemath_frame_capi.dylib` on macOS), so put `lib/` in a standard library folder or in the runtime search path of the program (an rpath, or `LD_LIBRARY_PATH` or `DYLD_LIBRARY_PATH` while testing).
On Windows, link with `ricemath_frame_capi.dll.lib` for the DLL.
Use `ricemath_frame_capi.lib` for static linking.

The C release workflow builds archives on `v*` and `c-v*` tag pushes. The tag version must match both Cargo package versions.
A manual workflow run builds and tests the archives. It does not attach files to a release.

## Quick start

A complete program that gets a result: the end forces of a beam of length 4 with an even load of 10 for each length.

```c
#include "ricemath_frame.h"
#include <stdio.h>

int main(void) {
    double out[6];
    int32_t status = rm_frame_fef_uniform(10.0, 4.0, out, NULL);
    printf("status %d\n", (int)status);
    for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "%.15g", out[k]);
    printf("\n");
    printf("version %s\n", rm_frame_version());
    return 0;
}
```

```text
status 0
0 -20 -13.3333333333333 0 -20 13.3333333333333
version 0.1.1
```

A complete program that shows an error. A length of -4 is not valid. The function returns a code. The error detail has the name of the field and the reason.

```c
#include "ricemath_frame.h"
#include <stdio.h>

int main(void) {
    double out[6];
    rm_frame_error_detail detail;
    int32_t status = rm_frame_fef_uniform(10.0, -4.0, out, &detail);
    printf("status %d kind %d (%s)\n", (int)status, (int)rm_frame_error_kind(status),
           rm_frame_error_kind_name(status));
    printf("field %s: %s\n", detail.field, detail.reason);
    return 0;
}
```

```text
status 513 kind 1 (invalid_input)
field l: must be finite and greater than 0
```

The examples in the function sections are parts of programs. Each part sits in a block with the lines `#include "ricemath_frame.h"` and `#include <stdio.h>` above it, and it runs inside `main`.

## Functions

Every function name has the prefix `rm_frame_`. In the sections below, the header `ricemath_frame.h` is the source of each declaration. Each fallible function returns an `int32_t` status and takes a `rm_frame_error_detail *detail` as its last argument. The name of the section is the name without the prefix.

| Function | What it does |
| --- | --- |
| [`work_len`](#work_len) | Tells you how much work space the solvers need. |
| [`frame_local_stiffness`](#frame_local_stiffness) | Tells you how stiff one beam is, in the axes of the beam. |
| [`frame_global_stiffness`](#frame_global_stiffness) | Tells you how stiff one beam is, when it lies at any angle in the structure. |
| [`truss_global_stiffness`](#truss_global_stiffness) | Tells you how stiff one truss bar is, when it lies at any angle. |
| [`released_local_stiffness`](#released_local_stiffness) | Tells you how stiff a beam is when one or both ends have a hinge. |
| [`fef_uniform`](#fef_uniform) | Tells you the end forces of a beam that carries an even load along its whole length. |
| [`fef_partial_uniform`](#fef_partial_uniform) | Tells you the end forces of a beam when an even load covers only a part of it. |
| [`fef_point`](#fef_point) | Tells you the end forces of a beam that carries one force at one place. |
| [`fef_couple`](#fef_couple) | Tells you the end forces of a beam that carries one turning force at one place. |
| [`fef_linear`](#fef_linear) | Tells you the end forces of a beam that carries a load that grows or falls in a straight line. |
| [`fef_axial_uniform`](#fef_axial_uniform) | Tells you the end forces of a beam that carries an even load along its own axis. |
| [`fef_axial_point`](#fef_axial_point) | Tells you the end forces of a beam that carries one push or pull along its axis at one place. |
| [`fef_thermal`](#fef_thermal) | Tells you the end forces that heat puts into a beam that cannot grow or bend. |
| [`released_fixed_end`](#released_fixed_end) | Changes the end forces of a load when a member has a hinge. |
| [`local_load`](#local_load) | Turns a load that you know in global directions into the directions along and across a member. |
| [`projected_load`](#projected_load) | Turns a vertical load that is given for each horizontal length into a load for each member length. |
| [`truss_solve`](#truss_solve) | Tells you how a whole truss moves under its loads, and what force each support gives. |
| [`bar_forces`](#bar_forces) | Tells you the pull or push in each bar of a truss after you solved it. |
| [`frame_solve`](#frame_solve) | Tells you how a whole frame moves under its loads, and what force and moment each support gives. |
| [`member_end_forces`](#member_end_forces) | Tells you the forces at both ends of each member after you solved a frame. |
| [`section_forces`](#section_forces) | Tells you the axial force, shear force and moment at one place along a member. |
| [`section_deflection`](#section_deflection) | Tells you how far a member bends at one place along its length. |

These functions are in the header too. Each one is a variant of a function above: `frame_local_geometric_stiffness`, `frame_global_geometric_stiffness`, `timoshenko_local_stiffness`, `timoshenko_global_stiffness`, `spring_local_stiffness`, `spring_fixed_end`, `section_forces_point`, `section_forces_linear`, `section_forces_couple`, `section_deflection_point`, `section_deflection_linear`, `section_deflection_couple`, `ldlt_solve`, `check_slices`, `truss_check`, `frame_check`, `truss_solve_imposed`, `bar_forces_imposed`, `frame_solve_with_axial`, `frame_solve_prescribed` and `frame_solve_p_delta`. Their arguments are in the header and in the table of the Technical notes.

### work_len

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Call:** `int32_t rm_frame_work_len(size_t n, size_t *out, rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | The count of degrees of freedom. | whole number |
| `out` | `size_t *` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. The number `n * (n + 1)`.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: it does not return an error. A very large `n` makes the number too big for the type. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** none. `rm_frame_work_len` counts values and has the same form for both precisions.
- **Method:** It multiplies `n` by `n + 1`.
- **Example:**

```c
size_t length;
int32_t status = rm_frame_work_len(6, &length, NULL);
printf("status %d\n", (int)status);
printf("length %lu\n", (unsigned long)length);
```

```text
status 0
length 42
```

### frame_local_stiffness

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Call:** `int32_t rm_frame_frame_local_stiffness(double e, double a, double i, double l, double out[36], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | force per area | The modulus of elasticity | more than 0 |
| `a` | `double` | length² | The cross-section area | more than 0 |
| `i` | `double` | length to the 4th power | The second moment of area of the cross-section | more than 0 |
| `l` | `double` | length | The length  | more than 0 |
| `out` | `double[36]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. A 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`). What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_frame_local_stiffness_f32` has the same arguments with `float` in place of `double`.
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.
- **Example:**

```c
double out[36];
int32_t status = rm_frame_frame_local_stiffness(200000000.0, 0.01, 0.00008, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int r = 0; r < 6; r++) {
  for (int c = 0; c < 6; c++) printf(c ? " %.6g" : "%.6g", out[r * 6 + c]);
  printf("\n");
}
```

```text
status 0
500000 0 0 -500000 0 0
0 3000 6000 0 -3000 6000
0 6000 16000 0 -6000 8000
-500000 0 0 500000 0 0
0 -3000 -6000 0 3000 -6000
0 6000 8000 0 -6000 16000
```

### frame_global_stiffness

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Call:** `int32_t rm_frame_frame_global_stiffness(double e, double a, double i, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | force per area | The modulus of elasticity | more than 0 |
| `a` | `double` | length² | The cross-section area | more than 0 |
| `i` | `double` | length to the 4th power | The second moment of area of the cross-section | more than 0 |
| `start` | `const double [2]` | length | The end points `[x, y]` in length units | finite; the two points differ; must not be NULL |
| `end` | `const double [2]` | length | The end points `[x, y]` in length units | finite; the two points differ; must not be NULL |
| `out` | `double[36]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_frame_global_stiffness_f32` has the same arguments with `float` in place of `double`.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.
- **Example:**

```c
const double start[2] = {0.0, 0.0};
const double end[2] = {4.0, 3.0};
double out[36];
int32_t status = rm_frame_frame_global_stiffness(200000000.0, 0.01, 0.00008, start, end, out, NULL);
printf("status %d\n", (int)status);
for (int r = 0; r < 6; r++) {
  for (int c = 0; c < 6; c++) printf(c ? " %.6g" : "%.6g", out[r * 6 + c]);
  printf("\n");
}
```

```text
status 0
256553 191263 -2304 -256553 -191263 -2304
191263 144983 3072 -191263 -144983 3072
-2304 3072 12800 2304 -3072 6400
-256553 -191263 2304 256553 191263 2304
-191263 -144983 -3072 191263 144983 -3072
-2304 3072 6400 2304 -3072 12800
```

### truss_global_stiffness

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Call:** `int32_t rm_frame_truss_global_stiffness(double e, double a, const double start[2], const double end[2], double out[16], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | force per area | The modulus of elasticity | more than 0 |
| `a` | `double` | length² | The area | more than 0 |
| `start` | `const double [2]` | length | The end points `[x, y]`, finite and different | finite; must not be NULL |
| `end` | `const double [2]` | length | The end points `[x, y]`, finite and different | finite; must not be NULL |
| `out` | `double[16]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. A 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_truss_global_stiffness_f32` has the same arguments with `float` in place of `double`.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.
- **Example:**

```c
const double start[2] = {0.0, 0.0};
const double end[2] = {4.0, 3.0};
double out[16];
int32_t status = rm_frame_truss_global_stiffness(200000000.0, 0.004, start, end, out, NULL);
printf("status %d\n", (int)status);
for (int r = 0; r < 4; r++) {
  for (int c = 0; c < 4; c++) printf(c ? " %.6g" : "%.6g", out[r * 4 + c]);
  printf("\n");
}
```

```text
status 0
102400 76800 -102400 -76800
76800 57600 -76800 -57600
-102400 -76800 102400 76800
-76800 -57600 76800 57600
```

### released_local_stiffness

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Call:** `int32_t rm_frame_released_local_stiffness(double e, double a, double i, double l, int32_t release, double out[36], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | force per area | The modulus of elasticity | more than 0 |
| `a` | `double` | length² | The cross-section area | more than 0 |
| `i` | `double` | length to the 4th power | The second moment of area of the cross-section | more than 0 |
| `l` | `double` | length | The length  | more than 0 |
| `release` | `int32_t` | none | Which end is a hinge: `Neither` 0, `Start` 1, `End` 2 or `Both` 3. | 0 to 3 |
| `out` | `double[36]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. A 6 by 6 table in local axes. A hinged end carries no moment.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_released_local_stiffness_f32` has the same arguments with `float` in place of `double`.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.
- **Example:**

```c
double out[36];
int32_t status = rm_frame_released_local_stiffness(200000000.0, 0.01, 0.00008, 4.0, 1, out, NULL);
printf("status %d\n", (int)status);
for (int r = 0; r < 6; r++) {
  for (int c = 0; c < 6; c++) printf(c ? " %.6g" : "%.6g", out[r * 6 + c]);
  printf("\n");
}
```

```text
status 0
500000 0 0 -500000 0 0
0 750 0 0 -750 3000
0 0 0 0 0 0
-500000 0 0 500000 0 0
0 -750 0 0 750 -3000
0 3000 0 0 -3000 12000
```

### fef_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Call:** `int32_t rm_frame_fef_uniform(double w, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `double` | finite | The load for each length | force per length |
| `l` | `double` | length | The member length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `w` is not finite, `l` is not finite or not more than 0, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_uniform_f32` has the same arguments with `float` in place of `double`.
- **Method:** It uses the closed formula for a beam with both ends held.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_uniform(10.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 -20 -13.3333 0 -20 13.3333
```

### fef_partial_uniform

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Call:** `int32_t rm_frame_fef_partial_uniform(double w, double a, double b, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `double` | force per length | The load for each length | finite |
| `a` | `double` | length | The start of the load, measured from the start node | from 0 to `l` |
| `b` | `double` | more than `a` | The end of the load, measured from the start node | up to `l` |
| `l` | `double` | length | The length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_partial_uniform_f32` has the same arguments with `float` in place of `double`.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_partial_uniform(10.0, 1.0, 3.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 -10 -9.16667 0 -10 9.16667
```

### fef_point

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Call:** `int32_t rm_frame_fef_point(double p, double a, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | finite | The force across the beam | force |
| `a` | `double` | length | The place, measured from the start node | from 0 to `l` |
| `l` | `double` | length | The length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_point_f32` has the same arguments with `float` in place of `double`.
- **Method:** It uses the beam shape functions at the place of the force.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_point(20.0, 2.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 -10 -10 0 -10 10
```

### fef_couple

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Call:** `int32_t rm_frame_fef_couple(double m, double a, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `double` | finite | The moment | force times length |
| `a` | `double` | length | The place, measured from the start node | from 0 to `l` |
| `l` | `double` | length | The length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_couple_f32` has the same arguments with `float` in place of `double`.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_couple(15.0, 1.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 4.21875 -2.8125 0 -4.21875 4.6875
```

### fef_linear

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Call:** `int32_t rm_frame_fef_linear(double w1, double w2, double a, double b, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w1` | `double` | force per length | The load for each length at `a` | finite |
| `w2` | `double` | force per length | The load for each length at `b` | finite |
| `a` | `double` | from 0 | The start of the load | less than `b` |
| `b` | `double` | more than `a` | The end of the load | up to `l` |
| `l` | `double` | length | The length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_linear_f32` has the same arguments with `float` in place of `double`.
- **Method:** It integrates the straight-line load against the beam shape functions.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_linear(0.0, 10.0, 0.0, 4.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 -6 -5.33333 0 -14 8
```

### fef_axial_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Call:** `int32_t rm_frame_fef_axial_uniform(double n, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `double` | force per length | The load for each length along the member | finite |
| `l` | `double` | length | The length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_axial_uniform_f32` has the same arguments with `float` in place of `double`.
- **Method:** It shares the total load `n·l` equally between the two ends.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_axial_uniform(5.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
-10 0 0 -10 0 0
```

### fef_axial_point

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Call:** `int32_t rm_frame_fef_axial_point(double p, double a, double l, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | force | The axial force | finite |
| `a` | `double` | length | The place, measured from the start node | from 0 to `l` |
| `l` | `double` | length | The length | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces. Only the two axial values are not zero.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_axial_point_f32` has the same arguments with `float` in place of `double`.
- **Method:** It shares the force between the two ends in the ratio of the distances.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_axial_point(20.0, 1.0, 4.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
-15 0 0 -5 0 0
```

### fef_thermal

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Call:** `int32_t rm_frame_fef_thermal(double e, double a, double i, double alpha, double dt, double dt_grad, double depth, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | force per area | The modulus of elasticity | more than 0 |
| `a` | `double` | length² | The area | more than 0 |
| `i` | `double` | length⁴ | The second moment of area | more than 0 |
| `alpha` | `double` | 1 per degree | The expansion for each degree of temperature | finite |
| `dt` | `double` | temperature | The change of temperature of the whole member | finite |
| `dt_grad` | `double` | temperature | The top temperature minus the bottom temperature | finite |
| `depth` | `double` | length | The height of the cross-section | more than 0 |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces in local axes: an axial pair and a moment pair.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_fef_thermal_f32` has the same arguments with `float` in place of `double`.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.
- **Example:**

```c
double out[6];
int32_t status = rm_frame_fef_thermal(200000000.0, 0.01, 0.00008, 0.000012, 20.0, 10.0, 0.3, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
480 0 -6.4 -480 0 6.4
```

### released_fixed_end

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Call:** `int32_t rm_frame_released_fixed_end(double l, const double fef[6], int32_t release, double out[6], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `double` | length | The member length | more than 0 |
| `fef` | `const double [6]` | force; moment | The six end forces from a `fef_` function | all finite; must not be NULL |
| `release` | `int32_t` | none | `Neither`, `Start`, `End` or `Both` | finite |
| `out` | `double[6]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Six end forces for the member with the hinge.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_released_fixed_end_f32` has the same arguments with `float` in place of `double`.
- **Method:** It removes the moment of each hinged end by static condensation.
- **Example:**

```c
const double fef[6] = {0.0, -20.0, -13.33, 0.0, -20.0, 13.33};
double out[6];
int32_t status = rm_frame_released_fixed_end(4.0, fef, 1, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 -15.0012 0 0 -24.9988 19.995
```

### local_load

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Call:** `int32_t rm_frame_local_load(double qx, double qy, const double start[2], const double end[2], double out[2], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `qx` | `double` | force per length | The load components for each member length in global X and Y | finite |
| `qy` | `double` | force per length | The load components for each member length in global X and Y | finite |
| `start` | `const double [2]` | length | The member end points `[x, y]` | finite and different; must not be NULL |
| `end` | `const double [2]` | length | The member end points `[x, y]` | finite and different; must not be NULL |
| `out` | `double[2]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Two numbers `[along, across]`, the load for each length in local axes.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_local_load_f32` has the same arguments with `float` in place of `double`.
- **Method:** It rotates the load by the angle of the member.
- **Example:**

```c
const double start[2] = {0.0, 0.0};
const double end[2] = {4.0, 3.0};
double out[2];
int32_t status = rm_frame_local_load(3.0, -5.0, start, end, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 2; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
-0.6 -5.8
```

### projected_load

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Call:** `int32_t rm_frame_projected_load(double qy, const double start[2], const double end[2], double out[2], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `qy` | `double` | force per length | The vertical load for each horizontal length | finite |
| `start` | `const double [2]` | length | The member end points `[x, y]` | finite and different; must not be NULL |
| `end` | `const double [2]` | length | The member end points `[x, y]` | finite and different; must not be NULL |
| `out` | `double[2]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Two numbers `[along, across]`, the load for each member length in local axes.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_projected_load_f32` has the same arguments with `float` in place of `double`.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.
- **Example:**

```c
const double start[2] = {0.0, 0.0};
const double end[2] = {4.0, 3.0};
double out[2];
int32_t status = rm_frame_projected_load(-2.0, start, end, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 2; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
-0.96 -1.28
```

### truss_solve

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Call:** `int32_t rm_frame_truss_solve(const rm_frame_truss *model, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `const rm_frame_truss *` | see Number types | The model: nodes, members or bars, supports, loads. A model array may be NULL only when its count is 0. | must not be NULL; valid model |
| `work, work_len` | `double *`, `size_t` | none | Scratch memory that you own. | at least `n * (n + 1)` values (see `work_len`) |
| `disp, disp_len` | `double *`, `size_t` | length; radian | Filled with the node movements. | exactly `n` values |
| `react, react_len` | `double *`, `size_t` | force; moment | Filled with the support forces. | exactly `n` values |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite, and `RM_FRAME_UNSTABLE` for a mechanism. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite. What to correct: Add supports until the structure cannot move without bending, and check the lists and counts.
- **Single precision:** `rm_frame_truss_solve_f32` has the same arguments with `float` in place of `double`.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.
- **Example:**

```c
const double nodes[3][2] = {{0, 0}, {4, 0}, {2, 3}};
const rm_frame_bar bars[3] = {{0, 1, 2e8, 0.004}, {1, 2, 2e8, 0.004}, {0, 2, 2e8, 0.004}};
const rm_frame_support supports[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}};
const rm_frame_nodal_load loads[1] = {{2, {10, -20, 0}}};
const rm_frame_truss model = {nodes, 3, bars, 3, supports, 2, loads, 1};
double work[42]; /* work_len(6) = 6 * 7 */
double disp[6]; double react[6];
int32_t status = rm_frame_truss_solve(&model, work, 42, disp, 6, react, 6, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "disp %.15g", disp[k]);
printf("\n");
for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "react %.15g", react[k]);
printf("\n");
```

```text
status 0
disp 0 0 5.83333333333333e-05 0 0.000102404426949529 -8.45446758069887e-05
react -10 2.5 -0 17.5 -0 0
```

### bar_forces

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Call:** `int32_t rm_frame_bar_forces(const rm_frame_truss *model, const double *disp, size_t disp_len, double *out, size_t out_len, rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `const rm_frame_truss *` | see Number types | The model: nodes, members or bars, supports, loads. A model array may be NULL only when its count is 0. | must not be NULL; valid model |
| `disp, disp_len` | `const double *`, `size_t` | length; radian | The movements from the solve. | exactly `n` values |
| `out, out_len` | `double *`, `size_t` | force; moment | Filled with one axial force for each bar. | `out_len` equals the bar count |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. `out` holds the axial force of each bar. A pull is positive.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_bar_forces_f32` has the same arguments with `float` in place of `double`.
- **Method:** It multiplies the stiffness of each bar by the change of its length.
- **Example:**

```c
const double nodes[3][2] = {{0, 0}, {4, 0}, {2, 3}};
const rm_frame_bar bars[3] = {{0, 1, 2e8, 0.004}, {1, 2, 2e8, 0.004}, {0, 2, 2e8, 0.004}};
const rm_frame_support supports[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}};
const rm_frame_nodal_load loads[1] = {{2, {10, -20, 0}}};
const rm_frame_truss model = {nodes, 3, bars, 3, supports, 2, loads, 1};
double work[42]; /* work_len(6) = 6 * 7 */
double disp[6]; double react[6];
int32_t status = rm_frame_truss_solve(&model, work, 42, disp, 6, react, 6, NULL);
double forces[3];
status = rm_frame_bar_forces(&model, disp, 6, forces, 3, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 3; k++) printf(k ? " %.15g" : "forces %.15g", forces[k]);
printf("\n");
```

```text
status 0
forces 11.6666666666667 -21.0323824402066 -3.00462606288666
```

### frame_solve

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Call:** `int32_t rm_frame_frame_solve(const rm_frame_frame *model, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `const rm_frame_frame *` | see Number types | The model: nodes, members or bars, supports, loads. A model array may be NULL only when its count is 0. | must not be NULL; valid model |
| `work, work_len` | `double *`, `size_t` | none | Scratch memory that you own. | at least `n * (n + 1)` values (see `work_len`) |
| `disp, disp_len` | `double *`, `size_t` | length; radian | Filled with the node movements. | exactly `n` values |
| `react, react_len` | `double *`, `size_t` | force; moment | Filled with the support forces. | exactly `n` values |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite, and `RM_FRAME_UNSTABLE` for a mechanism. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite. What to correct: Add supports until the structure cannot move without bending, and check the lists and counts.
- **Single precision:** `rm_frame_frame_solve_f32` has the same arguments with `float` in place of `double`.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.
- **Example:**

```c
const double nodes[2][2] = {{0, 0}, {4, 0}};
const rm_frame_member members[1] = {{0, 1, 2e8, 0.01, 8e-5, RM_FRAME_RELEASE_NEITHER}};
const rm_frame_support supports[1] = {{0, {1, 1, 1}, {0, 0, 0}}};
const rm_frame_nodal_load loads[1] = {{1, {0, -10, 0}}};
const rm_frame_frame model = {nodes, 2, members, 1, supports, 1, loads, 1, NULL, 0};
double work[42]; /* work_len(6) = 6 * 7 */
double disp[6]; double react[6];
int32_t status = rm_frame_frame_solve(&model, work, 42, disp, 6, react, 6, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "disp %.15g", disp[k]);
printf("\n");
for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "react %.15g", react[k]);
printf("\n");
```

```text
status 0
disp 0 0 0 0 -0.0133333333333333 -0.005
react 0 10 40 -0 0 0
```

### member_end_forces

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Call:** `int32_t rm_frame_member_end_forces(const rm_frame_frame *model, const double *disp, size_t disp_len, double (*out)[6], size_t out_len, rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `const rm_frame_frame *` | see Number types | The model: nodes, members or bars, supports, loads. A model array may be NULL only when its count is 0. | must not be NULL; valid model |
| `disp, disp_len` | `const double *`, `size_t` | length; radian | The movements from the solve. | exactly `n` values |
| `out, out_len` | `double (*)[6]`, `size_t` | force; moment | Filled with six end forces for each member. | `out_len` equals the member count |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_member_end_forces_f32` has the same arguments with `float` in place of `double`.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.
- **Example:**

```c
const double nodes[2][2] = {{0, 0}, {4, 0}};
const rm_frame_member members[1] = {{0, 1, 2e8, 0.01, 8e-5, RM_FRAME_RELEASE_NEITHER}};
const rm_frame_support supports[1] = {{0, {1, 1, 1}, {0, 0, 0}}};
const rm_frame_nodal_load loads[1] = {{1, {0, -10, 0}}};
const rm_frame_frame model = {nodes, 2, members, 1, supports, 1, loads, 1, NULL, 0};
double work[42]; /* work_len(6) = 6 * 7 */
double disp[6]; double react[6];
int32_t status = rm_frame_frame_solve(&model, work, 42, disp, 6, react, 6, NULL);
double forces[1][6];
status = rm_frame_member_end_forces(&model, disp, 6, forces, 1, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "forces[0] %.15g", forces[0][k]);
printf("\n");
```

```text
status 0
forces[0] 0 10 40 0 -10 -1.4210854715202e-14
```

### section_forces

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Call:** `int32_t rm_frame_section_forces(const double q[6], double w, double n, double l, double x, double out[3], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `const double [6]` | force; moment | The six end forces of the member from `member_end_forces` | finite; must not be NULL |
| `w` | `double` | force per length | The even transverse load for each length on the member | finite |
| `n` | `double` | force per length | The even axial load for each length | finite |
| `l` | `double` | length | The length | more than 0 |
| `x` | `double` | length | The place, measured from the start node | from 0 to `l` |
| `out` | `double[3]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Three numbers `[N, V, M]` at `x`.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_section_forces_f32` has the same arguments with `float` in place of `double`.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.
- **Example:**

```c
const double q[6] = {0.0, 20.0, 13.33, 0.0, 20.0, -13.33};
double out[3];
int32_t status = rm_frame_section_forces(q, 10.0, 0.0, 4.0, 2.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 3; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
-0 40 46.67
```

### section_deflection

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Call:** `int32_t rm_frame_section_deflection(const double d[6], double e, double i, double w, double l, double x, double out[2], rm_frame_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `const double [6]` | length; radian | The six end movements of the member in local axes | finite; must not be NULL |
| `e` | `double` | force per area | The modulus of elasticity | more than 0 |
| `i` | `double` | length⁴ | The second moment of area | more than 0 |
| `w` | `double` | force per length | The even transverse load for each length | finite |
| `l` | `double` | length | The length | more than 0 |
| `x` | `double` | length | The place, measured from the start node | from 0 to `l` |
| `out` | `double[2]` | see Result | You own this memory. The function writes it only when it returns 0. | must not be NULL |
| `detail` | `rm_frame_error_detail *` | none | Receives the error detail. | may be NULL |

- **Result:** Written to `out` when the status is 0. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:** It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite. A null pointer gives `RM_FRAME_NULL_POINTER`. Cause: a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`detail.field`) so that it meets its limits.
- **Single precision:** `rm_frame_section_deflection_f32` has the same arguments with `float` in place of `double`.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.
- **Example:**

```c
const double d[6] = {0.0, 0.0, 0.0, 0.0, -0.002, 0.0005};
double out[2];
int32_t status = rm_frame_section_deflection(d, 200000000.0, 0.00008, 10.0, 4.0, 2.0, out, NULL);
printf("status %d\n", (int)status);
for (int k = 0; k < 2; k++) printf(k ? " %.6g" : "%.6g", out[k]);
printf("\n");
```

```text
status 0
0 -0.000833333
```

## Errors



## Number types

C types: `double` (f64) in the plain functions, `float` (f32) in the `_f32` functions; `size_t` for counts and indices (from 0); `int32_t` for flags, release codes and status.



### Models and buffer lengths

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

### Memory, pointers and threads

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

## Accuracy

The library results were compared with an independent calculation made with the Python package `mpmath` at high precision. The comparison covers 21 functions, in f64 and f32, and 4802 test rows in all. For each row, the report measures the error as a multiple of the machine epsilon (the smallest relative step of the number type). The largest measured ratio is 6578 for f64 and 56.91 for f32. This is a measured ratio, not a percentage, and it is no guarantee for each model. The calculation is linear elastic, small-displacement and plane. The library does not check a member against a design standard.

## Numbers with an uncertainty

This part is optional. A program that does not need it does not include its header and does not change.
The plain functions above do not change.

Include `ricemath_frame_uncertain.h` (it includes `ricemath_frame.h`). For each plain function that has an uncertain form, the library has `rm_frame_<name>_u` and `rm_frame_<name>_f32_u`. Give one `rm_measured` (value, std_dev) for each real input, in the order of the plain function, and get one `rm_measured_out` (value, std_dev, note) for each output. The value has the same bits as the plain result. A std_dev of 0 is an exact input.

| Plain call | Uncertain call |
|---|---|
| `rm_frame_fef_uniform(w, l, out, &detail)` | `rm_frame_fef_uniform_u(w_m, l_m, out_m, &detail)` |
| `double out[6]` | `rm_measured_out out_m[6]` |

```c
rm_measured w = { -10.0, 0.5 };   /* value, std_dev */
rm_measured l = { 4.0, 0.0 };     /* exact */
rm_measured_out out[6];
int32_t status = rm_frame_fef_uniform_u(w, l, out, NULL);
if (status == 0 && out[1].note != 0) puts(rm_frame_note_text(out[1].note));
```

### How to read note

Read `note` after every call. A warning does not make the status non-zero, so `if (status)` does not show it. `note` is 0 (nothing to report) or `kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: the nominal value plus or minus 2 std_dev of that input leaves its range; the result is valid. Kind 2 is `unavailable`: value and std_dev are NaN. `rm_frame_note_text(note)` gives a static text.

### Errors

A std_dev that is negative, infinite or NaN gives kind 7 `bad_std_dev` with the position of the input. Kind 8 is `bad_correlation` and kind 9 is `unavailable` (the only output has no correct std_dev). A nominal value outside its range is the plain error. An error writes nothing to the outputs.

### Linked inputs: the `_propagate` form

`rm_frame_<name>_propagate` (and `_f32_propagate`) takes arrays: `value`, `std_dev`, `corr` (n x n, row-major, NULL for independent inputs), and writes `out_value`, `out_std_dev`, `out_note` and `out_grad` (outputs x inputs, row-major, may be NULL). `out_grad` holds the partial derivative of every input, also of an exact input. The output variance is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.d/_frame.md).

### Unreleased

- C library: static, shared and `no_std` static library, with a generated header. Every function works in `f64` and `f32`, and the models are C structs. Build it from a checkout.

## Help

Open an issue at https://github.com/ricemath/ricemath-frame/issues for a question or a fault.

## Technical notes

Firmware: build the `no_std` static library with the target installed:

```sh
cargo rustc --release -p ricemath-frame-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

It contains a panic handler, so firmware links one Rust static library only. Model checks, solves and force recovery are absent without `std`: they copy C models into Rust elements. Element, load, section, release, linear algebra and work-length functions remain available. The header declares the full host API; do not call the absent model functions from firmware.

The header `capi/include/ricemath_frame.h` is generated, not hand edited:

```sh
python3 -I tools/gen_capi.py
```

### Arguments of every function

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

---

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain functions use `double`. Use the `_f32` ending for `float` inputs and outputs.
For example, `rm_frame_fef_uniform_f32(-10.0f, 4.0f, out, NULL)` gives
`[0, 20, 13.333333, 0, 20, -13.333333]` in a six-float output array (status 0).

Use `_ratio` for pairs `rm_ratio { int64_t num; int64_t den; }`. A denominator of zero
is an error; a negative denominator is accepted. For example,
`rm_frame_frame3d_amplify_p_delta_af_ratio((rm_ratio){1,3}, (rm_ratio){1,1},
(rm_ratio){3,1}, &out, NULL)` gives `{1,2}` exactly (status 0).
An exact output that does not fit the pair is an error, with no output write.
Other ratio forms round each input once to double and give the plain double result.
An integer-valued ratio that double cannot represent exactly is rejected.

Use `_i64` for integer real inputs. For example,
`rm_frame_fef_uniform_i64(-10, 4, out, NULL)` gives
`[0, 20, 13.333333333333334, 0, 20, -13.333333333333334]` (status 0).
C silently converts an `int64_t` to double, including above 2^53; this ending avoids
that loss. An `int32_t` goes into `_i64` without loss. Rounded forms reject 2^53 + 1;
the exact amplification form can retain it. Fixed input arrays use arrays of the
same input number type and stack conversion storage; the library allocates nothing.

The generated [C number-form table](c-number-forms.tsv) accounts for every form in
[the shared index](number-forms.tsv), including each omitted name and its reason.
Variable-length matrix, solver and model forms retain their existing float bindings.
Their ratio and integer forms need conversion workspace or a model ABI that the present
binding does not supply. Functions with no plain C binding have no C number forms.
A dash in the shared index supplies no new form. Existing names keep their signatures.
