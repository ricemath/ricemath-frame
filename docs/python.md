# Python package

## Install

```sh
pip install pyrmathframe
```

```python
import pyrmathframe
```

The PyPI package `pyrmathframe` needs Python 3.11 or later and no other package.
It calculates linear elastic plane mechanics: displacements, reactions and member forces, with no design checks.
The wheels are `cp311-abi3-<platform>` wheels, built with maturin.
`.github/workflows/wheels.yml` builds them for these platforms:

- Linux x86_64 and aarch64, manylinux and musllinux.
- macOS x86_64 and arm64.
- Windows AMD64.

The workflow runs the replay test on each wheel that the runner can install.

The wheel uses the compiled pyo3 module `pyrmathframe._native_pyo3`, which `import pyrmathframe` uses.
It also holds the `ctypes` layer with the C library in `pyrmathframe/_lib/`.
The package uses the `ctypes` layer when it cannot import the extension.

### Build from source

The build needs cargo and maturin. Run these commands from the root of the checkout:

```sh
cargo build --release -p ricemath-frame-capi
mkdir -p python/pyrmathframe/_lib
cp target/release/libricemath_frame_capi.so python/pyrmathframe/_lib/
cd python
maturin build --release --out ../target/wheels
```

On macOS the library file is `libricemath_frame_capi.dylib`. On Windows it is `ricemath_frame_capi.dll`.

## Call overhead: ctypes and pyo3

Both layers call the same Rust code, so the results have equal bits; only the call cost differs.
Measured with `timeit` (best of five runs of 200000 calls, Python 3.14, x86_64 Linux, release build):

| Call | pyo3 | ctypes |
| --- | --- | --- |
| `fef_uniform(6.0, 2.0)` | 0.64 us | 18.2 us |
| `frame_local_stiffness(2.0e8, 0.01, 1.0e-4, 5.0)` | 1.87 us | 27.3 us |

The pyo3 call is 15 to 28 times faster, because `ctypes` converts each argument and builds each
result object in Python code. For a whole model the solve time is larger than the call time.

## Why ctypes

The package binds the C library of [docs/c-api.md](c-api.md) with `ctypes`. It has no formula of
its own, so every result has the bits of the Rust result in the same
precision. Each public function has a name with the suffix `_f32` for the single precision call of
the C function.

## Setup

Build the C library, then put the package on the path:

