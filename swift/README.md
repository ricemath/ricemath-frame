# ricemath-frame for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how beams and bars move and what forces they carry.
It returns displacements, support reactions and member forces.
It calculates mechanics. A qualified person must check each structural use.
It does not decide whether a design is safe.

This package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package has no dependency. It calls the C library of this project.

## Install

Build the package from the source. You need the Rust toolchain and Swift 6.
Run this step in the repository root to build the C library:

```sh
cargo build --release -p ricemath-frame-capi
```

Then use a path dependency on the `swift/` folder in your `Package.swift`:

```swift
dependencies: [
    .package(path: "../ricemath-frame/swift")
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathFrame", package: "swift")
    ])
]
```

Give the linker the folder of the C library when you build and when you run:

```sh
swift build -Xlinker -L../ricemath-frame/target/release -Xlinker -rpath -Xlinker $PWD/../ricemath-frame/target/release
```

## Example

This complete program is `Sources/RiceMathFrameExample/main.swift`.

```swift
import RiceMathFrame

do {
    let forces = try fefUniform(w: -2.0, l: 3.0)
    print(forces)
    let measured = try fefUniformUncertain(
        w: Uncertain(value: -2.0, stdDev: 0.1), l: Uncertain(value: 3.0))
    print(measured[1].value, measured[1].stdDev, measured[1].note.kind)
    _ = try fefUniform(w: 1.0, l: -1.0)
} catch let error as FrameError {
    print("\(error.kind): \(error.field)")
}
```

Output:

```text
[0.0, 3.0, 1.5, 0.0, 3.0, -1.5]
3.0 0.15000000000000002 none
invalidInput: l
```

The first line is the list of end forces of a beam of 3 m with a load of -2 on each metre.
The second line is the force at the start, its standard deviation and its note.
The third line is an error: the length `l` is less than 0.

## Errors

Each call that can fail is marked `throws`. It throws a `FrameError`. Its `kind` is an `ErrorKind`:
`invalidInput`, `unstable`, `noValue`, `nullPointer`, `panic`, `unknownError`, `badStdDev`,
`badCorrelation` or `unavailable`. `field` is the name of the input that is not valid.
`argument` is the zero-based position of that input. `reason` is the text of the library.
A list with the wrong length throws `invalidInput` before the library runs.
A call that fails gives no result.

## Results with a standard deviation

Each call has a form with the end `Uncertain`. It takes `Uncertain(value:stdDev:)` for each input.
A `stdDev` of 0 means that the input is exact. It returns a list of `Measured` results.
Each result has `value`, `stdDev` and `note`. The `value` is the same number as the plain call gives.

Read the `note` after each call. A call with a warning still returns a result.
`note.kind` is `none` (nothing to report), `nearLimit` (the result is valid, but the input plus
or minus 2 `stdDev` leaves its range) or `unavailable` (`value` and `stdDev` are not numbers).
`note.input` is the zero-based position of the input that the note names. `note.text` is the text
of the library.

## Inputs and results

Use one set of units for all inputs: for example kN and m. Use radians for angles.
A table is a flat list in row-major order. A point is `[x, y]`.
Each call has a `Double` form and a `Float` form. Choose with the type of the inputs.
Global x points right and y points up. Positive turns are counterclockwise.
End forces are `[N1, V1, M1, N2, V2, M2]`.
A model is a value: `Truss`, `FrameModel` and the parts `Bar`, `Member`, `Support`, `NodalLoad`
and `MemberLoad` (the `Float` forms end in `F32`). `nodes` is the flat list `[x, y, x, y, ...]`.
A support has 3 fix flags (1 is fixed) and 3 spring stiffnesses. A nodal load has 2 forces and a moment.
`release` of a member is 0 (neither end), 1 (start), 2 (end) or 3 (both).
A solve call takes the model and three lists: `work`, `disp` and `react`. Make `work` as long as
`workLen(n: degrees)` says, where a truss node has 2 degrees and a frame node has 3.
The solve call writes `disp` and `react`, and it writes nothing when it fails.
`barForces` and `memberEndForces` return a list of `outLen` rows (1 value or 6 values for each row).
The calls are safe to use from many threads. Do not change one list during a call.

## Functions

Each line of the table is one function. The `Float` form and the form with `std_dev` have the same
name and inputs. The name of the form with `std_dev` ends in `Uncertain`.
A function marked "not in this package" has no Swift call in this release. Use the C library for it.

