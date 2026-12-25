# ricemath-frame for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

ricemath-frame analyses plane frames and plane trusses. From .NET code you can get member stiffness, fixed-end forces, section forces and deflections, and solve a whole model. The assembly `RiceMath.Frame` calls the C library of this project. It needs no other package.

## Install

The package is not on NuGet yet. Until then, build it from the source. You need the Rust toolchain and the .NET 10 SDK. Run these steps in the repository root:

1. Build the C library with Cargo:

```sh
cargo build --release -p ricemath-frame-capi
```

2. Build the assembly:

```sh
dotnet build csharp/src/RiceMath.Frame.csproj -c Release
```

3. Add a reference to the project from your own project:

```sh
dotnet add reference csharp/src/RiceMath.Frame.csproj
```

4. Set the environment variable `RICEMATH_FRAME_LIB` to the full path of the C library file. The file is `target/release/libricemath_frame_capi.so` on Linux, `target/release/libricemath_frame_capi.dylib` on macOS, or `target/release/ricemath_frame_capi.dll` on Windows. Its platform and architecture must match your .NET runtime.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Frame
```

The package will have the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built, so on win-arm64 set `RICEMATH_FRAME_LIB` to a library that you build yourself.

The loader looks for the library in this order: the file named by the environment variable `RICEMATH_FRAME_LIB`, then the library that ships with the package, then the system search path. If none works, the error message names `RICEMATH_FRAME_LIB` and the expected file name.

## Example

A complete C# program. It needs a reference to `RiceMath.Frame.dll`:

```csharp
using RiceMath.Frame;

Console.WriteLine(string.Join(", ", FrameApi.FefUniform(-2.0, 3.0)));
try
{
    FrameApi.FefUniform(1.0, -1.0);
}
catch (FrameException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}");
}
```

Output:

```text
0, 3, 1.5, 0, 3, -1.5
InvalidInput: l
```

## Numbers with an uncertainty

Plain calls do not change. This section is for a reader who has measured inputs.

Each method that the C header `ricemath_frame_uncertain.h` lists has an overload with the same name. All its real arguments are `Measured` (a value and a standard deviation), one for each real input, in the order of the plain method. `Measured.Exact(x)` is an input without uncertainty. The result is one `Uncertain` for each output: `Value` has the bits of the plain result, `StdDev` is the standard deviation and `Gradient` has the partial derivatives.

| Plain call | Uncertain call |
|---|---|
| `double[] r = FrameApi.FefUniform(-2.0, 3.0);` | `Uncertain[] r = FrameApi.FefUniform(new Measured(-2.0, 0.1), Measured.Exact(3.0));` |

```csharp
using RiceMath.Frame;

Uncertain[] r = FrameApi.FefUniform(new Measured(-2.0, 0.1), Measured.Exact(3.0));
Console.WriteLine(string.Join(", ", r.Take(3)));

// l = 4 with a standard deviation of 2.5 can leave its range (l > 0): the result is complete, with a warning.
Uncertain[] w = FrameApi.FefUniform(Measured.Exact(3.0), new Measured(4.0, 2.5));
Console.WriteLine(w[2]);
```

<!-- uncertain-output -->
```text
0 +/- 0, 3 +/- 0.15000000000000002, 1.5 +/- 0.07500000000000001
-4 +/- 5 (warning: near_limit: l)
```

The method with the ending `Propagate` takes spans and a correlation matrix (row-major, an empty span for independent inputs), for linked inputs:

```csharp
Uncertain[] linked = FrameApi.FefUniformPropagate(new[] { -2.0, 3.0 }, new[] { 0.1, 0.0 }, new[] { 1.0, 0.0, 0.0, 1.0 });
```

When the nominal value plus or minus 2 standard deviations of an input leaves its range, the result is complete. `Warnings` names the input (for example `near_limit: l`) and `ToString()` shows it. An output that has no correct standard deviation is unavailable: `IsAvailable` tests it, and reading `Value`, `StdDev` or `Gradient` throws `FrameException` of kind `Unavailable` with the reason. A standard deviation that is negative, infinite or NaN throws `FrameException` of kind `BadStdDev`. The new kinds are `BadStdDev`, `BadCorrelation` and `Unavailable`.

## Errors

A call that the C library rejects throws `FrameException`. Its `Kind` is an `ErrorKind`: `InvalidInput`, `Unstable`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. It also has `Field`, `Reason`, and the optional `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. An optional field is `null` when the library did not set it. The message has the kind, the field and the reason. The process does not stop, and no status number is returned.

