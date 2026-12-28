# Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

The Ada library is in `ada/`. Each function of the library is in a package that is generic over the real type, for example `Ricemath_Frame.Fixed_End`. A plain call gives a `Results.Result`:

```ada
package P is new Ricemath_Frame.Fixed_End (Long_Float, Ricemath_Frame.Float64);
Plain : constant P.Results.Result := P.Fef_Uniform (-5.0, 4.0);
```

## Functions

The sections below follow the order of the [list of all functions](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/functions.md). A function that returns a `Results.Result` has the value in `Value` when `Kind` is `Success`. The other kinds are `Invalid_Input`, `Unstable` and `No_Value`; `Display` shows the error as text. The packages are generic over the real type: make one instance of each package that you use, for example `package El is new Ricemath_Frame.Element (Long_Float, Ricemath_Frame.Float64);`.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel

## Setting up a model

### Work_Len
**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

Package: `Ricemath_Frame.Model` (generic over the real type and the numerics package, as in the example above).

```ada
function Work_Len (Count : Natural) return Natural;
```

- **Inputs:** `Count` is the number of degrees of freedom (`Dofs`).
- **Result:** the size of the work array: `Count * (Count + 1)`.
- **It fails when:** It has no error value. The result must fit in `Natural`.

## Member stiffness

### Frame_Local_Stiffness
**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

Package: `Ricemath_Frame.Element` (generic over the real type and the numerics package, as in the example above).

```ada
function Frame_Local_Stiffness (E, A, I, L : Real) return Matrix_6_Results.Result;
```

- **Inputs:** `E`, `A`, `I` and `L` are the modulus, the area, the second moment of area and the length. All are finite and more than 0, in consistent units.
- **Result:** `Value` is a `Matrix_6` (rows and columns 0 to 5) in the order `[u1, v1, turn1, u2, v2, turn2]`.
- **It fails when:** `E`, `A`, `I` or `L` is not finite or not more than 0 (`Invalid_Input`), or a result is not finite (`No_Value`).

### Frame_Global_Stiffness
**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

Package: `Ricemath_Frame.Element` (generic over the real type and the numerics package, as in the example above).

```ada
function Frame_Global_Stiffness (E, A, I : Real; Start, Finish : N.Vector_2) return Matrix_6_Results.Result;
```

- **Inputs:** `E`, `A` and `I` are more than 0. `Start` and `Finish` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** `Value` is a `Matrix_6` in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `E`, `A` or `I` is not finite or not more than 0, a point is not finite, the two points are the same (`Invalid_Input`), or a result is not finite (`No_Value`). The checks run in the order `E`, `A`, `I`, `Start`, `Finish`.

### Truss_Global_Stiffness
**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

Package: `Ricemath_Frame.Element` (generic over the real type and the numerics package, as in the example above).

```ada
function Truss_Global_Stiffness (E, A : Real; Start, Finish : N.Vector_2) return Matrix_4_Results.Result;
```

- **Inputs:** `E` and `A` are more than 0. `Start` and `Finish` are the end points `[x, y]`, finite and different.
- **Result:** `Value` is a `Matrix_4` in the order `[x1, y1, x2, y2]`.
- **It fails when:** `E` or `A` is not finite or not more than 0, a point is not finite, the two points are the same (`Invalid_Input`), or a result is not finite (`No_Value`).

### Released_Local_Stiffness
**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

Package: `Ricemath_Frame.Releases` (generic over the real type and the numerics package, as in the example above).

```ada
function Released_Local_Stiffness (E, A, I, L : Real; Ends : N.Release) return Matrix_Result;
```

- **Inputs:** `E`, `A`, `I` and `L` as in `Frame_Local_Stiffness`. `Ends` is `Neither`, `Start`, `End_Release` or `Both`.
- **Result:** `Value` is a `Matrix_6` in local axes. A hinged end carries no moment.
- **It fails when:** `E`, `A`, `I` or `L` is not finite or not more than 0 (`Invalid_Input`), or a result is not finite (`No_Value`).

