# pyrmathframe: notes for Python users

## Number types

Give numbers as `float` or `int`. A function without a suffix calculates in f64.
A function with the suffix `_f32` rounds each input to f32 and calculates in f32.
Each calculated value is a Python `float`. `work_len` has no `_f32` form.

```python
import pyrmathframe

print(pyrmathframe.fef_uniform(-10, 4))
print(pyrmathframe.fef_uniform_f32(-10, 4))
```

## Sequences and buffers

An input sequence can be a `list`, a `tuple`, an `array.array` or a `memoryview`.
The pyo3 module reads a C-contiguous buffer of the matching precision through the buffer protocol.
It reads other objects item by item. The package does not need NumPy.
A point has 2 values and an end-force vector has 6 values.
A wrong length of these raises `ValueError`, not `FrameError`.

```python
import array

import pyrmathframe

assert pyrmathframe.ldlt_solve(array.array("d", [2.0]), [4.0]) == (2.0,)
```

## Output lists

The solve and force functions write into `work`, `disp`, `react`, `axial` or `out`.
Give a `list` of floats with the correct length for each output.
`work_len(n)` gives the length of `work` for `n` degrees of freedom.
`member_end_forces` writes six values for each member into one flat list.
`ldlt_solve` does not change its inputs. It returns the solution as a tuple.

## Models

A model is a `dict` with the keys `nodes`, `supports` and `loads`.
A truss also has `bars`. A frame also has `members` and `member_loads`.
Each value is a list of rows, in the field order of the C structure.

```python
import pyrmathframe

truss = {
    "nodes": [(0.0, 0.0), (1.0, 0.0)],
    "bars": [(0, 1, 100.0, 1.0)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(1, (10.0, 0.0, 0.0))],
}
n = 4
work = [0.0] * pyrmathframe.work_len(n)
disp, react = [0.0] * n, [0.0] * n
pyrmathframe.truss_solve(truss, work, disp, react)
print(disp, react)
```

## NaN and infinity

An input that is NaN or infinite raises `InvalidInputError`.
A result that is not a finite number raises `NoValueError`.

```python
import math

import pyrmathframe

try:
    pyrmathframe.fef_uniform(math.nan, 4.0)
except pyrmathframe.InvalidInputError as error:
    print(error.name, error.reason)
```

## Errors

A failed calculation raises a subclass of `FrameError`.
The C status kind selects the class.

| Python class | Also derives from | C status kind | Rust error |
| --- | --- | --- | --- |
| `InvalidInputError` | `ValueError` | 1 | `Error::InvalidInput` |
| `UnstableError` | `ArithmeticError` | 2 | `Error::Unstable` |
| `NoValueError` | `ArithmeticError` | 3 | `Error::NoValue` |
| `NullPointerError` | `ValueError` | 4 | none |
| `PanicError` | `RuntimeError` | 5 | none |
| `UnknownError` | `RuntimeError` | other | other |

The fields are `status`, `kind`, `kind_name`, `name`, `reason`, `position`, `expected`, `found`,
`index`, `expected_value` and `found_value`.
For `UnstableError`, `index` is the degree of freedom.
`LibraryNotFoundError` derives from `OSError` and occurs at import.

## Keyword arguments

You can give each argument by position or by name. No argument has a default value.

```python
import pyrmathframe

print(pyrmathframe.fef_uniform(w=-10.0, l=4.0))
```

## Threads and the GIL

The pyo3 module releases the GIL while it calculates a result or solves a model.
`ctypes` also releases the GIL during a call to the C library.
You can call the functions from more than one thread.
Use separate output lists in each thread.

## pyo3 module or ctypes layer

The package uses the compiled pyo3 module `pyrmathframe._native_pyo3` when it can import it.
If it cannot, it uses the `ctypes` layer. Both give results with the same bits.
Both need the C library, because the import reads the version from it.

```python
import sys

import pyrmathframe

backend = "pyo3" if "pyrmathframe._native_pyo3" in sys.modules else "ctypes"
print(backend, pyrmathframe.__version__)
```

## Differences from the Rust API

- All functions are in one namespace, `pyrmathframe`, not in Rust modules.
- The suffix `_f32` selects the precision. Rust selects it with the number type.
- A failed call raises an exception. Rust returns a `Result`.
- Vectors are tuples and matrices are tuples of tuples.
- A model is a `dict`, not a `Truss` or `Frame` structure.
- `section_deflection_linear` takes `load` as four values: `w1`, `w2`, `a` and `b`.
- A release code is an `int` or a member of the `IntEnum` `Release`.
- `frame_solve_p_delta` returns the number of iterations.

The package uses no fixed unit system. Use consistent force and length units.

## Equal bits

Each result has the bits of the Rust result in the same precision.
The test `python/tests/test_replay.py` compares results and errors with the Rust core.

## Source package and free-threaded Python

The source package holds the Rust sources of the core crate, of `capi/` and of `python/pyo3/`, and no built C library: the pyo3 module file holds the C functions (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads them from that file when no other library is found.
Free-threaded Python (3.14t) cannot use the abi3 wheels, so its wheels are built with `--no-default-features --features free-threaded`, and the module then declares that it does not need the GIL.
Both are built by `.github/workflows/wheels.yml` (the jobs `sdist` and `freethreaded`) and are uploaded under names that start with `extra-`, so the job `publish` does not take them.
