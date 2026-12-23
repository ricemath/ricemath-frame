# ricemath-frame for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

This library tells you how beams and bars move and what forces they carry.
It returns displacements, support reactions and member forces.
It calculates mechanics. A qualified person must check each structural use.
It does not decide whether a design is safe.

Use Java 22 or later. The package has no third-party dependency.

## Maven and Gradle

The jar on Maven Central holds the C library for each platform, so you install no library.

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-frame</artifactId>
  <version>0.2.0</version>
</dependency>
```

```groovy
implementation 'com.ricemath:ricemath-frame:0.2.0'
```

Platforms in the jar (`native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64,
macos-aarch64 and windows-x86_64. On another platform the loader error names the platform and the
property `ricemath.frame.lib`. The loader writes the library to a private temporary folder and removes it
when the JVM exits.

## Install

Download the [Java sources](https://github.com/ricemath/ricemath-frame/tree/main/java)
and a matching C shared library, or build the C library with Cargo:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-frame-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/frame/*.java
jar --create --file target/ricemath-frame.jar -C target/java com/ricemath/frame
```

Add the jar to your class path. The native file is `libricemath_frame_capi.so` on Linux,
`libricemath_frame_capi.dylib` on macOS, or `ricemath_frame_capi.dll` on Windows.
Its platform and architecture must match your JVM.
The loader tries `-Dricemath.frame.lib=/absolute/path/to/the/file`, then
`RICEMATH_FRAME_LIB`, then a jar resource, then the system library path.
Jar resources may be at the jar root or at
`com/ricemath/frame/native/<platform>-<architecture>/<filename>`.
The platform is the lowercase `os.name` with non-alphanumeric characters removed;
the architecture is `os.arch` (for example `linux-amd64`).
The loader extracts a resource to a temporary file and marks it for deletion when the JVM exits.
If all attempts fail, the error names the property and expected file.
Always run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.frame.Frame;
import com.ricemath.frame.FrameException;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        System.out.println(Arrays.toString(Frame.fefUniform(-2.0, 3.0)));
        try {
            Frame.fefUniform(1.0, -1.0);
        } catch (FrameException error) {
            System.out.println(error.kind + ": " + error.field);
        }
    }
}
```

```sh
javac --release 22 -cp target/ricemath-frame.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/ricemath-frame.jar:. -Dricemath.frame.lib="$PWD/target/release/libricemath_frame_capi.so" Example
```

Output:

```text
[0.0, 3.0, 1.5, 0.0, 3.0, -1.5]
INVALID_INPUT: l
```

## Errors

`FrameException` is unchecked. Its `kind` is an enum: `INVALID_INPUT`, `UNSTABLE`,
`NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
Its message includes the kind, field and reason. Its public fields copy the C detail:
`code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field`, `reason`.
`set` uses bits 1, 2, 4, 8 and 16 for the five optional numeric fields in that order.
Unsigned integer fields keep the C bits; use `Long.toUnsignedString` to display them.
A bad Java array length fails with `IllegalArgumentException` before a C call.
Null Java objects fail with `NullPointerException` before a C call.
A missing library raises `UnsatisfiedLinkError` (possibly wrapped by class initialization).
No status number is returned by a fallible method.

## Inputs and results

All methods are static on `Frame`. Use one consistent set of length and force units.
Use radians for rotations, force per area for elastic moduli, area for cross sections,
length to the fourth power for second moments, and force per length for distributed loads.
Use the same temperature unit for thermal coefficients and temperature changes.
Matrices are flat arrays in row-major order. Nodes are flat `[x, y, x, y, ...]` arrays.
The local x axis runs from start to end; local y is turned by +90 degrees.
Global x points right, y points up. Positive moments turn counterclockwise.
End forces are `[N1, V1, M1, N2, V2, M2]`, acting on the member.

Each C model struct is an immutable Java record on `Frame`: `Bar`, `Member`, `Support`,
`NodalLoad`, `MemberLoad`, `Truss`, `FrameModel`, and matching records ending in `F32`.
The single-precision frame model is `FrameF32`.
Record array components remain caller-owned. Supports use three integer fix flags and
three spring stiffnesses. Nodal loads use three force components; the third is a moment.
Trusses ignore the rotation component. Release codes are 0 neither, 1 start, 2 end, 3 both.
Model array counts come from array lengths. Node indices start at zero.

Fixed-size C outputs are returned as Java arrays. A scalar C output is returned as a scalar.
For a solve, supply work, displacement and reaction arrays and their lengths.
Use `workLen(n)` for work space, where `n` is the total degree count.
Trusses have two degrees per node; frames have three.
Other slice methods keep the C argument order and explicit lengths in counts of values.
`memberEndForces` has `outLen` member rows and needs `6 * outLen` values.
Mutable slice methods return `void` and write Java arrays on success only.
Input and output arrays are copied through a confined arena for each call.
No native model or array memory survives a call. A call does not retain a Java array.
Independent calls may run from multiple threads. Do not change the same array during a call.

The header has no callback parameter, so no callback interface is required.
Every header function is available. The C functions `rm_frame_check_slices` and
`rm_frame_check_slices_f32` take only counts, so their signatures cannot form distinct
Java overloads. Their Java names are `checkSlices` and `checkSlicesF32`.
Use `double` arguments (for example `3.0`) for f64 and `float` arguments (`3.0f`) for f32.
Java can select the float overload for integer literals.

## Functions

### errorKind

`FrameException.Kind errorKind(int code)`

Decode a C error code to an error enum. The input is an encoded C error; this is a diagnostic utility, not a fallible operation.

### errorKindName

`String errorKindName(int code)`

Return the static C name for an encoded C error.

### version

`String version()`

Return the C library version as text.

### frameLocalStiffness

`frameLocalStiffness(double e, double a, double i, double l)` → `double[]`

`frameLocalStiffness(float e, float a, float i, float l)` → `float[]`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Inputs:** `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units.
- **Result:** a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`).
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### frameGlobalStiffness

`frameGlobalStiffness(double e, double a, double i, double[] start, double[] end)` → `double[]`

`frameGlobalStiffness(float e, float a, float i, float[] start, float[] end)` → `float[]`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Inputs:** `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### trussGlobalStiffness

`trussGlobalStiffness(double e, double a, double[] start, double[] end)` → `double[]`

`trussGlobalStiffness(float e, float a, float[] start, float[] end)` → `float[]`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different.
- **Result:** a 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **It fails when:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### releasedLocalStiffness

`releasedLocalStiffness(double e, double a, double i, double l, int release)` → `double[]`

`releasedLocalStiffness(float e, float a, float i, float l, int release)` → `float[]`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Inputs:** `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`.
- **Result:** a 6 by 6 table in local axes. A hinged end carries no moment.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### releasedFixedEnd

`releasedFixedEnd(double l, double[] fef, int release)` → `double[]`

`releasedFixedEnd(float l, float[] fef, int release)` → `float[]`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Inputs:** `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`.
- **Result:** six end forces for the member with the hinge.
- **It fails when:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite.
- **Method:** It removes the moment of each hinged end by static condensation.

### localLoad

`localLoad(double qx, double qy, double[] start, double[] end)` → `double[]`

`localLoad(float qx, float qy, float[] start, float[] end)` → `float[]`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Inputs:** `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each length in local axes.
- **It fails when:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It rotates the load by the angle of the member.

### projectedLoad

`projectedLoad(double qy, double[] start, double[] end)` → `double[]`

`projectedLoad(float qy, float[] start, float[] end)` → `float[]`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Inputs:** `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each member length in local axes.
- **It fails when:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### fefUniform

`fefUniform(double w, double l)` → `double[]`

`fefUniform(float w, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Inputs:** `w` is the load for each length (finite, force per length). `l` is the member length (more than 0).
- **Result:** six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It uses the closed formula for a beam with both ends held.

### fefPartialUniform

`fefPartialUniform(double w, double a, double b, double l)` → `double[]`

`fefPartialUniform(float w, float a, float b, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Inputs:** `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### fefPoint

`fefPoint(double p, double a, double l)` → `double[]`

`fefPoint(float p, float a, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Inputs:** `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the beam shape functions at the place of the force.

### fefCouple

`fefCouple(double m, double a, double l)` → `double[]`

`fefCouple(float m, float a, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Inputs:** `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### fefLinear

`fefLinear(double w1, double w2, double a, double b, double l)` → `double[]`

`fefLinear(float w1, float w2, float a, float b, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Inputs:** `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the straight-line load against the beam shape functions.

### fefAxialUniform

`fefAxialUniform(double n, double l)` → `double[]`

`fefAxialUniform(float n, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Inputs:** `n` is the load for each length along the member (finite). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **It fails when:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It shares the total load `n·l` equally between the two ends.

### fefAxialPoint

`fefAxialPoint(double p, double a, double l)` → `double[]`

`fefAxialPoint(float p, float a, float l)` → `float[]`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Inputs:** `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It shares the force between the two ends in the ratio of the distances.

### fefThermal

`fefThermal(double e, double a, double i, double alpha, double dt, double dtGrad, double depth)` → `double[]`

`fefThermal(float e, float a, float i, float alpha, float dt, float dtGrad, float depth)` → `float[]`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0).
- **Result:** six end forces in local axes: an axial pair and a moment pair.
- **It fails when:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### sectionForces

`sectionForces(double[] q, double w, double n, double l, double x)` → `double[]`

`sectionForces(float[] q, float w, float n, float l, float x)` → `float[]`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Inputs:** `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** three numbers `[N, V, M]` at `x`.
- **It fails when:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### sectionDeflection

`sectionDeflection(double[] d, double e, double i, double w, double l, double x)` → `double[]`

`sectionDeflection(float[] d, float e, float i, float w, float l, float x)` → `float[]`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Inputs:** `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** two numbers `[u, v]`: the movement along the member and across it at `x`.
- **It fails when:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### sectionForcesPoint

`sectionForcesPoint(double[] q, double p, double a, double l, double x)` → `double[]`

`sectionForcesPoint(float[] q, float p, float a, float l, float x)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### sectionForcesLinear

`sectionForcesLinear(double[] q, double w1, double w2, double a, double b, double l, double x)` → `double[]`

`sectionForcesLinear(float[] q, float w1, float w2, float a, float b, float l, float x)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### sectionForcesCouple

`sectionForcesCouple(double[] q, double m, double a, double l, double x)` → `double[]`

`sectionForcesCouple(float[] q, float m, float a, float l, float x)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### sectionDeflectionPoint

`sectionDeflectionPoint(double[] d, double e, double i, double p, double a, double l, double x)` → `double[]`

`sectionDeflectionPoint(float[] d, float e, float i, float p, float a, float l, float x)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### sectionDeflectionCouple

`sectionDeflectionCouple(double[] d, double e, double i, double m, double a, double l, double x)` → `double[]`

`sectionDeflectionCouple(float[] d, float e, float i, float m, float a, float l, float x)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### sectionDeflectionLinear

`sectionDeflectionLinear(double[] d, double e, double i, double[] load, double l, double x)` → `double[]`

`sectionDeflectionLinear(float[] d, float e, float i, float[] load, float l, float x)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### ldltSolve

`ldltSolve(double[] a, long aLen, double[] b, long n)` → `void`

`ldltSolve(float[] a, long aLen, float[] b, long n)` → `void`

Solve the symmetric positive definite system A x = b. Supply a flat n by n matrix in a (aLen entries) and n right-hand-side entries in b. Only the lower triangle is read. The method factors a in place and replaces b with x. The units of x are those of b divided by those of a.

### frame3dRotation

`frame3dRotation(double[] start, double[] end, double[] up)` → `double[]`

`frame3dRotation(float[] start, float[] end, float[] up)` → `float[]`

Give three length-three vectors: start and end positions in length units, and an up direction. Up must not be parallel to the member. Return a flat 3 by 3 rotation matrix with the local axes as rows. Rotation entries are dimensionless.

### frame3dLocalStiffness

`frame3dLocalStiffness(double e, double g, double area, double iy, double iz, double j, double l)` → `double[]`

`frame3dLocalStiffness(float e, float g, float area, float iy, float iz, float j, float l)` → `float[]`

Give elastic moduli e and g (force per area), area (length squared), iy, iz and torsion constant j (length to the fourth power), and length l. Return the flat 12 by 12 local stiffness matrix. Each node has x, y, z translations followed by x, y, z rotations.

### frame3dGlobalStiffness

`frame3dGlobalStiffness(double e, double g, double area, double iy, double iz, double j, double[] start, double[] end, double[] up)` → `double[]`

`frame3dGlobalStiffness(float e, float g, float area, float iy, float iz, float j, float[] start, float[] end, float[] up)` → `float[]`

Give e, g, area, iy, iz and j as for frame3dLocalStiffness, plus start, end and up vectors as for frame3dRotation. Return the flat 12 by 12 stiffness matrix in global axes.

### frame3dAmplifyPDeltaAf

`frame3dAmplifyPDeltaAf(double firstOrder, double p, double pCr)` → `double`

`frame3dAmplifyPDeltaAf(float firstOrder, float p, float pCr)` → `float`

Give a first-order result, compressive force p and critical force pCr in the same force units. Return firstOrder divided by (1 - p/pCr), in the units of firstOrder. The force p must be below pCr.

### frame3dCombine

`frame3dCombine(double[] cases, double[] factors, long count, long len, double[] out)` → `void`

`frame3dCombine(float[] cases, float[] factors, long count, long len, float[] out)` → `void`

Give count load cases, each with len values, flattened in cases, and count dimensionless factors. Write len values to out: the sum of each case times its factor. Each output keeps the units of its case values.

### inclinedRotation

`inclinedRotation(double cos, double sin)` → `double[]`

`inclinedRotation(float cos, float sin)` → `float[]`

Give dimensionless direction cosine cos and sine sin. Return a flat 3 by 3 node rotation matrix, acting on x, y and rotation. The direction must have unit length.

### inclinedRestrain

`inclinedRestrain(double[] k, long kLen, double[] f, long n, long node, double cos, double sin)` → `void`

`inclinedRestrain(float[] k, long kLen, float[] f, long n, long node, float cos, float sin)` → `void`

Give the flat dense stiffness matrix k (kLen entries), n load entries f, zero-based node, and direction cosine and sine. Rotate that node into the inclined axes and restrain local y. Update k and f in place. Matrix and load units are unchanged.

### inclinedRestore

`inclinedRestore(double[] v, long n, long node, double cos, double sin)` → `void`

`inclinedRestore(float[] v, long n, long node, float cos, float sin)` → `void`

Give n displacement values v in inclined axes, the zero-based node, and direction cosine and sine. Rotate the node values back to global axes in place. Translations keep length units and rotation keeps radians.

### halfBandwidth

`halfBandwidth(double[] a, long aLen, long n)` → `long`

`halfBandwidth(float[] a, long aLen, long n)` → `long`

Give a flat n by n dense matrix a, with aLen entries. Return the greatest distance from the diagonal of a nonzero lower-triangle entry. The result is a count.

### bandFromDense

`bandFromDense(double[] a, long aLen, long n, long bw, double[] band, long bandLen)` → `void`

`bandFromDense(float[] a, long aLen, long n, long bw, float[] band, long bandLen)` → `void`

Give a flat n by n dense matrix a (aLen entries) and half-bandwidth bw. Write its lower band to band, whose bandLen must be at least n times (bw + 1). In each row the diagonal comes first, then the entries moving left. Values keep the units of a.

### bandLdltSolve

`bandLdltSolve(double[] band, long bandLen, long bw, double[] b, long n)` → `void`

`bandLdltSolve(float[] band, long bandLen, long bw, float[] b, long n)` → `void`

Give lower-band storage band (bandLen entries), half-bandwidth bw, and n right-hand-side entries b. Factor band and replace b with the solution. Storage has n rows of bw + 1 entries, with the diagonal first. Solution units are those of b divided by those of the stiffness.

### workLen

`workLen(long n)` → `long`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Inputs:** `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type.
- **Result:** the number `n * (n + 1)`.
- **It fails when:** it does not return an error. A very large `n` makes the number too big for the type.
- **Method:** It multiplies `n` by `n + 1`.

### frameLocalGeometricStiffness

`frameLocalGeometricStiffness(double n, double l)` → `double[]`

`frameLocalGeometricStiffness(float n, float l)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### frameGlobalGeometricStiffness

`frameGlobalGeometricStiffness(double n, double[] start, double[] end)` → `double[]`

`frameGlobalGeometricStiffness(float n, float[] start, float[] end)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### timoshenkoLocalStiffness

`timoshenkoLocalStiffness(double e, double g, double a, double aShear, double i, double l)` → `double[]`

`timoshenkoLocalStiffness(float e, float g, float a, float aShear, float i, float l)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### timoshenkoGlobalStiffness

`timoshenkoGlobalStiffness(double e, double g, double a, double aShear, double i, double[] start, double[] end)` → `double[]`

`timoshenkoGlobalStiffness(float e, float g, float a, float aShear, float i, float[] start, float[] end)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### springLocalStiffness

`springLocalStiffness(double e, double a, double i, double l, double k1, double k2)` → `double[]`

`springLocalStiffness(float e, float a, float i, float l, float k1, float k2)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### springFixedEnd

`springFixedEnd(double e, double i, double l, double k1, double k2, double[] fef)` → `double[]`

`springFixedEnd(float e, float i, float l, float k1, float k2, float[] fef)` → `float[]`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### checkSlices

`checkSlices(long n, long work, long disp, long react)` → `long`

Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.

### checkSlicesF32

`checkSlicesF32(long n, long work, long disp, long react)` → `long`

Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.

### trussCheck

`trussCheck(Truss model)` → `void`

`trussCheck(TrussF32 model)` → `void`

Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.

### frameCheck

`frameCheck(FrameModel model)` → `void`

`frameCheck(FrameF32 model)` → `void`

Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.

### trussSolve

`trussSolve(Truss model, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen)` → `void`

`trussSolve(TrussF32 model, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen)` → `void`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Inputs:** `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units.
- **Result:** `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### barForces

`barForces(Truss model, double[] disp, long dispLen, double[] out, long outLen)` → `void`

`barForces(TrussF32 model, float[] disp, long dispLen, float[] out, long outLen)` → `void`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Inputs:** `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar.
- **Result:** `out` holds the axial force of each bar. A pull is positive.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable.
- **Method:** It multiplies the stiffness of each bar by the change of its length.

### frameSolve

`frameSolve(FrameModel model, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen)` → `void`

`frameSolve(FrameF32 model, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen)` → `void`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Inputs:** `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### memberEndForces

`memberEndForces(FrameModel model, double[] disp, long dispLen, double[] out, long outLen)` → `void`

`memberEndForces(FrameF32 model, float[] disp, long dispLen, float[] out, long outLen)` → `void`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Inputs:** `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member.
- **Result:** each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### frameSolveWithAxial

`frameSolveWithAxial(FrameModel model, double[] axial, long axialLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen)` → `void`

`frameSolveWithAxial(FrameF32 model, float[] axial, long axialLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen)` → `void`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### frameSolvePrescribed

`frameSolvePrescribed(FrameModel model, double[] prescribed, long prescribedLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen)` → `void`

`frameSolvePrescribed(FrameF32 model, float[] prescribed, long prescribedLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen)` → `void`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### trussSolveImposed

`trussSolveImposed(Truss model, double[] strain, long strainLen, double[] prescribed, long prescribedLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen)` → `void`

`trussSolveImposed(TrussF32 model, float[] strain, long strainLen, float[] prescribed, long prescribedLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen)` → `void`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### barForcesImposed

`barForcesImposed(Truss model, double[] strain, long strainLen, double[] disp, long dispLen, double[] out, long outLen)` → `void`

`barForcesImposed(TrussF32 model, float[] strain, long strainLen, float[] disp, long dispLen, float[] out, long outLen)` → `void`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### frameSolvePDelta

`frameSolvePDelta(FrameModel model, long maxIter, double tol, double[] axial, long axialLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen, long[] iterations)` → `void`

`frameSolvePDelta(FrameF32 model, long maxIter, float tol, float[] axial, long axialLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen, long[] iterations)` → `void`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

Not in this language: batch_kernel, fef_couple_batch, fef_point_batch, fef_uniform_batch

These Rust helpers have no C entry in this library.

## Numbers with an uncertainty

Plain calls do not change. This section is for a reader who has measured inputs.

Each method that the C header `ricemath_frame_uncertain.h` lists has an overload with the same name. All its arguments are `Measured` (a value and a standard deviation), one for each real input, in the order of the plain method. `Measured.exact(x)` is an input without uncertainty. The result is one `Uncertain` for each output: `value()` has the bits of the plain result, `stdDev()` is the standard deviation and `gradient()` has the partial derivatives.

| Plain call | Uncertain call |
|---|---|
| `double[] r = Frame.fefUniform(-10.0, 4.0);` | `Uncertain[] r = Frame.fefUniform(new Measured(-10.0, 0.5), Measured.exact(4.0));` |

The method with the ending `Propagate` takes arrays and a correlation matrix (row-major, `null` for independent inputs), for linked inputs:

```java
double[] corr = {1.0, 0.5, 0.5, 1.0};
Uncertain[] r = Frame.fefUniformPropagate(new double[] {-10.0, 4.0}, new double[] {0.5, 0.1}, corr);
double sd = r[1].stdDev();
```

When the nominal value plus or minus 2 standard deviations of an input leaves its range, the result is complete. `warnings()` names the input (for example `near_limit: l`), `toString()` shows it and the library writes one `System.Logger` warning. An output that has no correct standard deviation is unavailable: `isAvailable()` tests it, and reading it throws `FrameException` with the reason. A standard deviation that is negative, infinite or NaN throws `FrameException` of kind `BAD_STD_DEV`. The new kinds are `BAD_STD_DEV`, `BAD_CORRELATION` and `UNAVAILABLE`.

## Release notes

### Unreleased

`Measured`, `Uncertain` and the overloads for numbers with an uncertainty. Plain calls do not change.

### 0.2.0

Java 22 bindings for all C functions, both precisions, model records, and detailed errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