Example: the stiffness of a beam along the X axis (4 m long), and of a truss bar from (0, 0) to (3, 4). The first two numbers are `K (0, 0)` and `K (1, 1)` of the beam. The last two are `T (0, 0)` and `T (0, 1)` of the bar.

```ada
K : constant El.Matrix_6_Results.Result :=
  El.Frame_Global_Stiffness (2.0E8, 1.0E-2, 8.0E-5, [0.0, 0.0], [4.0, 0.0]);
T : constant El.Matrix_4_Results.Result :=
  El.Truss_Global_Stiffness (2.0E8, 1.0E-2, [0.0, 0.0], [3.0, 4.0]);
```

Output (`K.Value (0, 0)`, `K.Value (1, 1)`, `T.Value (0, 0)`, `T.Value (0, 1)`):

```text
500000.000
3000.000
144000.000
192000.000
```

## Loads on one member

### Fef_Uniform
**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

Package: `Ricemath_Frame.Fixed_End` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Uniform (W, L : Real) return Results.Result;
```

- **Inputs:** `W` is the load for each length (finite). `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces in the order `[N1, V1, M1, N2, V2, M2]`.
- **It fails when:** `W` is not finite or `L` is not more than 0 (`Invalid_Input`), or a result is not finite (`No_Value`).

### Fef_Partial_Uniform
**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

Package: `Ricemath_Frame.Fixed_End` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Partial_Uniform (W, A, B, L : Real) return Results.Result;
```

- **Inputs:** `W` is the load for each length. `A` and `B` are the start and the end of the loaded part, measured from the start node. `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces.
- **It fails when:** a value is not finite, `L` is not more than 0, or `A` and `B` are not in order inside the member (`Invalid_Input`), or a result is not finite (`No_Value`).

### Fef_Point
**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

Package: `Ricemath_Frame.Fixed_End` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Point (P, A, L : Real) return Results.Result;
```

- **Inputs:** `P` is the force (finite). `A` is the place of the force, from 0 to `L`. `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces.
- **It fails when:** `P` is not finite, `L` is not more than 0, or `A` is outside 0 to `L` (`Invalid_Input`), or a result is not finite (`No_Value`).

### Fef_Couple
**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

Package: `Ricemath_Frame.Fixed_End` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Couple (M, A, L : Real) return Results.Result;
```

- **Inputs:** `M` is the moment (finite). `A` is the place of the moment, from 0 to `L`. `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces.
- **It fails when:** `M` is not finite, `L` is not more than 0, or `A` is outside 0 to `L` (`Invalid_Input`), or a result is not finite (`No_Value`).

### Fef_Linear
**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

Package: `Ricemath_Frame.Varying` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Linear (W1, W2, A, B, L : Real) return Results.Result;
```

- **Inputs:** `W1` and `W2` are the loads for each length at `A` and at `B` (finite). `A` is 0 or more, `B` is more than `A` and not more than `L`. `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces.
- **It fails when:** a value is not finite, `L` is not more than 0, or `A` and `B` are not in order inside the member (`Invalid_Input`), or an entry is not finite (`No_Value`).

### Fef_Axial_Uniform
**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

Package: `Ricemath_Frame.Varying` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Axial_Uniform (N_Load, L : Real) return Results.Result;
```

- **Inputs:** `N_Load` is the even axial load for each length (finite). `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces. Only the axial entries are not 0.
- **It fails when:** `N_Load` is not finite or `L` is not more than 0 (`Invalid_Input`), or an entry is not finite (`No_Value`).

### Fef_Axial_Point
**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