```csharp
try
{
    FrameApi.FefUniform(1.0, -1.0);
}
catch (FrameException error)
{
    Console.WriteLine($"{error.Kind} {error.Field}: {error.Reason}");
}
```

## Inputs and results

All methods are static on `FrameApi`. Use one consistent set of length and force units. Use radians for rotations, force per area for elastic moduli, area for cross sections, length to the fourth power for second moments, and force per length for distributed loads. Matrices are flat arrays in row-major order. Nodes are flat `[x, y, x, y, ...]` arrays. Global x points right, y points up. Positive moments turn counterclockwise. End forces are `[N1, V1, M1, N2, V2, M2]`, acting on the member.

A `double` argument selects the f64 form. A `float` argument selects the f32 form. A slice input is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; an output slice is a `Span`. Results of a C struct are `readonly record struct` values. Calls from several threads are safe if they do not share an output array.

Every function of the C header has a method, with these two exceptions. The C functions `rm_frame_error_kind` and `rm_frame_error_kind_name` are the methods `ErrorKind` and `ErrorKindName`; they are diagnostic helpers that take a code and so are not fallible calls. The header has no function that takes a callback, so no delegate is needed. An exception that a callback throws would be caught, the solve would stop, and the exception would be thrown again in C#.

## Functions

### ErrorKind

`ErrorKind ErrorKind(int code)`

Decode a C error code to an error enum. The input is an encoded C error; this is a diagnostic utility, not a fallible operation.

### ErrorKindName

`string ErrorKindName(int code)`

Return the static C name for an encoded C error.

### Version

`string Version()`

Return the C library version as text.

### FrameLocalStiffness

`double[] FrameLocalStiffness(double e, double a, double i, double l)`

`float[] FrameLocalStiffness(float e, float a, float i, float l)`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Inputs:** `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units.
- **Result:** a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`).
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### FrameGlobalStiffness

`double[] FrameGlobalStiffness(double e, double a, double i, ReadOnlySpan<double> start, ReadOnlySpan<double> end)`

`float[] FrameGlobalStiffness(float e, float a, float i, ReadOnlySpan<float> start, ReadOnlySpan<float> end)`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Inputs:** `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### TrussGlobalStiffness

`double[] TrussGlobalStiffness(double e, double a, ReadOnlySpan<double> start, ReadOnlySpan<double> end)`

`float[] TrussGlobalStiffness(float e, float a, ReadOnlySpan<float> start, ReadOnlySpan<float> end)`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different.
- **Result:** a 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **It fails when:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### ReleasedLocalStiffness

`double[] ReleasedLocalStiffness(double e, double a, double i, double l, Release release)`

`float[] ReleasedLocalStiffness(float e, float a, float i, float l, Release release)`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Inputs:** `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`.
- **Result:** a 6 by 6 table in local axes. A hinged end carries no moment.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### ReleasedFixedEnd

`double[] ReleasedFixedEnd(double l, ReadOnlySpan<double> fef, Release release)`

`float[] ReleasedFixedEnd(float l, ReadOnlySpan<float> fef, Release release)`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Inputs:** `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`.
- **Result:** six end forces for the member with the hinge.
- **It fails when:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite.
- **Method:** It removes the moment of each hinged end by static condensation.

### LocalLoad

`double[] LocalLoad(double qx, double qy, ReadOnlySpan<double> start, ReadOnlySpan<double> end)`

`float[] LocalLoad(float qx, float qy, ReadOnlySpan<float> start, ReadOnlySpan<float> end)`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Inputs:** `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each length in local axes.
- **It fails when:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It rotates the load by the angle of the member.

### ProjectedLoad

`double[] ProjectedLoad(double qy, ReadOnlySpan<double> start, ReadOnlySpan<double> end)`

`float[] ProjectedLoad(float qy, ReadOnlySpan<float> start, ReadOnlySpan<float> end)`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Inputs:** `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each member length in local axes.
- **It fails when:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### FefUniform

`double[] FefUniform(double w, double l)`

`float[] FefUniform(float w, float l)`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Inputs:** `w` is the load for each length (finite, force per length). `l` is the member length (more than 0).
- **Result:** six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It uses the closed formula for a beam with both ends held.

### FefPartialUniform

`double[] FefPartialUniform(double w, double a, double b, double l)`

`float[] FefPartialUniform(float w, float a, float b, float l)`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Inputs:** `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### FefPoint

`double[] FefPoint(double p, double a, double l)`

`float[] FefPoint(float p, float a, float l)`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Inputs:** `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the beam shape functions at the place of the force.

### FefCouple

`double[] FefCouple(double m, double a, double l)`

`float[] FefCouple(float m, float a, float l)`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Inputs:** `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### FefLinear