```sh
cargo build --release -p ricemath-frame-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package looks for the library in three places, in this order: the full path in
`RICEMATH_FRAME_LIB` when it is set, then `pyrmathframe/_lib/` next to the package (an installed
wheel), then `target/release/libricemath_frame_capi.so` of the checkout (the platform name of the
shared library). When no library is found, the import raises `LibraryNotFoundError`, and the message
names all three places.

## API

Vectors and matrices are returned as tuples. Output buffers (`work`, `disp`, `react`, `out`) are
lists of floats that the call fills; `work_len(n)` gives the length of `work` for `n` degrees of
freedom. A model is a dict with the keys `nodes`, `bars` (or `members`), `supports`, `loads` and
`member_loads`, each a list of rows in the field order of the C struct. `Release` is an `IntEnum`
with `NEITHER`, `START`, `END` and `BOTH`. The type stub `python/pyrmathframe/__init__.pyi` gives
the signature of each function. `work_len` has one precision only.

| Function | Single precision | C function |
|---|---|---|
| `bar_forces` | `bar_forces_f32` | `rm_frame_bar_forces` |
| `bar_forces_imposed` | `bar_forces_imposed_f32` | `rm_frame_bar_forces_imposed` |
| `check_slices` | `check_slices_f32` | `rm_frame_check_slices` |
| `fef_axial_point` | `fef_axial_point_f32` | `rm_frame_fef_axial_point` |
| `fef_axial_uniform` | `fef_axial_uniform_f32` | `rm_frame_fef_axial_uniform` |
| `fef_couple` | `fef_couple_f32` | `rm_frame_fef_couple` |
| `fef_linear` | `fef_linear_f32` | `rm_frame_fef_linear` |
| `fef_partial_uniform` | `fef_partial_uniform_f32` | `rm_frame_fef_partial_uniform` |
| `fef_point` | `fef_point_f32` | `rm_frame_fef_point` |
| `fef_thermal` | `fef_thermal_f32` | `rm_frame_fef_thermal` |
| `fef_uniform` | `fef_uniform_f32` | `rm_frame_fef_uniform` |
| `frame_global_geometric_stiffness` | `frame_global_geometric_stiffness_f32` | `rm_frame_frame_global_geometric_stiffness` |
| `frame3d_rotation` | `frame3d_rotation_f32` | `rm_frame_frame3d_rotation` |
| `frame3d_local_stiffness` | `frame3d_local_stiffness_f32` | `rm_frame_frame3d_local_stiffness` |
| `frame3d_global_stiffness` | `frame3d_global_stiffness_f32` | `rm_frame_frame3d_global_stiffness` |
| `frame3d_amplify_p_delta_af` | `frame3d_amplify_p_delta_af_f32` | `rm_frame_frame3d_amplify_p_delta_af` |
| `frame3d_combine` | `frame3d_combine_f32` | `rm_frame_frame3d_combine` |
| `frame_global_stiffness` | `frame_global_stiffness_f32` | `rm_frame_frame_global_stiffness` |
| `frame_local_geometric_stiffness` | `frame_local_geometric_stiffness_f32` | `rm_frame_frame_local_geometric_stiffness` |
| `frame_local_stiffness` | `frame_local_stiffness_f32` | `rm_frame_frame_local_stiffness` |
| `frame_solve` | `frame_solve_f32` | `rm_frame_frame_solve` |
| `frame_solve_p_delta` | `frame_solve_p_delta_f32` | `rm_frame_frame_solve_p_delta` |
| `frame_solve_prescribed` | `frame_solve_prescribed_f32` | `rm_frame_frame_solve_prescribed` |
| `frame_solve_with_axial` | `frame_solve_with_axial_f32` | `rm_frame_frame_solve_with_axial` |
| `ldlt_solve` | `ldlt_solve_f32` | `rm_frame_ldlt_solve` |
| `band_from_dense` | `band_from_dense_f32` | `rm_frame_band_from_dense` |
| `band_ldlt_solve` | `band_ldlt_solve_f32` | `rm_frame_band_ldlt_solve` |
| `half_bandwidth` | `half_bandwidth_f32` | `rm_frame_half_bandwidth` |
| `inclined_restore` | `inclined_restore_f32` | `rm_frame_inclined_restore` |
| `inclined_restrain` | `inclined_restrain_f32` | `rm_frame_inclined_restrain` |
| `inclined_rotation` | `inclined_rotation_f32` | `rm_frame_inclined_rotation` |
| `local_load` | `local_load_f32` | `rm_frame_local_load` |
| `member_end_forces` | `member_end_forces_f32` | `rm_frame_member_end_forces` |
| `projected_load` | `projected_load_f32` | `rm_frame_projected_load` |
| `released_fixed_end` | `released_fixed_end_f32` | `rm_frame_released_fixed_end` |
| `released_local_stiffness` | `released_local_stiffness_f32` | `rm_frame_released_local_stiffness` |
| `section_deflection` | `section_deflection_f32` | `rm_frame_section_deflection` |
| `section_deflection_couple` | `section_deflection_couple_f32` | `rm_frame_section_deflection_couple` |
| `section_deflection_linear` | `section_deflection_linear_f32` | `rm_frame_section_deflection_linear` |
| `section_deflection_point` | `section_deflection_point_f32` | `rm_frame_section_deflection_point` |
| `section_forces` | `section_forces_f32` | `rm_frame_section_forces` |
| `section_forces_couple` | `section_forces_couple_f32` | `rm_frame_section_forces_couple` |
| `section_forces_linear` | `section_forces_linear_f32` | `rm_frame_section_forces_linear` |
| `section_forces_point` | `section_forces_point_f32` | `rm_frame_section_forces_point` |
| `spring_fixed_end` | `spring_fixed_end_f32` | `rm_frame_spring_fixed_end` |
| `spring_local_stiffness` | `spring_local_stiffness_f32` | `rm_frame_spring_local_stiffness` |
| `timoshenko_global_stiffness` | `timoshenko_global_stiffness_f32` | `rm_frame_timoshenko_global_stiffness` |
| `timoshenko_local_stiffness` | `timoshenko_local_stiffness_f32` | `rm_frame_timoshenko_local_stiffness` |
| `truss_global_stiffness` | `truss_global_stiffness_f32` | `rm_frame_truss_global_stiffness` |
| `truss_solve` | `truss_solve_f32` | `rm_frame_truss_solve` |
| `truss_solve_imposed` | `truss_solve_imposed_f32` | `rm_frame_truss_solve_imposed` |
| `work_len` | (none) | `rm_frame_work_len` |

A failed call raises a subclass of `FrameError`. Each error class also derives from a standard
class:

| Class | Also derives from | C error kind |
|---|---|---|
| `FrameError` | `Exception` | base class |
| `InvalidInputError` | `ValueError` | 1 |
| `UnstableError` | `ArithmeticError` | 2 |
| `NoValueError` | `ArithmeticError` | 3 |
| `NullPointerError` | `ValueError` | 4 |
| `PanicError` | `RuntimeError` | 5 |
| `UnknownError` | `RuntimeError` | any other kind |
| `BadStdDevError` | `ValueError` | 7 (a `std_dev` is negative, infinite or NaN) |
| `BadCorrelationError` | `ValueError` | 8 (the correlation of the inputs is not valid) |
| `UnavailableError` | `ArithmeticError` | 9 (every output has no correct `std_dev`) |
| `LibraryNotFoundError` | `OSError` | no C call (the import failed) |

The enum `Release` (`IntEnum`) is the other public class; it holds the release codes of the C
library:

| Class | Also derives from | C constants |
|---|---|---|
| `Release` | `enum.IntEnum` | `RM_FRAME_RELEASE_NEITHER` to `RM_FRAME_RELEASE_BOTH` (0 to 3) |

The classes for numbers with an uncertainty (see the section below) are:

| Class | Base | Use |
|---|---|---|
| `NearLimitWarning` | `UserWarning` | An input is within 2 standard deviations of the end of its range. |
| `UncertainResult` | `object` | The result of a call with an uncertain input; `unavailable` maps a field to its reason. |

The fields of a `FrameError` copy the status code and the detail struct of the C call: `status`,
`kind`, `kind_name`, `name` (the field name), `reason`, `position` (the argument position, or
`None`), `expected`, `found`, `index`, `expected_value` and `found_value` (each `None` when the
detail does not set it).

## Numbers with an uncertainty

This section is for people who have a measured number, a value and its standard deviation. Plain calls do not change: a call with plain numbers has the same signature, the same result and the same errors as before.

To add an uncertainty, pass an object that has the attributes `nominal` and `std_dev` (for example `pyrmathuncertain.Uncertain`) in place of the number. The package does not import that library and does not depend on it.

```python
import pyrmathframe as pf