Package: `Ricemath_Frame.Varying` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Axial_Point (P, A, L : Real) return Results.Result;
```

- **Inputs:** `P` is the axial force (finite). `A` is the place of the force, from 0 to `L`. `L` is the length (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces. Only the axial entries are not 0.
- **It fails when:** `P` is not finite, `L` is not more than 0, or `A` is outside 0 to `L` (`Invalid_Input`), or an entry is not finite (`No_Value`).

### Fef_Thermal
**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

Package: `Ricemath_Frame.Thermal` (generic over the real type and the numerics package, as in the example above).

```ada
function Fef_Thermal (E, A, I, Alpha, Dt, Dt_Grad, Depth : Real) return Results.Result;
```

- **Inputs:** `E`, `A` and `I` are more than 0. `Alpha` is the thermal expansion for each degree. `Dt` is the change of temperature and `Dt_Grad` is the change between the two faces. `Depth` is the depth of the section (more than 0).
- **Result:** `Value` is a `Vector_6` of end forces.
- **It fails when:** `E`, `A`, `I` or `Depth` is not finite or not more than 0, or `Alpha`, `Dt` or `Dt_Grad` is not finite (`Invalid_Input`), or a force or moment is not finite (`No_Value`).

### Released_Fixed_End
**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

Package: `Ricemath_Frame.Releases` (generic over the real type and the numerics package, as in the example above).

```ada
function Released_Fixed_End (L : Real; Fef : N.Vector_6; Ends : N.Release) return Vector_Result;
```

- **Inputs:** `L` is the member length (more than 0). `Fef` is the six end forces from a `Fef_` function (all finite). `Ends` is `Neither`, `Start`, `End_Release` or `Both`.
- **Result:** `Value` is a `Vector_6` of end forces for the member with the hinge.
- **It fails when:** `L` is not finite or not more than 0, or a value of `Fef` is not finite (`Invalid_Input`), or a result is not finite (`No_Value`).

Example: the end forces of a uniform load and of a point load on a beam of 4 m, and the same uniform load for a beam with a hinge at the start. The output is `V1` and `M1` of the uniform load, `V1` and `M1` of the point load, and `M1` and `M2` of the member with the hinge.

```ada
Uniform : constant Fe.Results.Result := Fe.Fef_Uniform (-5.0, 4.0);
Point   : constant Fe.Results.Result := Fe.Fef_Point (-10.0, 2.0, 4.0);
Hinge   : constant Rl.Vector_Result :=
  Rl.Released_Fixed_End (4.0, Uniform.Value, N.Start);