`double[] FefLinear(double w1, double w2, double a, double b, double l)`

`float[] FefLinear(float w1, float w2, float a, float b, float l)`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Inputs:** `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the straight-line load against the beam shape functions.

### FefAxialUniform

`double[] FefAxialUniform(double n, double l)`

`float[] FefAxialUniform(float n, float l)`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Inputs:** `n` is the load for each length along the member (finite). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **It fails when:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It shares the total load `n·l` equally between the two ends.

### FefAxialPoint

`double[] FefAxialPoint(double p, double a, double l)`

`float[] FefAxialPoint(float p, float a, float l)`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Inputs:** `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It shares the force between the two ends in the ratio of the distances.

### FefThermal

`double[] FefThermal(double e, double a, double i, double alpha, double dt, double dtGrad, double depth)`

`float[] FefThermal(float e, float a, float i, float alpha, float dt, float dtGrad, float depth)`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0).
- **Result:** six end forces in local axes: an axial pair and a moment pair.
- **It fails when:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### SectionForces

`double[] SectionForces(ReadOnlySpan<double> q, double w, double n, double l, double x)`

`float[] SectionForces(ReadOnlySpan<float> q, float w, float n, float l, float x)`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Inputs:** `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** three numbers `[N, V, M]` at `x`.
- **It fails when:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### SectionDeflection

`double[] SectionDeflection(ReadOnlySpan<double> d, double e, double i, double w, double l, double x)`

`float[] SectionDeflection(ReadOnlySpan<float> d, float e, float i, float w, float l, float x)`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Inputs:** `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** two numbers `[u, v]`: the movement along the member and across it at `x`.
- **It fails when:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### SectionForcesPoint

`double[] SectionForcesPoint(ReadOnlySpan<double> q, double p, double a, double l, double x)`

`float[] SectionForcesPoint(ReadOnlySpan<float> q, float p, float a, float l, float x)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionForcesLinear

`double[] SectionForcesLinear(ReadOnlySpan<double> q, double w1, double w2, double a, double b, double l, double x)`

`float[] SectionForcesLinear(ReadOnlySpan<float> q, float w1, float w2, float a, float b, float l, float x)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionForcesCouple

`double[] SectionForcesCouple(ReadOnlySpan<double> q, double m, double a, double l, double x)`

`float[] SectionForcesCouple(ReadOnlySpan<float> q, float m, float a, float l, float x)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionDeflectionPoint

`double[] SectionDeflectionPoint(ReadOnlySpan<double> d, double e, double i, double p, double a, double l, double x)`

`float[] SectionDeflectionPoint(ReadOnlySpan<float> d, float e, float i, float p, float a, float l, float x)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionDeflectionCouple

`double[] SectionDeflectionCouple(ReadOnlySpan<double> d, double e, double i, double m, double a, double l, double x)`

`float[] SectionDeflectionCouple(ReadOnlySpan<float> d, float e, float i, float m, float a, float l, float x)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SectionDeflectionLinear

`double[] SectionDeflectionLinear(ReadOnlySpan<double> d, double e, double i, ReadOnlySpan<double> load, double l, double x)`

`float[] SectionDeflectionLinear(ReadOnlySpan<float> d, float e, float i, ReadOnlySpan<float> load, float l, float x)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### LdltSolve

`void LdltSolve(Span<double> a, Span<double> b)`

`void LdltSolve(Span<float> a, Span<float> b)`

Solve the symmetric positive definite system A x = b. Supply a flat n by n matrix in a (aLen entries) and n right-hand-side entries in b. Only the lower triangle is read. The method factors a in place and replaces b with x. The units of x are those of b divided by those of a.

### Frame3dRotation

`double[] Frame3dRotation(ReadOnlySpan<double> start, ReadOnlySpan<double> end, ReadOnlySpan<double> up)`

`float[] Frame3dRotation(ReadOnlySpan<float> start, ReadOnlySpan<float> end, ReadOnlySpan<float> up)`

Give three length-three vectors: start and end positions in length units, and an up direction. Up must not be parallel to the member. Return a flat 3 by 3 rotation matrix with the local axes as rows. Rotation entries are dimensionless.

### Frame3dLocalStiffness

`double[] Frame3dLocalStiffness(double e, double g, double area, double iy, double iz, double j, double l)`

`float[] Frame3dLocalStiffness(float e, float g, float area, float iy, float iz, float j, float l)`

