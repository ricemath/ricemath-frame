# ricemath-frame for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

ricemath-frame analyses plane frames and plane trusses. From a Visual Basic program you can get member stiffness, fixed-end forces, section forces and deflections, and solve a whole model.
A Visual Basic program calls the assembly `RiceMath.Frame` of this project. That assembly calls the C library of this project. It needs no other package.
This page is for VB.NET with .NET 10 or newer. It does not cover VBA in Office. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md).

## Install

The package is not on NuGet. Build it from the source. You need the Rust toolchain and the .NET 10 SDK. Run these steps in the repository root:

1. Build the C library with Cargo:

```sh
cargo build --release -p ricemath-frame-capi
```

2. Add a project reference to the assembly in your own `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Frame.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_FRAME_LIB` to the full path of the C library file. The file is `target/release/libricemath_frame_capi.so` on Linux, `target/release/libricemath_frame_capi.dylib` on macOS, or `target/release/ricemath_frame_capi.dll` on Windows. Its platform and architecture must match your .NET runtime.

The loader looks for the library in this order: the file named by `RICEMATH_FRAME_LIB`, then the system search path. If none works, the error message names `RICEMATH_FRAME_LIB` and the expected file name.

## Example

A complete Visual Basic program, `Program.vb`. It needs the project reference from the Install section:

```vb
Imports RiceMath.Frame

Module Program
    Sub Main()
        Console.WriteLine(String.Join(", ", FrameApi.FefUniform(-2.0, 3.0)))
        Try
            FrameApi.FefUniform(1.0, -1.0)
        Catch ex As FrameException
            Console.WriteLine($"{ex.Kind}: {ex.Field}")
        End Try
    End Sub
End Module
```

Output:

```text
0, 3, 1.5, 0, 3, -1.5
InvalidInput: l
```

## Errors

A call that the C library rejects throws `FrameException`. Its `Kind` is an `ErrorKind`: `InvalidInput`, `Unstable`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. It also has `Field` (the name of the input that is wrong) and `Reason`. The optional values `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are `Nothing` when the library gives no value. Catch it with `Catch ex As FrameException`.

```vb
Try
    FrameApi.FefUniform(1.0, -1.0)
Catch ex As FrameException
    Console.WriteLine($"{ex.Kind} {ex.Field}: {ex.Reason}")
End Try
```

## Numbers with an uncertainty

Plain calls do not change. This section is for a reader who has measured inputs.

Many functions have a second form with the same name. Each real argument is a `Measured`: a value and a standard deviation. `Measured.Exact(x)` is a value with no standard deviation. The result is an array of `Uncertain`. Each `Uncertain` has `Value`, `StdDev` (the standard deviation of the result) and `Gradient`.

```vb
Dim r As Uncertain() = FrameApi.FefUniform(New Measured(-2.0, 0.1), Measured.Exact(3.0))
Console.WriteLine(String.Join(", ", r.Take(3)))