```

```text
10.000
6.667
5.000
5.000
0.000
-10.000
```

## Loads in other directions

### Local_Load
**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

Package: `Ricemath_Frame.Projection` (generic over the real type and the numerics package, as in the example above).

```ada
function Local_Load (Qx, Qy : Real; Start, Finish : N.Vector_2) return Vector_Result;
```

- **Inputs:** `Qx` and `Qy` are the load components for each member length in global X and Y (finite). `Start` and `Finish` are the member end points `[x, y]` (finite and different).
- **Result:** `Value` is a `Vector_2`: `[along, across]`, the load for each length in local axes.
- **It fails when:** `Qx` or `Qy` is not finite, a point is not finite, the two points are the same (`Invalid_Input`), or a result is not finite (`No_Value`).

### Projected_Load
**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

Package: `Ricemath_Frame.Projection` (generic over the real type and the numerics package, as in the example above).

```ada
function Projected_Load (Qy : Real; Start, Finish : N.Vector_2) return Vector_Result;
```

- **Inputs:** `Qy` is the vertical load for each horizontal length (finite). `Start` and `Finish` are the member end points `[x, y]` (finite and different).
- **Result:** `Value` is a `Vector_2`: `[along, across]`, the load for each member length in local axes.
- **It fails when:** `Qy` is not finite, a point is not finite, the two points are the same (`Invalid_Input`), or a result is not finite (`No_Value`).

Example: a load of 5 for each length that acts down on a member from (0, 0) to (3, 4). `Local_Load` gives the load along and across the member. `Projected_Load` gives the load for each member length when the 5 is for each horizontal length.

```ada
L : constant Pj.Vector_Result := Pj.Local_Load (0.0, -5.0, [0.0, 0.0], [3.0, 4.0]);
P : constant Pj.Vector_Result := Pj.Projected_Load (-5.0, [0.0, 0.0], [3.0, 4.0]);
```

```text
-4.000
-3.000
-2.400
-1.800
```

## Solving a model

### Bar_Forces
**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

Package: `Ricemath_Frame.Trusses` (generic over the real type and the numerics package, as in the example above).

```ada
function Bar_Forces (Item : N.Truss; U : N.Real_Array; Output : in out N.Real_Array) return Error;
```

- **Inputs:** `Item` is the truss model. `U` is the movements of the nodes (exactly `Dofs` numbers). `Output` is an array that the function fills, one number for each bar.
- **Result:** `Output` holds the axial force of each bar. A pull is positive. The function returns an `Error` of kind `Success`.
- **It fails when:** the model is not valid, `U` or `Output` has the wrong length (`Invalid_Input`), or a force is not finite (`No_Value`). It does not check that the truss is stable.

### Frame_Solve
**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

Package: `Ricemath_Frame.Frames` (generic over the real type and the numerics package, as in the example above).

```ada
function Frame_Solve (Item : N.Frame; W, U, Rct : in out N.Real_Array) return Error;
```

- **Inputs:** `Item` is the frame model (see `Ricemath_Frame.Model.Check`). `W` is a work array of at least `Work_Len (Dofs (Item))` numbers. `U` and `Rct` are arrays of exactly `Dofs (Item)` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `U` holds the movement and turn of each node. `Rct` holds the support force or moment at each degree of freedom. The function returns an `Error` of kind `Success`.
- **It fails when:** the model is not valid or an array has the wrong length (`Invalid_Input`), the frame is a mechanism (`Unstable`, with the degree of freedom that failed), or a result is not finite (`No_Value`).

### Member_End_Forces
**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

Package: `Ricemath_Frame.Frames` (generic over the real type and the numerics package, as in the example above).

```ada
function Member_End_Forces (Item : N.Frame; U : N.Real_Array; Output : out Force_Array) return Error;
```

- **Inputs:** `Item` is the frame model. `U` is the result of `Frame_Solve` (exactly `Dofs (Item)` numbers). `Output` has one `Vector_6` for each member.
- **Result:** each `Vector_6` holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `U` or `Output` has the wrong length (`Invalid_Input`), or a result is not finite (`No_Value`).

Example: a cantilever of 4 m with a fixed node 0 and a downward force of 10 at node 1. The output is the two error kinds, the vertical movement of node 1, the vertical reaction, and the shear force and the moment at the start of the member.

```ada
Count : constant Natural := Md.Dofs (Model);
W : N.Real_Array (1 .. Md.Work_Len (Count)) := [others => 0.0];
U, Rct : N.Real_Array (1 .. Count) := [others => 0.0];
Out_Q : Fr.Force_Array (0 .. 0);
E1 : constant Error := Fr.Frame_Solve (Model, W, U, Rct);
E2 : constant Error := Fr.Member_End_Forces (Model, U, Out_Q);
```

```text
SUCCESS
SUCCESS
-0.013
10.000
10.000
40.000
```

The full program, with the model, is `ada/tests/page_example.adb`.

## Results along a member

### Section_Forces
**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

Package: `Ricemath_Frame.Diagram` (generic over the real type and the numerics package, as in the example above).

```ada
function Section_Forces (Q : N.Vector_6; W, Nl, L, X : Real) return Forces_Results.Result;
```

- **Inputs:** `Q` is the six end forces of the member from `Member_End_Forces`. `W` is the even transverse load for each length. `Nl` is the even axial load for each length. Both are finite. `L` is the length (more than 0). `X` is the place, measured from the start node (from 0 to `L`).
- **Result:** `Value` is a `Vector_3`: `[N, V, M]` at `X`.
- **It fails when:** a value of `Q`, `W` or `Nl` is not finite, `L` is not more than 0, or `X` is outside 0 to `L` (`Invalid_Input`), or a result is not finite (`No_Value`).

### Section_Deflection
**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

Package: `Ricemath_Frame.Diagram` (generic over the real type and the numerics package, as in the example above).

```ada
function Section_Deflection (D : N.Vector_6; E, I, W, L, X : Real) return Deflection_Results.Result;
```

- **Inputs:** `D` is the six end movements of the member in local axes. `E` is the modulus of elasticity (more than 0). `I` is the second moment of area (more than 0). `W` is the even transverse load for each length (finite). `L` is the length (more than 0). `X` is the place, measured from the start node (from 0 to `L`).
- **Result:** `Value` is a `Vector_2`: `[u, v]`, the movement along the member and across it at `X`.
- **It fails when:** a value of `D` or `W` is not finite, `E`, `I` or `L` is not more than 0, or `X` is outside 0 to `L` (`Invalid_Input`), or a result is not finite (`No_Value`).

Example: the member of the cantilever above, cut at mid span (`X` = 2 m). The output is the shear force and the moment, then the sideways movement of a member with `V2` = -0.01 at its end and no load.

```ada
S : constant Dg.Forces_Results.Result := Dg.Section_Forces (Out_Q (0), 0.0, 0.0, 4.0, 2.0);
D : constant Dg.Deflection_Results.Result :=
  Dg.Section_Deflection ([0.0, 0.0, 0.0, 0.0, -0.01, 0.0], 2.0E8, 8.0E-5, 0.0, 4.0, 2.0);
