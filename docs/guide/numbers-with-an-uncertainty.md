# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

Use this page when your inputs are measured numbers: each has a value and a standard deviation (`std_dev`). The library then gives each result with a standard deviation. If you have plain numbers, you do not need this page.

## When to use it

Use it when you know how well you know an input. For example, a load of -10 kN that you know to within 0.5 kN, or a span that is exact. The result is the same value as the plain call, with a `std_dev` for it.

- `std_dev` is one standard deviation of the input, in the unit of the input. For a temperature, it is a temperature difference.
- `std_dev` 0 means an exact input. When all inputs are exact, the result has `std_dev` 0.
- A `std_dev` that is negative, infinite or not a number is an error that names `std_dev`.
- The result is first order: the library uses the slope of the result at your nominal point. This is good when the `std_dev` values are small against the size of the inputs. It is not a full simulation.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its types and its errors. Its value has the same bits as before. It is not slower. It has no new argument. You install nothing more. You can use the whole library and never read the rest of this page.

## The same call in each language

The most used function is `fef_uniform`: the end forces of a beam with an even load. In each pair, the plain call is on the left or first. The uncertain call has one measured number (value, `std_dev`) for each input, in the same order. Here the load is -10 with `std_dev` 0.5, and the length 4 is exact.

### Rust

<!-- example: rust plain -->
```rust
use ricemath_frame::fef_uniform;
let f = fef_uniform(-10.0_f64, 4.0).unwrap();
println!("shear at the start: {:.3}", f[1]);
```

```text
shear at the start: 20.000
```

The `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`).

<!-- example: rust uncertain -->
```rust
use ricemath_frame::fixed_end::fef_uniform_u;
use ricemath_frame::uncertain::Measured;
let w = Measured::new(-10.0_f64, 0.5).unwrap();
let l = Measured::exact(4.0_f64);
let f = fef_uniform_u(w, l).unwrap();
let v = f[1].unwrap();
println!("shear at the start: {:.3} +/- {:.3}", v.value, v.std_dev);
```

```text
shear at the start: 20.000 +/- 1.000
```

### Other languages

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `pf.fef_uniform(-10.0, 4.0)` | `pf.fef_uniform(Uncertain(-10.0, 0.5), 4.0)` |
| R | `fef_uniform(-10, 4)` | `fef_uniform(Uncertain(-10, 0.5), 4)` |
| Go | `FefUniform(-10.0, 4.0)` | `FefUniformU(Measured{Value: -10, StdDev: 0.5}, Exact(4))` |
| Java | `Frame.fefUniform(-10.0, 4.0)` | `Frame.fefUniform(new Measured(-10.0, 0.5), Measured.exact(4.0))` |
| JavaScript | `m.f64.fefUniform(-10, 4)` | `m.f64.fefUniform({ value: -10, stdDev: 0.5 }, 4)` |
| C# | `FrameApi.FefUniform(-10.0, 4.0)` | `FrameApi.FefUniform(new Measured(-10.0, 0.5), Measured.Exact(4.0))` |
| Perl | `fef_uniform( -10, 4 )` | `fef_uniform( { value => -10, std_dev => 0.5 }, 4 )` |
| MATLAB and Octave | `ricemath_frame_call('fef_uniform', -10, 4)` | `ricemath_frame_uncertain('fef_uniform', struct('value', -10, 'std_dev', 0.5), 4)` |
| Ada | `Fef_Uniform (-5.0, 4.0)` | `Ricemath_Frame.Uncertain.Fef_Uniform ((-5.0, 0.25), (4.0, 0.1))` |
| Fortran | `rm_frame_fef_uniform(-5.0d0, 4.0d0, out)` | `rm_frame_fef_uniform(measured(-5.0d0, 0.25d0), measured(4.0d0, 0.1d0), res)` |
| C | `rm_frame_fef_uniform` | `rm_frame_fef_uniform_u` (header `ricemath_frame_uncertain.h`) |
| COBOL | `rm_frame_fef_uniform` | `rm_frame_fef_uniform_propagate` (copybook `RMUNCERT`) |
| Excel | `=FRAME.FEF_UNIFORM(w, l)` | `=FRAME.FEF_UNIFORM_U(w, l, sd_w, sd_l)` |

In JavaScript, Perl and MATLAB the inputs count as independent. If your inputs are linked, use the `gradient` of the result with your own correlation matrix.

## What the result gives

The `std_dev` of a result comes from the sum over all input pairs i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`. Here `g` are the slopes of the result, `u` are the standard deviations and `r` is the correlation matrix. When you give no matrix, the inputs are independent.

## A warning

A warning `near_limit` means that an input plus or minus 2 standard deviations leaves its range. You get the full result and a warning that names the input. It is not a failure. The nominal value must still be inside the range: a nominal value outside it is an error, as in the plain call.

- Rust: the result field has a `warning` of kind `NearLimit`; printing shows `(warning: ...)`.
- Python: a `NearLimitWarning`. R: a warning of class `ricemath_frame_near_limit`.
- JavaScript: `warnings` of the result, and a `console.warn` message. Go: the `Warning` field. C#: `Warnings` of the result, shown by `ToString()`.
- C, COBOL, Fortran, Ada: a note on each output; the status stays 0.
- Excel: the note cell of the row.

Near a corner, the larger `std_dev` is given. A corner is a place where the formula changes its slope but not its value. Near it, the library takes the largest of the standard deviations of the two sides, adds the small step of the value, and warns with `near_limit`.

## An output that is unavailable

At a jump, the value of an output changes by a step that is larger than its `std_dev`. Then a `std_dev` would be wrong, so that output is unavailable, with the reason. The other outputs are normal. A function with one output gives an error. In each language the unavailable output shows as a reason, and its `std_dev` is not a number (`None` in Python, `NA` in R, `NaN` in JavaScript, C and Fortran).

What to do: move the nominal point away from the jump, or give a smaller `std_dev`, or use the plain call at each side of the jump.

## Linked inputs

When two inputs depend on each other, give a correlation matrix. Each language has a form that takes arrays: the name ends in `_propagate` in Rust, C, COBOL and Java (`Propagate` in C#); Fortran has the optional argument `corr`; Python and R use the operators of your own uncertain type, which keep the link between inputs by themselves. Without a matrix, the inputs are independent.

## Release notes

- The uncertain forms are new. The plain calls are the same as before.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