' l = 4 with a standard deviation of 2.5 can leave its range (l > 0): the result is complete, with a note.
Dim w As Uncertain() = FrameApi.FefUniform(Measured.Exact(3.0), New Measured(4.0, 2.5))
Console.WriteLine(w(2))
```

Output:

```text
0 +/- 0, 3 +/- 0.15000000000000002, 1.5 +/- 0.07500000000000001
-4 +/- 5 (warning: near_limit: l)
```

Read `3 +/- 0.15` as the value 3 with a standard deviation of 0.15. When the value plus or minus 2 standard deviations of an input leaves its range, the result is complete, and `Warnings` has a note such as `near_limit: l`. `ToString()` shows the note. An output that has no correct standard deviation is unavailable: `IsAvailable` tests it, and reading `Value`, `StdDev` or `Gradient` throws `FrameException` of kind `Unavailable`. A standard deviation that is negative, infinite or NaN throws `FrameException` of kind `BadStdDev`.

## Inputs and results

All methods are `Shared` methods of `FrameApi`. Use one consistent set of length and force units. Use radians for rotations, force per area for elastic moduli, area for cross sections, length to the fourth power for second moments, and force per length for distributed loads. Matrices are flat arrays in row-major order. A `Double` argument selects the double form. A `Single` argument selects the single form. A Visual Basic array converts to a span at the call.

## Functions

### ErrorKind

`Function ErrorKind(code As Integer) As ErrorKind`

Decode a C error code to an error enum. The input is an encoded C error; this is a diagnostic utility, not a fallible operation.

### ErrorKindName

`Function ErrorKindName(code As Integer) As String`

Return the static C name for an encoded C error.

### Version

`Function Version() As String`

Return the C library version as text.

### FrameLocalStiffness

`Function FrameLocalStiffness(e As Double, a As Double, i As Double, l As Double) As Double()`

`Function FrameLocalStiffness(e As Single, a As Single, i As Single, l As Single) As Single()`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Inputs:** `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units.
- **Result:** a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`).
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### FrameGlobalStiffness

`Function FrameGlobalStiffness(e As Double, a As Double, i As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double)) As Double()`

`Function FrameGlobalStiffness(e As Single, a As Single, i As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single)) As Single()`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Inputs:** `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### TrussGlobalStiffness

`Function TrussGlobalStiffness(e As Double, a As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double)) As Double()`

`Function TrussGlobalStiffness(e As Single, a As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single)) As Single()`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different.
- **Result:** a 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **It fails when:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### ReleasedLocalStiffness

`Function ReleasedLocalStiffness(e As Double, a As Double, i As Double, l As Double, release As Release) As Double()`

`Function ReleasedLocalStiffness(e As Single, a As Single, i As Single, l As Single, release As Release) As Single()`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Inputs:** `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`.
- **Result:** a 6 by 6 table in local axes. A hinged end carries no moment.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### ReleasedFixedEnd

`Function ReleasedFixedEnd(l As Double, fef As ReadOnlySpan(Of Double), release As Release) As Double()`

`Function ReleasedFixedEnd(l As Single, fef As ReadOnlySpan(Of Single), release As Release) As Single()`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Inputs:** `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`.
- **Result:** six end forces for the member with the hinge.
- **It fails when:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite.
- **Method:** It removes the moment of each hinged end by static condensation.

### LocalLoad

`Function LocalLoad(qx As Double, qy As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double)) As Double()`

`Function LocalLoad(qx As Single, qy As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single)) As Single()`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Inputs:** `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each length in local axes.
- **It fails when:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It rotates the load by the angle of the member.

### ProjectedLoad

`Function ProjectedLoad(qy As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double)) As Double()`

`Function ProjectedLoad(qy As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single)) As Single()`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Inputs:** `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each member length in local axes.
- **It fails when:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### FefUniform

`Function FefUniform(w As Double, l As Double) As Double()`