Give elastic moduli e and g (force per area), area (length squared), iy, iz and torsion constant j (length to the fourth power), and length l. Return the flat 12 by 12 local stiffness matrix. Each node has x, y, z translations followed by x, y, z rotations.

### Frame3dGlobalStiffness

`double[] Frame3dGlobalStiffness(double e, double g, double area, double iy, double iz, double j, ReadOnlySpan<double> start, ReadOnlySpan<double> end, ReadOnlySpan<double> up)`

`float[] Frame3dGlobalStiffness(float e, float g, float area, float iy, float iz, float j, ReadOnlySpan<float> start, ReadOnlySpan<float> end, ReadOnlySpan<float> up)`

Give e, g, area, iy, iz and j as for frame3dLocalStiffness, plus start, end and up vectors as for frame3dRotation. Return the flat 12 by 12 stiffness matrix in global axes.

### Frame3dAmplifyPDeltaAf

`double Frame3dAmplifyPDeltaAf(double firstOrder, double p, double pCr)`

`float Frame3dAmplifyPDeltaAf(float firstOrder, float p, float pCr)`

Give a first-order result, compressive force p and critical force pCr in the same force units. Return firstOrder divided by (1 - p/pCr), in the units of firstOrder. The force p must be below pCr.

### Frame3dCombine

`double[] Frame3dCombine(ReadOnlySpan<double> cases, ReadOnlySpan<double> factors, int length)`

`float[] Frame3dCombine(ReadOnlySpan<float> cases, ReadOnlySpan<float> factors, int length)`

Give count load cases, each with len values, flattened in cases, and count dimensionless factors. Write len values to out: the sum of each case times its factor. Each output keeps the units of its case values.

### InclinedRotation

`double[] InclinedRotation(double cos, double sin)`

`float[] InclinedRotation(float cos, float sin)`

Give dimensionless direction cosine cos and sine sin. Return a flat 3 by 3 node rotation matrix, acting on x, y and rotation. The direction must have unit length.

### InclinedRestrain

`void InclinedRestrain(Span<double> k, Span<double> f, int node, double cos, double sin)`

`void InclinedRestrain(Span<float> k, Span<float> f, int node, float cos, float sin)`

Give the flat dense stiffness matrix k (kLen entries), n load entries f, zero-based node, and direction cosine and sine. Rotate that node into the inclined axes and restrain local y. Update k and f in place. Matrix and load units are unchanged.

### InclinedRestore

`void InclinedRestore(Span<double> v, int node, double cos, double sin)`

`void InclinedRestore(Span<float> v, int node, float cos, float sin)`

Give n displacement values v in inclined axes, the zero-based node, and direction cosine and sine. Rotate the node values back to global axes in place. Translations keep length units and rotation keeps radians.

### HalfBandwidth

`int HalfBandwidth(ReadOnlySpan<double> a, int n)`

`int HalfBandwidth(ReadOnlySpan<float> a, int n)`

Give a flat n by n dense matrix a, with aLen entries. Return the greatest distance from the diagonal of a nonzero lower-triangle entry. The result is a count.

### BandFromDense

`void BandFromDense(ReadOnlySpan<double> a, int n, int bw, Span<double> band)`

`void BandFromDense(ReadOnlySpan<float> a, int n, int bw, Span<float> band)`

Give a flat n by n dense matrix a (aLen entries) and half-bandwidth bw. Write its lower band to band, whose bandLen must be at least n times (bw + 1). In each row the diagonal comes first, then the entries moving left. Values keep the units of a.

### BandLdltSolve

`void BandLdltSolve(Span<double> band, int bw, Span<double> b)`

`void BandLdltSolve(Span<float> band, int bw, Span<float> b)`

Give lower-band storage band (bandLen entries), half-bandwidth bw, and n right-hand-side entries b. Factor band and replace b with the solution. Storage has n rows of bw + 1 entries, with the diagonal first. Solution units are those of b divided by those of the stiffness.

### WorkLen

`int WorkLen(int n)`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Inputs:** `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type.
- **Result:** the number `n * (n + 1)`.
- **It fails when:** it does not return an error. A very large `n` makes the number too big for the type.
- **Method:** It multiplies `n` by `n + 1`.

### FrameLocalGeometricStiffness

`double[] FrameLocalGeometricStiffness(double n, double l)`

`float[] FrameLocalGeometricStiffness(float n, float l)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### FrameGlobalGeometricStiffness

`double[] FrameGlobalGeometricStiffness(double n, ReadOnlySpan<double> start, ReadOnlySpan<double> end)`