<!-- function table: begin -->
| Function | Inputs with units | Result with unit | Forms |
|---|---|---|---|
| `frameLocalStiffness` | `e` (force per area), `a` (area), `i` (length^4), `l` (length) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `frameGlobalStiffness` | `e` (force per area), `a` (area), `i` (length^4), `start` ([x, y] in length), `end` ([x, y] in length) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `trussGlobalStiffness` | `e` (force per area), `a` (area), `start` ([x, y] in length), `end` ([x, y] in length) | stiffness table, 4 by 4, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `releasedLocalStiffness` | `e` (force per area), `a` (area), `i` (length^4), `l` (length), `release` (code 0 to 3) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `releasedFixedEnd` | `l` (length), `fef` (6 end forces), `release` (code 0 to 3) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `localLoad` | `qx` (number), `qy` (number), `start` ([x, y] in length), `end` ([x, y] in length) | [along, across] in force per length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `projectedLoad` | `qy` (number), `start` ([x, y] in length), `end` ([x, y] in length) | [along, across] in force per length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefUniform` | `w` (force per length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefPartialUniform` | `w` (force per length), `a` (length), `b` (length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefPoint` | `p` (force), `a` (length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefCouple` | `m` (force * length), `a` (length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefLinear` | `w1` (force per length), `w2` (force per length), `a` (length), `b` (length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefAxialUniform` | `n` (force per length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefAxialPoint` | `p` (force), `a` (length), `l` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `fefThermal` | `e` (force per area), `a` (length), `i` (length^4), `alpha` (1 per temperature), `dt` (temperature), `dt_grad` (temperature), `depth` (length) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionForces` | `q` (6 end forces), `w` (force per length), `n` (force per length), `l` (length), `x` (length) | [N, V, M] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionDeflection` | `d` (6 end displacements), `e` (force per area), `i` (length^4), `w` (force per length), `l` (length), `x` (length) | [u, v] in length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionForcesPoint` | `q` (6 end forces), `p` (force), `a` (length), `l` (length), `x` (length) | [N, V, M] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionForcesLinear` | `q` (6 end forces), `w1` (force per length), `w2` (force per length), `a` (length), `b` (length), `l` (length), `x` (length) | [N, V, M] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionForcesCouple` | `q` (6 end forces), `m` (force * length), `a` (length), `l` (length), `x` (length) | [N, V, M] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionDeflectionPoint` | `d` (6 end displacements), `e` (force per area), `i` (length^4), `p` (force), `a` (length), `l` (length), `x` (length) | [u, v] in length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionDeflectionCouple` | `d` (6 end displacements), `e` (force per area), `i` (length^4), `m` (force * length), `a` (length), `l` (length), `x` (length) | [u, v] in length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `sectionDeflectionLinear` | `d` (6 end displacements), `e` (force per area), `i` (length^4), `load` (number), `l` (length), `x` (length) | [u, v] in length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `ldltSolve` | `a` (area), `b` (vector), `n` (count) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `frame3dRotation` | `start` ([x, y] in length), `end` ([x, y] in length), `up` (direction) | rotation table, 3 by 3, no unit | `Double`; `Float` |
| `frame3dLocalStiffness` | `e` (force per area), `g` (force per area), `area` (number), `iy` (length^4), `iz` (length^4), `j` (length^4), `l` (length) | stiffness table, 12 by 12, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `frame3dGlobalStiffness` | `e` (force per area), `g` (force per area), `area` (number), `iy` (length^4), `iz` (length^4), `j` (length^4), `start` ([x, y] in length), `end` ([x, y] in length), `up` (direction) | stiffness table, 12 by 12, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `frame3dAmplifyPDeltaAf` | `first_order` (number), `p` (force), `p_cr` (force) | one number | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `frame3d_combine` | see the C header | see the C header | not in this package, use the C call |
| `inclinedRotation` | `cos` (no unit), `sin` (no unit) | rotation table, 3 by 3, no unit | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `inclinedRestrain` | `k` (number), `f` (number), `n` (count), `node` (number), `cos` (no unit), `sin` (no unit) | no value, the arguments change | `Double`; `Float` |
| `inclinedRestore` | `v` (number), `n` (count), `node` (number), `cos` (no unit), `sin` (no unit) | no value, the arguments change | `Double`; `Float` |
| `halfBandwidth` | `a` (area), `n` (count) | one number (a count) | `Double`; `Float` |
| `bandFromDense` | `a` (area), `n` (count), `bw` (number), `band` (number) | no value, the arguments change | `Double`; `Float` |
| `bandLdltSolve` | `band` (number), `bw` (number), `b` (vector), `n` (count) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `workLen` | `n` (count) | one number (a count) | `Double`; `Float` |
| `frameLocalGeometricStiffness` | `n` (force), `l` (length) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `frameGlobalGeometricStiffness` | `n` (force), `start` ([x, y] in length), `end` ([x, y] in length) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `timoshenkoLocalStiffness` | `e` (force per area), `g` (force per area), `a` (area), `a_shear` (area), `i` (length^4), `l` (length) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `timoshenkoGlobalStiffness` | `e` (force per area), `g` (force per area), `a` (area), `a_shear` (area), `i` (length^4), `start` ([x, y] in length), `end` ([x, y] in length) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `springLocalStiffness` | `e` (force per area), `a` (area), `i` (length^4), `l` (length), `k1` (force * length per radian), `k2` (force * length per radian) | stiffness table, 6 by 6, in force and length units | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `springFixedEnd` | `e` (force per area), `i` (length^4), `l` (length), `k1` (force * length per radian), `k2` (force * length per radian), `fef` (6 end forces) | 6 end forces [N1, V1, M1, N2, V2, M2] in force, force, force * length | `Double`; `Float`; with `std_dev` (`Uncertain`, `Measured`) |
| `checkSlices` | `n` (count), `work` (work list), `disp` (length and radians), `react` (force and force * length) | one number (a count) | `Double`; `Float` |
| `trussCheck` | `model` (the model) | no value; it throws when the model is not valid | `Double`; `Float` |
| `frameCheck` | `model` (the model) | no value; it throws when the model is not valid | `Double`; `Float` |
| `trussSolve` | `model` (the model), `work` (work list), `disp` (length and radians), `react` (force and force * length) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `barForces` | `model` (the model), `disp` (length and radians), `out_len` (count) | the force of each bar (force) | `Double`; `Float` |
| `frameSolve` | `model` (the model), `work` (work list), `disp` (length and radians), `react` (force and force * length) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `memberEndForces` | `model` (the model), `disp` (length and radians), `out_len` (count) | 6 end forces for each member, in force, force, force * length | `Double`; `Float` |
| `frameSolveWithAxial` | `model` (the model), `axial` (force), `work` (work list), `disp` (length and radians), `react` (force and force * length) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `frameSolvePrescribed` | `model` (the model), `prescribed` (length and radians), `work` (work list), `disp` (length and radians), `react` (force and force * length) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `trussSolveImposed` | `model` (the model), `strain` (length per length), `prescribed` (length and radians), `work` (work list), `disp` (length and radians), `react` (force and force * length) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `barForcesImposed` | `model` (the model), `strain` (length per length), `disp` (length and radians), `out_len` (count) | the force of each bar (force) | `Double`; `Float` |
| `frameSolvePDelta` | `model` (the model), `max_iter` (count), `tol` (no unit), `axial` (force), `work` (work list), `disp` (length and radians), `react` (force and force * length) | writes `disp` (length, radians) and `react` (force, force * length) | `Double`; `Float` |
| `section_forces_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_point_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_point_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_linear_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_linear_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_couple_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_forces_couple_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_point_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_point_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_couple_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_couple_i64` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_linear_ratio` | see the C header | see the C header | not in this package, use the C call |
| `section_deflection_linear_i64` | see the C header | see the C header | not in this package, use the C call |
| `frame_local_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `frame_local_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `frame_global_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `frame_global_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `truss_global_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `truss_global_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `frame_local_geometric_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `frame_local_geometric_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `frame_global_geometric_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `frame_global_geometric_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_uniform_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_uniform_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_partial_uniform_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_partial_uniform_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_point_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_point_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_couple_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_couple_i64` | see the C header | see the C header | not in this package, use the C call |
| `frame3d_local_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `frame3d_local_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `frame3d_amplify_p_delta_af_ratio` | see the C header | see the C header | not in this package, use the C call |
| `frame3d_amplify_p_delta_af_i64` | see the C header | see the C header | not in this package, use the C call |
| `inclined_rotation_ratio` | see the C header | see the C header | not in this package, use the C call |
| `inclined_rotation_i64` | see the C header | see the C header | not in this package, use the C call |
| `local_load_ratio` | see the C header | see the C header | not in this package, use the C call |
| `local_load_i64` | see the C header | see the C header | not in this package, use the C call |
| `projected_load_ratio` | see the C header | see the C header | not in this package, use the C call |
| `projected_load_i64` | see the C header | see the C header | not in this package, use the C call |
| `released_local_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `released_local_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `timoshenko_local_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `timoshenko_local_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `timoshenko_global_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `timoshenko_global_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `released_fixed_end_ratio` | see the C header | see the C header | not in this package, use the C call |
| `released_fixed_end_i64` | see the C header | see the C header | not in this package, use the C call |
| `spring_local_stiffness_ratio` | see the C header | see the C header | not in this package, use the C call |
| `spring_local_stiffness_i64` | see the C header | see the C header | not in this package, use the C call |
| `spring_fixed_end_ratio` | see the C header | see the C header | not in this package, use the C call |
| `spring_fixed_end_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_thermal_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_thermal_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_linear_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_linear_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_axial_uniform_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_axial_uniform_i64` | see the C header | see the C header | not in this package, use the C call |
| `fef_axial_point_ratio` | see the C header | see the C header | not in this package, use the C call |
| `fef_axial_point_i64` | see the C header | see the C header | not in this package, use the C call |
<!-- function table: end -->

## Function notes

### workLen

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

### sectionDeflection

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

### sectionForces

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

### frameGlobalStiffness

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

### frameLocalStiffness

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

### trussGlobalStiffness

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

### fefCouple

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

### fefPartialUniform

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

### fefPoint

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

### fefUniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

### frameSolve

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

### memberEndForces

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

### localLoad

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

### projectedLoad

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

### releasedFixedEnd

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

### releasedLocalStiffness

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

### fefThermal

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

### barForces

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

### trussSolve

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

### fefAxialPoint

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

### fefAxialUniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

### fefLinear

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

Not in this language: batch_kernel, fef_couple_batch, fef_point_batch, fef_uniform_batch

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