```

```text
10.000
-20.000
-0.005
```

## Truss solve

### Truss_Solve
**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

Package: `Ricemath_Frame.Trusses`.

```ada
function Truss_Solve (Item : N.Truss; W, U, Rct : in out N.Real_Array) return Error;
```

- **Inputs:** `Item` is the truss model. `W` needs `n * (n + 1)` values, with `n` the number of degrees of freedom. `U` and `Rct` hold exactly `n` values each. The order is `[x, y]` for each node.
- **Result:** `U` holds the movement of each node. `Rct` holds the support force at each degree of freedom.
- **It fails when:** the model, `W`, `U` or `Rct` is not valid (`Invalid_Input`), the truss is a mechanism (`Unstable`), or a result is not finite (`No_Value`).
- **Method:** It is `Truss_Solve_Imposed` with zero strain and zero prescribed displacement.

The package `Ricemath_Frame.Trusses` has `Truss_Solve` and `Truss_Solve_Imposed`. `Truss_Solve_Imposed (Item, Strain, Presc, W, U, Rct)` takes one initial strain for each bar (elongation positive) and one prescribed displacement for each degree of freedom. Only a fixed degree of freedom can have a prescribed value that is not zero. `W` needs `n * (n + 1)` values, with `n` the number of degrees of freedom. The function returns an `Error`: `Invalid_Input` for a bad model, `strain`, `prescribed`, `work`, `disp` or `react`; `Unstable` for a mechanism; `No_Value` for a result that is not finite. `Bar_Forces_Imposed` gives the bar forces of the solved truss.

Some C functions have no Ada function with the same name. `error_kind` and `error_kind_name` are the `Status_Kind` type. `version` is the constant `Ricemath_Frame.Version`. `truss_check` and `frame_check` are the function `Check` in `Ricemath_Frame.Model`.

## Numbers with an uncertainty

Plain calls do not change. This section is for a program that has a standard deviation for an input.

Uncertain call: `with Ricemath_Frame.Uncertain;` and give a `Measured` (value, std_dev) for each input, in the order of the plain function. The result has `Items` (value, std_dev and note of each output) and `Gradient` (outputs by inputs). The optional argument `Corr` is the correlation matrix. Link the C library, because the package calls the C functions that end in `_propagate`.

```ada
U : constant Ricemath_Frame.Uncertain.Result :=
  Ricemath_Frame.Uncertain.Fef_Uniform ((-5.0, 0.25), (4.0, 0.1));