`float[] FrameGlobalGeometricStiffness(float n, ReadOnlySpan<float> start, ReadOnlySpan<float> end)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### TimoshenkoLocalStiffness

`double[] TimoshenkoLocalStiffness(double e, double g, double a, double aShear, double i, double l)`

`float[] TimoshenkoLocalStiffness(float e, float g, float a, float aShear, float i, float l)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### TimoshenkoGlobalStiffness

`double[] TimoshenkoGlobalStiffness(double e, double g, double a, double aShear, double i, ReadOnlySpan<double> start, ReadOnlySpan<double> end)`

`float[] TimoshenkoGlobalStiffness(float e, float g, float a, float aShear, float i, ReadOnlySpan<float> start, ReadOnlySpan<float> end)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SpringLocalStiffness

`double[] SpringLocalStiffness(double e, double a, double i, double l, double k1, double k2)`

`float[] SpringLocalStiffness(float e, float a, float i, float l, float k1, float k2)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### SpringFixedEnd

`double[] SpringFixedEnd(double e, double i, double l, double k1, double k2, ReadOnlySpan<double> fef)`

`float[] SpringFixedEnd(float e, float i, float l, float k1, float k2, ReadOnlySpan<float> fef)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### CheckSlices

`int CheckSlices(int n, int work, int disp, int react)`

Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.

### CheckSlicesF32

`int CheckSlicesF32(int n, int work, int disp, int react)`

Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.

### TrussCheck

`void TrussCheck(TrussModel model)`

`void TrussCheck(TrussModelF32 model)`

Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.

### FrameCheck

`void FrameCheck(FrameModel model)`

`void FrameCheck(FrameModelF32 model)`

Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.

### TrussSolve

`void TrussSolve(TrussModel model, Span<double> work, Span<double> disp, Span<double> react)`

`void TrussSolve(TrussModelF32 model, Span<float> work, Span<float> disp, Span<float> react)`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Inputs:** `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units.
- **Result:** `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### BarForces

`void BarForces(TrussModel model, ReadOnlySpan<double> disp, Span<double> result)`

`void BarForces(TrussModelF32 model, ReadOnlySpan<float> disp, Span<float> result)`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Inputs:** `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar.
- **Result:** `out` holds the axial force of each bar. A pull is positive.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable.
- **Method:** It multiplies the stiffness of each bar by the change of its length.

### FrameSolve

`void FrameSolve(FrameModel model, Span<double> work, Span<double> disp, Span<double> react)`

`void FrameSolve(FrameModelF32 model, Span<float> work, Span<float> disp, Span<float> react)`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Inputs:** `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### MemberEndForces

`void MemberEndForces(FrameModel model, ReadOnlySpan<double> disp, Span<double> result)`

`void MemberEndForces(FrameModelF32 model, ReadOnlySpan<float> disp, Span<float> result)`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Inputs:** `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member.
- **Result:** each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### FrameSolveWithAxial

`void FrameSolveWithAxial(FrameModel model, ReadOnlySpan<double> axial, Span<double> work, Span<double> disp, Span<double> react)`

`void FrameSolveWithAxial(FrameModelF32 model, ReadOnlySpan<float> axial, Span<float> work, Span<float> disp, Span<float> react)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### FrameSolvePrescribed

`void FrameSolvePrescribed(FrameModel model, ReadOnlySpan<double> prescribed, Span<double> work, Span<double> disp, Span<double> react)`

`void FrameSolvePrescribed(FrameModelF32 model, ReadOnlySpan<float> prescribed, Span<float> work, Span<float> disp, Span<float> react)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### TrussSolveImposed

`void TrussSolveImposed(TrussModel model, ReadOnlySpan<double> strain, ReadOnlySpan<double> prescribed, Span<double> work, Span<double> disp, Span<double> react)`

`void TrussSolveImposed(TrussModelF32 model, ReadOnlySpan<float> strain, ReadOnlySpan<float> prescribed, Span<float> work, Span<float> disp, Span<float> react)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### BarForcesImposed

`void BarForcesImposed(TrussModel model, ReadOnlySpan<double> strain, ReadOnlySpan<double> disp, Span<double> result)`

`void BarForcesImposed(TrussModelF32 model, ReadOnlySpan<float> strain, ReadOnlySpan<float> disp, Span<float> result)`

Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.

### FrameSolvePDelta

`void FrameSolvePDelta(FrameModel model, int maxIter, double tol, Span<double> axial, Span<double> work, Span<double> disp, Span<double> react, out int iterations)`

`void FrameSolvePDelta(FrameModelF32 model, int maxIter, float tol, Span<float> axial, Span<float> work, Span<float> disp, Span<float> react, out int iterations)`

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