`Function FefUniform(w As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Inputs:** `w` is the load for each length (finite, force per length). `l` is the member length (more than 0).
- **Result:** six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It uses the closed formula for a beam with both ends held.

### FefPartialUniform

`Function FefPartialUniform(w As Double, a As Double, b As Double, l As Double) As Double()`

`Function FefPartialUniform(w As Single, a As Single, b As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Inputs:** `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### FefPoint

`Function FefPoint(p As Double, a As Double, l As Double) As Double()`

`Function FefPoint(p As Single, a As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Inputs:** `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the beam shape functions at the place of the force.

### FefCouple

`Function FefCouple(m As Double, a As Double, l As Double) As Double()`

`Function FefCouple(m As Single, a As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Inputs:** `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### FefLinear

`Function FefLinear(w1 As Double, w2 As Double, a As Double, b As Double, l As Double) As Double()`

`Function FefLinear(w1 As Single, w2 As Single, a As Single, b As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Inputs:** `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the straight-line load against the beam shape functions.

### FefAxialUniform

`Function FefAxialUniform(n As Double, l As Double) As Double()`

`Function FefAxialUniform(n As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Inputs:** `n` is the load for each length along the member (finite). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **It fails when:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It shares the total load `n·l` equally between the two ends.

### FefAxialPoint

`Function FefAxialPoint(p As Double, a As Double, l As Double) As Double()`

`Function FefAxialPoint(p As Single, a As Single, l As Single) As Single()`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Inputs:** `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It shares the force between the two ends in the ratio of the distances.

### FefThermal

`Function FefThermal(e As Double, a As Double, i As Double, alpha As Double, dt As Double, dtGrad As Double, depth As Double) As Double()`

`Function FefThermal(e As Single, a As Single, i As Single, alpha As Single, dt As Single, dtGrad As Single, depth As Single) As Single()`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0).
- **Result:** six end forces in local axes: an axial pair and a moment pair.
- **It fails when:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### SectionForces

`Function SectionForces(q As ReadOnlySpan(Of Double), w As Double, n As Double, l As Double, x As Double) As Double()`

`Function SectionForces(q As ReadOnlySpan(Of Single), w As Single, n As Single, l As Single, x As Single) As Single()`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Inputs:** `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** three numbers `[N, V, M]` at `x`.
- **It fails when:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### SectionDeflection

`Function SectionDeflection(d As ReadOnlySpan(Of Double), e As Double, i As Double, w As Double, l As Double, x As Double) As Double()`

`Function SectionDeflection(d As ReadOnlySpan(Of Single), e As Single, i As Single, w As Single, l As Single, x As Single) As Single()`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Inputs:** `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** two numbers `[u, v]`: the movement along the member and across it at `x`.
- **It fails when:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.


### SectionForcesPoint

`Function SectionForcesPoint(q As ReadOnlySpan(Of Double), p As Double, a As Double, l As Double, x As Double) As Double()`

`Function SectionForcesPoint(q As ReadOnlySpan(Of Single), p As Single, a As Single, l As Single, x As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionForcesLinear

`Function SectionForcesLinear(q As ReadOnlySpan(Of Double), w1 As Double, w2 As Double, a As Double, b As Double, l As Double, x As Double) As Double()`

`Function SectionForcesLinear(q As ReadOnlySpan(Of Single), w1 As Single, w2 As Single, a As Single, b As Single, l As Single, x As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionForcesCouple

`Function SectionForcesCouple(q As ReadOnlySpan(Of Double), m As Double, a As Double, l As Double, x As Double) As Double()`

`Function SectionForcesCouple(q As ReadOnlySpan(Of Single), m As Single, a As Single, l As Single, x As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionDeflectionPoint

`Function SectionDeflectionPoint(d As ReadOnlySpan(Of Double), e As Double, i As Double, p As Double, a As Double, l As Double, x As Double) As Double()`

`Function SectionDeflectionPoint(d As ReadOnlySpan(Of Single), e As Single, i As Single, p As Single, a As Single, l As Single, x As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionDeflectionCouple

`Function SectionDeflectionCouple(d As ReadOnlySpan(Of Double), e As Double, i As Double, m As Double, a As Double, l As Double, x As Double) As Double()`

`Function SectionDeflectionCouple(d As ReadOnlySpan(Of Single), e As Single, i As Single, m As Single, a As Single, l As Single, x As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionDeflectionLinear

`Function SectionDeflectionLinear(d As ReadOnlySpan(Of Double), e As Double, i As Double, load As ReadOnlySpan(Of Double), l As Double, x As Double) As Double()`

`Function SectionDeflectionLinear(d As ReadOnlySpan(Of Single), e As Single, i As Single, load As ReadOnlySpan(Of Single), l As Single, x As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### LdltSolve

`Sub LdltSolve(a As Span(Of Double), b As Span(Of Double))`

`Sub LdltSolve(a As Span(Of Single), b As Span(Of Single))`

Solve the symmetric positive definite system A x = b. Supply a flat n by n matrix in a (aLen entries) and n right-hand-side entries in b. Only the lower triangle is read. The method factors a in place and replaces b with x. The units of x are those of b divided by those of a.

### Frame3dRotation

`Function Frame3dRotation(start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double), up As ReadOnlySpan(Of Double)) As Double()`

`Function Frame3dRotation(start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single), up As ReadOnlySpan(Of Single)) As Single()`

Give three length-three vectors: start and end positions in length units, and an up direction. Up must not be parallel to the member. Return a flat 3 by 3 rotation matrix with the local axes as rows. Rotation entries are dimensionless.

### Frame3dLocalStiffness

`Function Frame3dLocalStiffness(e As Double, g As Double, area As Double, iy As Double, iz As Double, j As Double, l As Double) As Double()`

`Function Frame3dLocalStiffness(e As Single, g As Single, area As Single, iy As Single, iz As Single, j As Single, l As Single) As Single()`

Give elastic moduli e and g (force per area), area (length squared), iy, iz and torsion constant j (length to the fourth power), and length l. Return the flat 12 by 12 local stiffness matrix. Each node has x, y, z translations followed by x, y, z rotations.

### Frame3dGlobalStiffness

`Function Frame3dGlobalStiffness(e As Double, g As Double, area As Double, iy As Double, iz As Double, j As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double), up As ReadOnlySpan(Of Double)) As Double()`

`Function Frame3dGlobalStiffness(e As Single, g As Single, area As Single, iy As Single, iz As Single, j As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single), up As ReadOnlySpan(Of Single)) As Single()`

Give e, g, area, iy, iz and j as for frame3dLocalStiffness, plus start, end and up vectors as for frame3dRotation. Return the flat 12 by 12 stiffness matrix in global axes.

### Frame3dAmplifyPDeltaAf

`Function Frame3dAmplifyPDeltaAf(firstOrder As Double, p As Double, pCr As Double) As Double`

`Function Frame3dAmplifyPDeltaAf(firstOrder As Single, p As Single, pCr As Single) As Single`

Give a first-order result, compressive force p and critical force pCr in the same force units. Return firstOrder divided by (1 - p/pCr), in the units of firstOrder. The force p must be below pCr.

### Frame3dCombine

`Function Frame3dCombine(cases As ReadOnlySpan(Of Double), factors As ReadOnlySpan(Of Double), length As Integer) As Double()`

`Function Frame3dCombine(cases As ReadOnlySpan(Of Single), factors As ReadOnlySpan(Of Single), length As Integer) As Single()`

Give count load cases, each with len values, flattened in cases, and count dimensionless factors. Write len values to out: the sum of each case times its factor. Each output keeps the units of its case values.

### InclinedRotation

`Function InclinedRotation(cos As Double, sin As Double) As Double()`

`Function InclinedRotation(cos As Single, sin As Single) As Single()`

Give dimensionless direction cosine cos and sine sin. Return a flat 3 by 3 node rotation matrix, acting on x, y and rotation. The direction must have unit length.

### InclinedRestrain

`Sub InclinedRestrain(k As Span(Of Double), f As Span(Of Double), node As Integer, cos As Double, sin As Double)`

`Sub InclinedRestrain(k As Span(Of Single), f As Span(Of Single), node As Integer, cos As Single, sin As Single)`

Give the flat dense stiffness matrix k (kLen entries), n load entries f, zero-based node, and direction cosine and sine. Rotate that node into the inclined axes and restrain local y. Update k and f in place. Matrix and load units are unchanged.

### InclinedRestore

`Sub InclinedRestore(v As Span(Of Double), node As Integer, cos As Double, sin As Double)`

`Sub InclinedRestore(v As Span(Of Single), node As Integer, cos As Single, sin As Single)`

Give n displacement values v in inclined axes, the zero-based node, and direction cosine and sine. Rotate the node values back to global axes in place. Translations keep length units and rotation keeps radians.

### HalfBandwidth

`Function HalfBandwidth(a As ReadOnlySpan(Of Double), n As Integer) As Integer`

`Function HalfBandwidth(a As ReadOnlySpan(Of Single), n As Integer) As Integer`

Give a flat n by n dense matrix a, with aLen entries. Return the greatest distance from the diagonal of a nonzero lower-triangle entry. The result is a count.

### BandFromDense

`Sub BandFromDense(a As ReadOnlySpan(Of Double), n As Integer, bw As Integer, band As Span(Of Double))`

`Sub BandFromDense(a As ReadOnlySpan(Of Single), n As Integer, bw As Integer, band As Span(Of Single))`

Give a flat n by n dense matrix a (aLen entries) and half-bandwidth bw. Write its lower band to band, whose bandLen must be at least n times (bw + 1). In each row the diagonal comes first, then the entries moving left. Values keep the units of a.

### BandLdltSolve

`Sub BandLdltSolve(band As Span(Of Double), bw As Integer, b As Span(Of Double))`

`Sub BandLdltSolve(band As Span(Of Single), bw As Integer, b As Span(Of Single))`

Give lower-band storage band (bandLen entries), half-bandwidth bw, and n right-hand-side entries b. Factor band and replace b with the solution. Storage has n rows of bw + 1 entries, with the diagonal first. Solution units are those of b divided by those of the stiffness.

### WorkLen

`Function WorkLen(n As Integer) As Integer`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Inputs:** `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type.
- **Result:** the number `n * (n + 1)`.
- **It fails when:** it does not return an error. A very large `n` makes the number too big for the type.
- **Method:** It multiplies `n` by `n + 1`.

### FrameLocalGeometricStiffness

`Function FrameLocalGeometricStiffness(n As Double, l As Double) As Double()`

`Function FrameLocalGeometricStiffness(n As Single, l As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### FrameGlobalGeometricStiffness

`Function FrameGlobalGeometricStiffness(n As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double)) As Double()`

`Function FrameGlobalGeometricStiffness(n As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single)) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### TimoshenkoLocalStiffness

`Function TimoshenkoLocalStiffness(e As Double, g As Double, a As Double, aShear As Double, i As Double, l As Double) As Double()`

`Function TimoshenkoLocalStiffness(e As Single, g As Single, a As Single, aShear As Single, i As Single, l As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### TimoshenkoGlobalStiffness

`Function TimoshenkoGlobalStiffness(e As Double, g As Double, a As Double, aShear As Double, i As Double, start As ReadOnlySpan(Of Double), end As ReadOnlySpan(Of Double)) As Double()`

`Function TimoshenkoGlobalStiffness(e As Single, g As Single, a As Single, aShear As Single, i As Single, start As ReadOnlySpan(Of Single), end As ReadOnlySpan(Of Single)) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SpringLocalStiffness

`Function SpringLocalStiffness(e As Double, a As Double, i As Double, l As Double, k1 As Double, k2 As Double) As Double()`

`Function SpringLocalStiffness(e As Single, a As Single, i As Single, l As Single, k1 As Single, k2 As Single) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SpringFixedEnd

`Function SpringFixedEnd(e As Double, i As Double, l As Double, k1 As Double, k2 As Double, fef As ReadOnlySpan(Of Double)) As Double()`

`Function SpringFixedEnd(e As Single, i As Single, l As Single, k1 As Single, k2 As Single, fef As ReadOnlySpan(Of Single)) As Single()`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### CheckSlices

`Function CheckSlices(n As Integer, work As Integer, disp As Integer, react As Integer) As Integer`

Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.

### CheckSlicesF32

`Function CheckSlicesF32(n As Integer, work As Integer, disp As Integer, react As Integer) As Integer`

Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.

### TrussCheck

`Sub TrussCheck(model As TrussModel)`

`Sub TrussCheck(model As TrussModelF32)`

Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.

### FrameCheck

`Sub FrameCheck(model As FrameModel)`

`Sub FrameCheck(model As FrameModelF32)`

Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.

### TrussSolve

`Sub TrussSolve(model As TrussModel, work As Span(Of Double), disp As Span(Of Double), react As Span(Of Double))`

`Sub TrussSolve(model As TrussModelF32, work As Span(Of Single), disp As Span(Of Single), react As Span(Of Single))`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Inputs:** `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units.
- **Result:** `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### BarForces

`Sub BarForces(model As TrussModel, disp As ReadOnlySpan(Of Double), result As Span(Of Double))`

`Sub BarForces(model As TrussModelF32, disp As ReadOnlySpan(Of Single), result As Span(Of Single))`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Inputs:** `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar.
- **Result:** `out` holds the axial force of each bar. A pull is positive.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable.
- **Method:** It multiplies the stiffness of each bar by the change of its length.

### FrameSolve

`Sub FrameSolve(model As FrameModel, work As Span(Of Double), disp As Span(Of Double), react As Span(Of Double))`

`Sub FrameSolve(model As FrameModelF32, work As Span(Of Single), disp As Span(Of Single), react As Span(Of Single))`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Inputs:** `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### MemberEndForces

`Sub MemberEndForces(model As FrameModel, disp As ReadOnlySpan(Of Double), result As Span(Of Double))`

`Sub MemberEndForces(model As FrameModelF32, disp As ReadOnlySpan(Of Single), result As Span(Of Single))`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Inputs:** `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member.
- **Result:** each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### FrameSolveWithAxial

`Sub FrameSolveWithAxial(model As FrameModel, axial As ReadOnlySpan(Of Double), work As Span(Of Double), disp As Span(Of Double), react As Span(Of Double))`

`Sub FrameSolveWithAxial(model As FrameModelF32, axial As ReadOnlySpan(Of Single), work As Span(Of Single), disp As Span(Of Single), react As Span(Of Single))`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### FrameSolvePrescribed

`Sub FrameSolvePrescribed(model As FrameModel, prescribed As ReadOnlySpan(Of Double), work As Span(Of Double), disp As Span(Of Double), react As Span(Of Double))`

`Sub FrameSolvePrescribed(model As FrameModelF32, prescribed As ReadOnlySpan(Of Single), work As Span(Of Single), disp As Span(Of Single), react As Span(Of Single))`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### TrussSolveImposed

`Sub TrussSolveImposed(model As TrussModel, strain As ReadOnlySpan(Of Double), prescribed As ReadOnlySpan(Of Double), work As Span(Of Double), disp As Span(Of Double), react As Span(Of Double))`

`Sub TrussSolveImposed(model As TrussModelF32, strain As ReadOnlySpan(Of Single), prescribed As ReadOnlySpan(Of Single), work As Span(Of Single), disp As Span(Of Single), react As Span(Of Single))`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### BarForcesImposed

`Sub BarForcesImposed(model As TrussModel, strain As ReadOnlySpan(Of Double), disp As ReadOnlySpan(Of Double), result As Span(Of Double))`

`Sub BarForcesImposed(model As TrussModelF32, strain As ReadOnlySpan(Of Single), disp As ReadOnlySpan(Of Single), result As Span(Of Single))`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### FrameSolvePDelta

`Sub FrameSolvePDelta(model As FrameModel, maxIter As Integer, tol As Double, axial As Span(Of Double), work As Span(Of Double), disp As Span(Of Double), react As Span(Of Double), iterations As out int)`

`Sub FrameSolvePDelta(model As FrameModelF32, maxIter As Integer, tol As Single, axial As Span(Of Single), work As Span(Of Single), disp As Span(Of Single), react As Span(Of Single), iterations As out int)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

Not in this language: batch_kernel, fef_couple_batch, fef_point_batch, fef_uniform_batch

These Rust helpers have no C entry in this library.

## Release notes

### 0.2.0

First release for C# and .NET: all C functions, both precisions, model records and detailed errors.

More: <https://github.com/ricemath/ricemath-frame/tree/main/csharp>

## F#

```fsharp
open RiceMath.Frame

let forces = FrameApi.FefUniform(-2.0, 3.0)
printfn "%A" forces
```

## Visual Basic

```vb
Imports RiceMath.Frame

Module Example
    Sub Main()
        Console.WriteLine(String.Join(", ", FrameApi.FefUniform(-2.0, 3.0)))
    End Sub
End Module
```

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