```

How to read the note: `Kind (U.Items (K))` is `None`, `Near_Limit` or `Not_Available`; `Image (U.Items (K))` shows it as text. Near_limit gives the full result and raises no exception. `Value_Of` raises `Unavailable` for an unavailable output. A negative, infinite or NaN std_dev raises `Uncertain_Error`.

### Linking the C library for an uncertain call

Plain calls need no C library. Only the uncertain functions call the C library, so a program with an uncertain call must link it. The C library is built from `capi/` with cargo, so Rust is needed for this part.

Build the C library, then build a program `main.adb` in the root of a checkout:

```sh
cargo build --release -p ricemath-frame-capi
gnatmake -gnat2022 -Iada/src main.adb -largs target/release/libricemath_frame_capi.a -ldl -lpthread -lm
```

With a project file, use this line instead: `gprbuild -P your.gpr -largs target/release/libricemath_frame_capi.a -ldl -lpthread -lm`.

The full program is `ada/examples/uncertain_page.adb`. It makes one uncertain call and prints the value and standard deviation of each output:

```ada
with Ada.Text_IO; use Ada.Text_IO;
with Ada.Long_Float_Text_IO;
with Ricemath_Frame.Uncertain; use Ricemath_Frame.Uncertain;

--  The uncertain program of docs/ada.md, section "Numbers with an uncertainty".
--  The gate builds it with the command of that page and compares the output
--  with the output block of that page.
procedure Uncertain_Page is
   U : constant Result :=
     Fef_Uniform ((-5.0, 0.25), (4.0, 0.1));
begin
   Put_Line ("end  value  std_dev");
   for K in U.Items'Range loop
      Put (K'Image & " ");
      Ada.Long_Float_Text_IO.Put (U.Items (K).Value, Fore => 1, Aft => 3, Exp => 0);
      Put (" ");
      Ada.Long_Float_Text_IO.Put (U.Items (K).Std_Dev, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end loop;
end Uncertain_Page;
```

Output of the program:

```text
end  value  std_dev
 1 0.000 0.000
 2 10.000 0.559
 3 6.667 0.471
 4 0.000 0.000
 5 10.000 0.559
 6 -6.667 0.471
```

### Functions with an uncertain form

Each function has the name of the plain function, with `Measured` arguments in the same order and the optional `Corr`: `Frame_Local_Stiffness`, `Fef_Uniform`, `Fef_Partial_Uniform`, `Fef_Point`, `Fef_Couple`, `Fef_Linear`, `Fef_Axial_Uniform`, `Fef_Axial_Point`, `Fef_Thermal`, `Frame_Local_Geometric_Stiffness`, `Frame3d_Local_Stiffness`, `Frame3d_Amplify_P_Delta_Af`, `Inclined_Rotation`, `Released_Local_Stiffness` (with `Ends : Release_Kind` after the real inputs), `Spring_Local_Stiffness` and `Timoshenko_Local_Stiffness`. The value of each output has the same bits as the plain result. The check `tools/check_ada_uncertain_coverage.py` is in the gate and fails when a function with an uncertainty form in the C header has none here.

Plain call and uncertain call of `Timoshenko_Local_Stiffness`, with a correlation between `E` and `G`:

```ada
package R is new Ricemath_Frame.Releases (Long_Float, Ricemath_Frame.Float64);
Plain : constant R.Matrix_Result :=
  R.Timoshenko_Local_Stiffness (2.0E8, 8.0E7, 1.0E-2, 8.0E-3, 8.0E-5, 4.0);

Corr : constant Ricemath_Frame.Uncertain.Correlation :=
  (Size => 6, Data => [for I in 1 .. 6 => [for J in 1 .. 6 =>
     (if I = J then 1.0 elsif I + J = 3 then 0.5 else 0.0)]]);
U : constant Ricemath_Frame.Uncertain.Result :=
  Ricemath_Frame.Uncertain.Timoshenko_Local_Stiffness
    ((2.0E8, 1.0E6), (8.0E7, 1.0E6), (1.0E-2, 1.0E-4),
     (8.0E-3, 1.0E-4), (8.0E-5, 1.0E-6), (4.0, 0.01), Corr);
```

## Release notes

- The Ada library is in the folder `ada/` of the repository. It is not in a registry yet: use it from a checkout.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.md).

## Technical notes

### Tests

The full program, with the model, is `ada/tests/page_example.adb`, and the gate runs it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
