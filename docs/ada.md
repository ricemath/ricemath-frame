# Ada

The Ada library is in `ada/`. Each function of the library is in a package that is generic over the real type, for example `Ricemath_Frame.Fixed_End`. A plain call gives a `Results.Result`:

```ada
package P is new Ricemath_Frame.Fixed_End (Long_Float, Ricemath_Frame.Float64);
Plain : constant P.Results.Result := P.Fef_Uniform (-5.0, 4.0);
```

## Truss solve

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
