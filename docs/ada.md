# Ada

The Ada library is in `ada/`. Each function of the library is in a package that is generic over the real type, for example `Ricemath_Frame.Fixed_End`. A plain call gives a `Results.Result`:

```ada
package P is new Ricemath_Frame.Fixed_End (Long_Float, Ricemath_Frame.Float64);
Plain : constant P.Results.Result := P.Fef_Uniform (-5.0, 4.0);
```

## Numbers with an uncertainty

Plain calls do not change. This section is for a program that has a standard deviation for an input.

Uncertain call: `with Ricemath_Frame.Uncertain;` and give a `Measured` (value, std_dev) for each input, in the order of the plain function. The result has `Items` (value, std_dev and note of each output) and `Gradient` (outputs by inputs). The optional argument `Corr` is the correlation matrix. Link the C library, because the package calls the C functions that end in `_propagate`.

```ada
U : constant Ricemath_Frame.Uncertain.Result :=
  Ricemath_Frame.Uncertain.Fef_Uniform ((-5.0, 0.25), (4.0, 0.1));
```

How to read the note: `Kind (U.Items (K))` is `None`, `Near_Limit` or `Not_Available`; `Image (U.Items (K))` shows it as text. Near_limit gives the full result and raises no exception. `Value_Of` raises `Unavailable` for an unavailable output. A negative, infinite or NaN std_dev raises `Uncertain_Error`.
