# ricemath-frame for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how beams and bars move and what forces they carry.
It returns displacements, support reactions and member forces.
It calculates mechanics. A qualified person must check each structural use.
It does not decide whether a design is safe.

The Kotlin package is a thin layer over the Java classes.
It adds named arguments, default arguments and result fields with names.
It does no calculation of its own and it makes no native call of its own.
Use it on a desktop JVM or a server JVM. Use Java 22 or later.
The package does not run on Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`.
You also build the native library. Run these steps in the repository root.

```sh
cargo build --release -p ricemath-frame-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/frame/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/frame/kotlin/*.kt
```

Add `target/kotlin/classes`, `target/kotlin/java` and the Kotlin standard library to the class path.
The native file is `libricemath_frame_capi.so` on Linux, `libricemath_frame_capi.dylib` on macOS, or `ricemath_frame_capi.dll` on Windows.
Its platform and architecture must match your JVM.
Set `-Dricemath.frame.lib` to the absolute path of that file.
Always run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.kt`.

```kotlin
import com.ricemath.frame.FrameException
import com.ricemath.frame.kotlin.Frame
import com.ricemath.frame.kotlin.Measured

fun main() {
    val forces = Frame.fefUniform(w = -2.0, l = 3.0)
    println(forces)
    try {
        Frame.fefUniform(w = 1.0, l = -1.0)
    } catch (error: FrameException) {
        println(error.kind.name + ": " + error.field)
    }
    val measured = Frame.fefUniform(w = Measured(value = -2.0), l = Measured(value = 3.0))
    val shear = measured["v1"]
    println(shear.value.toString() + " +/- " + shear.stdDev.toString())
    val note = if (shear.note != null) {
        shear.note
    } else if (shear.warnings.isNotEmpty()) {
        shear.warnings.joinToString(separator = "; ")
    } else {
        "none"
    }
    println("note: " + note)
}
```

```sh
kotlinc -jvm-target 22 -cp target/kotlin/classes:target/kotlin/java -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED -cp target/kotlin/example:target/kotlin/classes:target/kotlin/java -Dricemath.frame.lib="$PWD/target/release/libricemath_frame_capi.so" ExampleKt
```

Output:

```text
n1=0.0, v1=3.0, m1=1.5, n2=0.0, v2=3.0, m2=-1.5
INVALID_INPUT: l
3.0 +/- 0.0
note: none
```

## Errors

`FrameException` is the Java exception. It is unchecked.
Read `kind`, then `field`, then `reason`.
The message is the kind, the field and the reason, separated by colons.
`kind` is `INVALID_INPUT`, `UNSTABLE`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_STD_DEV`, `BAD_CORRELATION` or `UNAVAILABLE`.
The other public fields copy the C detail: `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
`set` uses bits 1, 2, 4, 8 and 16 for the five optional numeric fields, in that order.
A bad array length fails in Java before the native call.
A null reference fails in Java before the native call.

## A result with a standard deviation

Call the same function with `Measured` arguments.
`Measured` takes `value` and `stdDev`. The default of `stdDev` is 0. That input is exact.
Each field of the result is an `Uncertain` value.
Read `value` for the same bits as the plain call.
Read `stdDev` for the standard deviation, in the unit of that output.
Read `gradient` for the partial derivatives, in the order of the plain inputs.
Read `warnings` for a near-limit note. The result is still valid.
Read `note` for the reason when the output has no standard deviation.
`note` is null when a standard deviation exists.
A warning is not a failure. An unavailable note means that field has no usable value.

Propagate calls take `value`, `stdDev` and `corr`.
The default of `corr` is null. Null means that the inputs are independent.
A release code has the default 0 (neither end).
A length argument has the default of the matching array size.

## Functions

The float form and the uncertain form share the line of the plain form.
Inputs show the units. The result shows the unit.
A `bulk` call and a `batch` call each have a line.
A form that the Java package does not expose is not a Kotlin call.
Those C functions are listed in `not-in-this-package.tsv`.

<!-- gen:kotlin-functions -->
| Function | Inputs | Result |
| --- | --- | --- |
| `error_kind` | `code` number | one number, in the units of the inputs |
| `error_kind_name` | `code` number | text |
| `version` | none | text |
| `frame_local_stiffness` | `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units. | a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end. |
| `frame_global_stiffness` | `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point. | a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`. |
| `truss_global_stiffness` | `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different. | a 4 by 4 table in the order `[x1, y1, x2, y2]`. |
| `released_local_stiffness` | `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`. | a 6 by 6 table in local axes. A hinged end carries no moment. |
| `released_fixed_end` | `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`. | six end forces for the member with the hinge. |
| `local_load` | `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different). | two numbers `[along, across]`, the load for each length in local axes. |
| `projected_load` | `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different). | two numbers `[along, across]`, the load for each member length in local axes. |
| `fef_uniform` | `w` is the load for each length (finite, force per length). `l` is the member length (more than 0). | six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end. |
| `fef_partial_uniform` | `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0). | six end forces. |
| `fef_point` | `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0). | six end forces. |
| `fef_couple` | `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0). | six end forces. |
| `fef_linear` | `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0). | six end forces. |
| `fef_axial_uniform` | `n` is the load for each length along the member (finite). `l` is the length (more than 0). | six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign. |
| `fef_axial_point` | `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0). | six end forces. Only the two axial values are not zero. |
| `fef_thermal` | `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0). | six end forces in local axes: an axial pair and a moment pair. |
| `section_forces` | `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`). | three numbers `[N, V, M]` at `x`. |
| `section_deflection` | `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`). | two numbers `[u, v]`: the movement along the member and across it at `x`. |
| `section_forces_point` | `q` end forces, `p` force, `a` area, `l` length, `x` length | 3 numbers, in the units of the inputs |
| `section_forces_linear` | `q` end forces, `w1` force per length, `w2` force per length, `a` area, `b` number, `l` length, `x` length | 3 numbers, in the units of the inputs |
| `section_forces_couple` | `q` end forces, `m` force times length, `a` area, `l` length, `x` length | 3 numbers, in the units of the inputs |
| `section_deflection_point` | `d` end movement, `e` force per area, `i` length to the fourth power, `p` force, `a` area, `l` length, `x` length | 2 numbers, in the units of the inputs |
| `section_deflection_couple` | `d` end movement, `e` force per area, `i` length to the fourth power, `m` force times length, `a` area, `l` length, `x` length | 2 numbers, in the units of the inputs |
| `section_deflection_linear` | `d` end movement, `e` force per area, `i` length to the fourth power, `load` number, `l` length, `x` length | 2 numbers, in the units of the inputs |
| `ldlt_solve` | `a` area, `b` number, `n` force | filled output lists, in the units of the inputs |
| `frame3d_rotation` | `start` length, `end` length, `up` length | 9 numbers, in the units of the inputs |
| `frame3d_local_stiffness` | `e` force per area, `g` force per area, `area` area, `iy` length to the fourth power, `iz` length to the fourth power, `j` length to the fourth power, `l` length | 144 numbers, in the units of the inputs |
| `frame3d_global_stiffness` | `e` force per area, `g` force per area, `area` area, `iy` length to the fourth power, `iz` length to the fourth power, `j` length to the fourth power, `start` length, `end` length, `up` length | 144 numbers, in the units of the inputs |
| `frame3d_amplify_p_delta_af` | `firstOrder` number, `p` force, `pCr` number | one number, in the units of the inputs |
| `frame3d_combine` | `cases` number, `factors` number, `count` number, `len` number, `out` number | filled output lists, in the units of the inputs |
| `inclined_rotation` | `cos` number, `sin` number | 9 numbers, in the units of the inputs |
| `inclined_restrain` | `k` number, `f` number, `n` force, `node` number, `cos` number, `sin` number | filled output lists, in the units of the inputs |
| `inclined_restore` | `v` number, `n` force, `node` number, `cos` number, `sin` number | filled output lists, in the units of the inputs |
| `half_bandwidth` | `a` area, `n` force | a count |
| `band_from_dense` | `a` area, `n` force, `bw` number, `band` number | filled output lists, in the units of the inputs |
| `band_ldlt_solve` | `band` number, `bw` number, `b` number, `n` force | filled output lists, in the units of the inputs |
| `work_len` | `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type. | the number `n * (n + 1)`. |
| `frame_local_geometric_stiffness` | `n` force, `l` length | 36 numbers, in the units of the inputs |
| `frame_global_geometric_stiffness` | `n` force, `start` length, `end` length | 36 numbers, in the units of the inputs |
| `timoshenko_local_stiffness` | `e` force per area, `g` force per area, `a` area, `aShear` area, `i` length to the fourth power, `l` length | 36 numbers, in the units of the inputs |
| `timoshenko_global_stiffness` | `e` force per area, `g` force per area, `a` area, `aShear` area, `i` length to the fourth power, `start` length, `end` length | 36 numbers, in the units of the inputs |
| `spring_local_stiffness` | `e` force per area, `a` area, `i` length to the fourth power, `l` length, `k1` moment per radian, `k2` moment per radian | 36 numbers, in the units of the inputs |
| `spring_fixed_end` | `e` force per area, `i` length to the fourth power, `l` length, `k1` moment per radian, `k2` moment per radian, `fef` number | 6 numbers, in the units of the inputs |
| `check_slices` | `n` force, `work` number, `disp` number, `react` number | a count |
| `truss_check` | `model` number | filled output lists, in the units of the inputs |
| `frame_check` | `model` number | filled output lists, in the units of the inputs |
| `truss_solve` | `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units. | `disp` holds the movement of each node. `react` holds the support force at each degree of freedom. |
| `bar_forces` | `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar. | `out` holds the axial force of each bar. A pull is positive. |
| `frame_solve` | `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node. | `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom. |
| `member_end_forces` | `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member. | each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end. |
| `frame_solve_with_axial` | `model` number, `axial` number, `work` number, `disp` number, `react` number | filled output lists, in the units of the inputs |
| `frame_solve_prescribed` | `model` number, `prescribed` number, `work` number, `disp` number, `react` number | filled output lists, in the units of the inputs |
| `truss_solve_imposed` | `model` number, `strain` number, `prescribed` number, `work` number, `disp` number, `react` number | filled output lists, in the units of the inputs |
| `bar_forces_imposed` | `model` number, `strain` number, `disp` number, `out` number | filled output lists, in the units of the inputs |
| `frame_solve_p_delta` | `model` number, `maxIter` number, `tol` number, `axial` number, `work` number, `disp` number, `react` number, `iterations` number | filled output lists, in the units of the inputs |
| `section_forces_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_point_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_point_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_linear_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_linear_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_couple_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_forces_couple_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_point_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_point_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_couple_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_couple_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_linear_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `section_deflection_linear_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_local_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_local_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_global_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_global_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `truss_global_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `truss_global_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_local_geometric_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_local_geometric_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_global_geometric_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame_global_geometric_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_uniform_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_uniform_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_partial_uniform_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_partial_uniform_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_point_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_point_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_couple_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_couple_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame3d_local_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame3d_local_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame3d_amplify_p_delta_af_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `frame3d_amplify_p_delta_af_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `inclined_rotation_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `inclined_rotation_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `local_load_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `local_load_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `projected_load_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `projected_load_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `released_local_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `released_local_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `timoshenko_local_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `timoshenko_local_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `timoshenko_global_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `timoshenko_global_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `released_fixed_end_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `released_fixed_end_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `spring_local_stiffness_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `spring_local_stiffness_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `spring_fixed_end_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `spring_fixed_end_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_thermal_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_thermal_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_linear_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_linear_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_axial_uniform_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_axial_uniform_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_axial_point_ratio` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_axial_point_i64` | none | Not in the Kotlin package. not in the Kotlin package |
| `note_text` | none | Not in the Kotlin package. not in the Kotlin package |
| `fef_uniform_batch` | `w` and `l` are slices of the same length as the output slice. | Not in the Kotlin package. one result for each member: six end forces or the error of `fef_uniform`. |
| `fef_point_batch` | `p`, `a` and `l` are slices of the same length as the output slice. | Not in the Kotlin package. one result for each member: six end forces or the error of `fef_point`. |
| `fef_couple_batch` | `m`, `a` and `l` are slices of the same length as the output slice. | Not in the Kotlin package. one result for each member: six end forces or the error of `fef_couple`. |
| `batch_kernel` | none | Not in the Kotlin package. the text `scalar` when the `simd` feature is off or the processor does not support it; `avx2` (x86-64) or `neon` (ARM64) when the `simd` feature is on and the processor supports it. |
| `batch_kernel` | none | Not in the Kotlin package. the text `scalar` when the `simd` feature is off or the processor does not support it; `avx2` (x86-64) or `neon` (ARM64) when the `simd` feature is on and the processor supports it. |
| `fef_couple_batch` | `m`, `a` and `l` are slices of the same length as the output slice. | Not in the Kotlin package. one result for each member: six end forces or the error of `fef_couple`. |
| `fef_point_batch` | `p`, `a` and `l` are slices of the same length as the output slice. | Not in the Kotlin package. one result for each member: six end forces or the error of `fef_point`. |
| `fef_uniform_batch` | `w` and `l` are slices of the same length as the output slice. | Not in the Kotlin package. one result for each member: six end forces or the error of `fef_uniform`. |

### work_len

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use. It gives the text `scalar`, `avx2` or `neon`.

### fef_couple_batch

**In plain words:** Does the work of `fef_couple` for many members in one call. Each result has the same bits as the single call.

### fef_point_batch

**In plain words:** Does the work of `fef_point` for many members in one call. Each result has the same bits as the single call.

### fef_uniform_batch

**In plain words:** Does the work of `fef_uniform` for many members in one call. Each result has the same bits as the single call.

### section_deflection

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

### section_forces

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

### frame_global_stiffness

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

### frame_local_stiffness

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

### truss_global_stiffness

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

### fef_couple

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

### fef_partial_uniform

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

### fef_point

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

### fef_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

### frame_solve

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

### member_end_forces

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

### local_load

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

### projected_load

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

### released_fixed_end

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

### released_local_stiffness

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

### fef_thermal

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

### bar_forces

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

### truss_solve

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

### fef_axial_point

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

### fef_axial_uniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

### fef_linear

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
<!-- /gen:kotlin-functions -->

## Release notes

The Kotlin package calls the Java classes of this library.
It adds named arguments, default arguments and named result fields.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