plain = pf.fef_uniform(2.0, 5.0)  # plain call
measured = pf.fef_uniform(Uncertain(2.0, 0.1), 5.0)  # the same call with one uncertain input
```

- The value of each result field has the same bits as the plain result.
- The result is made with the operators of your objects, so the correlation of one input that you use in two calls is kept.
- An input within 2 standard deviations of the end of its range gives the full result and a `NearLimitWarning` (a `UserWarning`) that names the input.
- A field that has no correct standard deviation is `None`, and the result has `unavailable`, a dict from the field to the reason. Printing the result shows it.
- A negative, infinite or NaN `std_dev` raises `BadStdDevError`, which names the input.
- Arrays of the batch functions do not take uncertain numbers.

## Threads

The calls may run in separate threads. The C library has no state, each call makes its own detail
struct, and `ctypes` releases the interpreter lock during a foreign call. The caller owns the
buffers: use separate writable buffers in each thread. The test `python/tests/test_threads.py` runs
every function of the fixture rows from 8 threads, 4 times, and compares each result with the serial
run.

## Equal bits

The test `python/tests/test_replay.py` replays every row of the native fixture results through the
package. The result bits, the status codes and the detail field names equal those of the Rust core,
in f64 and in f32.

## Example

The script [python/examples/example.py](../python/examples/example.py) imports the package and `sys`
only. It prints the same lines as the C example, in the same formats. The test
`python/tests/test_example.py` runs it and compares its output with this block, copied from a run,
and this block with the block of [docs/c-api.md](c-api.md):

<!-- expected output of python/examples/example.py -->
```text
disp 0 0 5.83333333333333e-05 0 0.000102404426949529 -8.45446758069887e-05
react -10 2.5 -0 17.5 -0 0
bar forces 11.6666666666667 -21.0323824402066 -3.00462606288666
fef_uniform 0 -20 -13.3333333333333 0 -20 13.3333333333333
fef_uniform_f32 0 -20 -13.3333 0 -20 13.3333
unsupported 2 2 unstable index 3
```
