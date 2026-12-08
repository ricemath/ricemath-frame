# pyrmathframe

This Python package calculates displacements, support reactions and member forces of plane frames and trusses.
It uses the direct stiffness method with Euler-Bernoulli beam elements.
It is for engineers and scientists who use consistent force and length units.
The model is linear elastic, small-displacement and plane (2-D). The package does no design checks.

## Install

```sh
pip install pyrmathframe
```

The package needs Python 3.11 or later.
The wheels are `cp311-abi3` wheels for Linux (x86_64 and aarch64, manylinux and musllinux),
macOS (x86_64 and arm64) and Windows (AMD64).
A wheel has no runtime dependency on another Python package.
Read the [install guide](https://github.com/ricemath/ricemath-frame/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-frame/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-frame/blob/main/docs/python-notes.md).

## Example

This call gives the fixed-end forces of a uniform load of −10 kN/m on a member of 4 m.

```python
import pyrmathframe

print(pyrmathframe.fef_uniform(-10.0, 4.0))
```

Output:

```text
(0.0, 20.0, 13.333333333333334, 0.0, 20.0, -13.333333333333334)
```

## What you can calculate

- Solve plane trusses: `truss_solve`, `truss_solve_imposed`, `bar_forces`, `bar_forces_imposed`.
- Solve plane frames: `frame_solve`, `frame_solve_prescribed`, `frame_solve_with_axial`,
  `frame_solve_p_delta`, `member_end_forces`.
- Element stiffness: `frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness`,
  `frame_local_geometric_stiffness`, `frame_global_geometric_stiffness`,
  `timoshenko_local_stiffness`, `timoshenko_global_stiffness`.
- End releases and springs: `released_local_stiffness`, `released_fixed_end`,
  `spring_local_stiffness`, `spring_fixed_end`.
- Fixed-end forces from member loads: `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple`,
  `fef_linear`, `fef_axial_uniform`, `fef_axial_point`, `fef_thermal`.
- Load projection: `local_load`, `projected_load`.
- Section forces and deflection: `section_forces`, `section_forces_point`, `section_forces_couple`,
  `section_forces_linear`, `section_deflection`, `section_deflection_point`,
  `section_deflection_couple`, `section_deflection_linear`.
- Helpers: `ldlt_solve`, `check_slices`, `work_len`.

Each function except `work_len` has a single precision form with the suffix `_f32`.
The [Python document](https://github.com/ricemath/ricemath-frame/blob/main/docs/python.md)
gives the arguments of each function.

## Errors and number types

A failed call raises a subclass of `FrameError`. Each class also derives from a standard class:

| Class | Also derives from |
| --- | --- |
| `FrameError` | `Exception` |
| `InvalidInputError` | `ValueError` |
| `UnstableError` | `ArithmeticError` |
| `NoValueError` | `ArithmeticError` |
| `NullPointerError` | `ValueError` |
| `PanicError` | `RuntimeError` |
| `UnknownError` | `RuntimeError` |
| `LibraryNotFoundError` | `OSError` |

The fields of a `FrameError` are `status`, `kind`, `kind_name`, `name`, `reason`, `position`,
`expected`, `found`, `index`, `expected_value` and `found_value`.

The inputs are Python floats. A function without a suffix calculates in f64.
A function with the suffix `_f32` calculates in f32.
Vectors and matrices are returned as tuples.
Output buffers (`work`, `disp`, `react`, `out`) are lists of floats that the call fills.
`work_len(n)` gives the length of `work` for `n` degrees of freedom.
A model is a dict with the keys `nodes`, `bars` (or `members`), `supports`, `loads` and `member_loads`.
`Release` is an `IntEnum` with `NEITHER`, `START`, `END` and `BOTH`.

## Accuracy

Each result has the bits of the Rust result in the same precision.
The Rust core is tested against mpmath at 60 digits and against independent numpy and scipy calculations.
The [validation report](https://github.com/ricemath/ricemath-frame/blob/main/docs/validation-report.json)
covers 21 mechanics functions, with 2,449 f64 rows and 2,353 f32 rows.

## Rust core

The package calls the Rust crate [`ricemath-frame`](https://crates.io/crates/ricemath-frame).
The wheel holds the compiled pyo3 module `pyrmathframe._native_pyo3`, which the package uses.
The wheel also holds the C library with its `ctypes` layer as the fallback.
The package loads the library from `RICEMATH_FRAME_LIB` when it is set, else from `pyrmathframe/_lib/`.

## Licence

`MIT OR Apache-2.0`
