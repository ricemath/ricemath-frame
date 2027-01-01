# pyrmathframe

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

This page is for people who write Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathframe
```

Then import the package:

```python
import pyrmathframe
```

- The package needs Python 3.11 or later.
- Wheels (ready-made packages) exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel needs no other Python package.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (the platforms above) | wheel | on PyPI |
| Other platforms that have Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel without abi3 | built on release tags, not on PyPI yet |
- Read the [install guide](https://github.com/ricemath/ricemath-frame/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-frame/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-frame/blob/main/docs/python-notes.md).
- Build details and thread use are in the [Python document](https://github.com/ricemath/ricemath-frame/blob/main/docs/python.md).

## Quick start

A truss is a structure of straight bars. This program solves a truss of three bars. The length unit is metre, the force unit is kilonewton, and the modulus of elasticity is in kN/m². It prints how far each node moves and the force of each support.

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
    "bars": [(0, 1, 2.0e8, 0.004), (1, 2, 2.0e8, 0.004), (0, 2, 2.0e8, 0.004)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(2, (10.0, -20.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.truss_solve(model, work, disp, react)
print("movement of each node:", [round(v, 6) for v in disp])
print("support forces:", [round(v, 3) for v in react])
```

Output:

```text
movement of each node: [0.0, 0.0, 5.8e-05, 0.0, 0.000102, -8.5e-05]
support forces: [-10.0, 2.5, -0.0, 17.5, -0.0, 0.0]
```

This program removes the supports. The truss then is a mechanism, so the call raises an error that the program catches.

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
    "bars": [(0, 1, 2.0e8, 0.004), (1, 2, 2.0e8, 0.004), (0, 2, 2.0e8, 0.004)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(2, (10.0, -20.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
model["supports"] = []
try:
    pf.truss_solve(model, work, disp, react)
except pf.FrameError as error:
    print("error:", error.kind_name, "at degree of freedom", error.index)
```

Output:

```text
error: unstable at degree of freedom 3
```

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

## Functions

Each function has its own section below. Select a name to go to its section. Each function also has a single precision form with the suffix `_f32`, except `work_len`.

| Function | Group | What it does |
| --- | --- | --- |
| [`work_len`](#work_len) | Set up and check | Tells you how much work space the solvers need. |
| [`check_slices`](#check_slices) | Set up and check | Checks the lengths of the lists before a solve. |
| [`ldlt_solve`](#ldlt_solve) | Set up and check | Solves a set of linear equations with a symmetric matrix. |
| [`inclined_rotation`](#inclined_rotation) | Inclined supports and band | Gives the matrix for an inclined support. |
| [`inclined_restrain`](#inclined_restrain) | Inclined supports and band | Turns one node of a system to an inclined support. |
| [`inclined_restore`](#inclined_restore) | Inclined supports and band | Turns the values of one node back to the global axes. |
| [`half_bandwidth`](#half_bandwidth) | Inclined supports and band | Finds the half-bandwidth of a matrix. |
| [`band_from_dense`](#band_from_dense) | Inclined supports and band | Copies the band of a matrix into compact storage. |
| [`band_ldlt_solve`](#band_ldlt_solve) | Inclined supports and band | Solves a set of equations with a band matrix. |
| [`frame_local_stiffness`](#frame_local_stiffness) | Stiffness of one member | Tells you how stiff one beam is, in the axes of the beam. |
| [`frame_global_stiffness`](#frame_global_stiffness) | Stiffness of one member | Tells you how stiff one beam is, when it lies at any angle in the structure. |
| [`truss_global_stiffness`](#truss_global_stiffness) | Stiffness of one member | Tells you how stiff one truss bar is, when it lies at any angle. |
| [`released_local_stiffness`](#released_local_stiffness) | Stiffness of one member | Tells you how stiff a beam is when one or both ends have a hinge. |
| [`spring_local_stiffness`](#spring_local_stiffness) | Stiffness of one member | Tells you how stiff a beam is when each end joins its neighbour through a turn spring. |
| [`timoshenko_local_stiffness`](#timoshenko_local_stiffness) | Stiffness of one member | Tells you how stiff one beam is when you include the shear bend of a deep beam. |
| [`timoshenko_global_stiffness`](#timoshenko_global_stiffness) | Stiffness of one member | Tells you how stiff one deep beam is, with shear bend, when it lies at any angle. |
| [`frame_local_geometric_stiffness`](#frame_local_geometric_stiffness) | Stiffness of one member | Tells you how an axial force changes the stiffness of a beam. |
| [`frame_global_geometric_stiffness`](#frame_global_geometric_stiffness) | Stiffness of one member | Tells you how an axial force changes the stiffness of a beam that lies at any angle. |
| [`fef_uniform`](#fef_uniform) | Loads on one member | Tells you the end forces of a beam that carries an even load along its whole length. |
| [`fef_partial_uniform`](#fef_partial_uniform) | Loads on one member | Tells you the end forces of a beam when an even load covers only a part of it. |
| [`fef_point`](#fef_point) | Loads on one member | Tells you the end forces of a beam that carries one force at one place. |
| [`fef_couple`](#fef_couple) | Loads on one member | Tells you the end forces of a beam that carries one turning force at one place. |
| [`fef_linear`](#fef_linear) | Loads on one member | Tells you the end forces of a beam that carries a load that grows or falls in a straight line. |
| [`fef_axial_uniform`](#fef_axial_uniform) | Loads on one member | Tells you the end forces of a beam that carries an even load along its own axis. |
| [`fef_axial_point`](#fef_axial_point) | Loads on one member | Tells you the end forces of a beam that carries one push or pull along its axis at one place. |
| [`fef_thermal`](#fef_thermal) | Loads on one member | Tells you the end forces that heat puts into a beam that cannot grow or bend. |
| [`released_fixed_end`](#released_fixed_end) | Loads on one member | Changes the end forces of a load when a member has a hinge. |
| [`spring_fixed_end`](#spring_fixed_end) | Loads on one member | Changes the end forces of a load when the ends of a member join through turn springs. |
| [`local_load`](#local_load) | Loads in other directions | Turns a load that you know in global directions into the directions along and across a member. |
| [`projected_load`](#projected_load) | Loads in other directions | Turns a vertical load that is given for each horizontal length into a load for each member length. |
| [`truss_solve`](#truss_solve) | Solve a model | Tells you how a whole truss moves under its loads, and what force each support gives. |
| [`bar_forces`](#bar_forces) | Solve a model | Tells you the pull or push in each bar of a truss after you solved it. |
| [`truss_solve_imposed`](#truss_solve_imposed) | Solve a model | Tells you how a truss moves when some bars start longer or shorter (for example from heat) and when a support moves. |
| [`bar_forces_imposed`](#bar_forces_imposed) | Solve a model | Tells you the pull or push in each bar of a truss after `truss_solve_imposed`. |
| [`frame_solve`](#frame_solve) | Solve a model | Tells you how a whole frame moves under its loads, and what force and moment each support gives. |
| [`member_end_forces`](#member_end_forces) | Solve a model | Tells you the forces at both ends of each member after you solved a frame. |
| [`frame_solve_with_axial`](#frame_solve_with_axial) | Solve a model | Tells you how a frame moves when you give the axial force of each member. |
| [`frame_solve_p_delta`](#frame_solve_p_delta) | Solve a model | Tells you how a frame moves when its own axial forces change its stiffness. |
| [`frame_solve_prescribed`](#frame_solve_prescribed) | Solve a model | Tells you how a frame moves when a support moves by a known amount, for example a settlement. |
| [`section_forces`](#section_forces) | Results along a member | Tells you the axial force, shear force and moment at one place along a member. |
| [`section_forces_point`](#section_forces_point) | Results along a member | Tells you the axial force, shear force and moment at one place along a member that carries one point force. |
| [`section_forces_couple`](#section_forces_couple) | Results along a member | Tells you the axial force, shear force and moment at one place along a member that carries one turning force (a couple). |
| [`section_forces_linear`](#section_forces_linear) | Results along a member | Tells you the axial force, shear force and moment at one place along a member that carries a load that grows or falls in a straight line. |
| [`section_deflection`](#section_deflection) | Results along a member | Tells you how far a member bends at one place along its length. |
| [`section_deflection_point`](#section_deflection_point) | Results along a member | Tells you how far a member bends at one place along its length when it carries one point force. |
| [`section_deflection_couple`](#section_deflection_couple) | Results along a member | Tells you how far a member bends at one place along its length when it carries one turning force (a couple). |
| [`section_deflection_linear`](#section_deflection_linear) | Results along a member | Tells you how far a member bends at one place along its length when it carries a load that grows or falls in a straight line. |
| [`frame3d_rotation`](#frame3d_rotation) | 3-D frame | Tells you how the axes of a 3-D member lie in the axes of the structure. |
| [`frame3d_local_stiffness`](#frame3d_local_stiffness) | 3-D frame | Tells you how stiff one 3-D beam is, in the axes of the beam. |
| [`frame3d_global_stiffness`](#frame3d_global_stiffness) | 3-D frame | Tells you how stiff one 3-D beam is, when it lies at any angle in the structure. |
| [`frame3d_amplify_p_delta_af`](#frame3d_amplify_p_delta_af) | 3-D frame | Tells you how much a sway result grows when the axial force of a member makes the frame softer. |
| [`frame3d_combine`](#frame3d_combine) | 3-D frame | Adds result lists together, each times a factor you give. |

### `work_len`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

- **Call:** `work_len(n: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | number of degrees of freedom (2 for each truss node, 3 for each frame node) | ≥ 0 |

- **Result:** `int`, unit: count. The length that `work` needs: `n * (n + 1)`.
- **Errors:** none for a count of 0 or more.
- **Example:**

```python
import pyrmathframe as pf

print(pf.work_len(6))
```

Output:

```text
42
```

- **Method:** It multiplies `n` by `n + 1`.

### `check_slices`

**In plain words:** Checks the lengths of the lists before a solve. Use it to find a wrong list length early.

- **Call:** `check_slices(n: int, work: int, disp: int, react: int) -> None`
- **Single precision:** `check_slices_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | number of degrees of freedom (2 for each truss node, 3 for each frame node) | ≥ 0 |
  | `work` | `int` | count | length of your `work` list | ≥ `work_len(n)` |
  | `disp` | `int` | count | length of your `disp` list | equal to `n` |
  | `react` | `int` | count | length of your `react` list | equal to `n` |

- **Result:** `None`. Nothing when the lengths are right.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
- **Example:**

```python
import pyrmathframe as pf

pf.check_slices(6, 42, 6, 6)
print("lengths are right")
```

Output:

```text
lengths are right
```

- **Method:** It compares each length with the length that the solver needs.

### `ldlt_solve`

**In plain words:** Solves a set of linear equations with a symmetric matrix. Use it for a system that you build yourself. For a model, use `truss_solve` or `frame_solve`.

- **Call:** `ldlt_solve(a: Sequence[float], b: Sequence[float]) -> Vector`
- **Single precision:** `ldlt_solve_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Sequence[float]` | none | the matrix `A`, row by row (symmetric, positive definite) | at least `n × n` values; the call reads the lower triangle |
  | `b` | `Sequence[float]` | none | the right side `b`; `n` is its length | finite values |

- **Result:** `Vector`, unit: none. A tuple of floats: the solution `x` of `A x = b`, one value for each row. The call does not change your input lists.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

print(pf.ldlt_solve([4.0, 2.0, 2.0, 3.0], [6.0, 5.0]))
```

Output:

```text
(1.0, 1.0)
```

- **Method:** It splits the matrix into `L D Lᵀ` and solves by substitution.

### `inclined_rotation`

**In plain words:** Gives the 3 × 3 matrix that turns the axes of one node to the axes of an inclined support.

- **Call:** `inclined_rotation(cos: float, sin: float) -> Matrix`
- **Single precision:** `inclined_rotation_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cos` | `float` | none | cosine of the angle of the surface | finite; `cos² + sin² = 1` within 64 eps |
  | `sin` | `float` | none | sine of the angle of the surface | finite; `cos² + sin² = 1` within 64 eps |

- **Result:** `Matrix`, unit: none. A tuple of three rows of three floats.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits (`cos` names the pair when it is not a unit pair). `error.name` names the input and `error.reason` gives the cause. Correct that input.
- **Example:**

```python
import pyrmathframe as pf

print(pf.inclined_rotation(0.6, 0.8))
```

Output:

```text
((0.6, 0.8, 0.0), (-0.8, 0.6, 0.0), (0.0, 0.0, 1.0))
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.inclined_rotation(Uncertain(0.6, 0.01), 0.8)
value = result[0][0]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
0.6 0.01
```

- **Method:** It builds the rotation of the plane and keeps the third value.

### `inclined_restrain`

**In plain words:** Turns one node of a system to the axes of an inclined support and fixes the local y direction. Use it after you build the matrix and before `ldlt_solve`.

- **Call:** `inclined_restrain(k: Sequence[float], f: Sequence[float], node: int, cos: float, sin: float) -> tuple[Vector, Vector]`
- **Single precision:** `inclined_restrain_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `Sequence[float]` | units of the matrix | the matrix, row by row, both triangles | at least `n × n` values |
  | `f` | `Sequence[float]` | units of the load | the load; `n` is its length | a multiple of 3 |
  | `node` | `int` | none | the node, counted from 0 | not negative; `3 × node + 3` is at most the number of values |
  | `cos` | `float` | none | cosine of the angle of the surface | finite; `cos² + sin² = 1` within 64 eps |
  | `sin` | `float` | none | sine of the angle of the surface | finite; `cos² + sin² = 1` within 64 eps |

- **Result:** A tuple `(k, f)` of two tuples of floats: the new matrix and the new load. The call does not change your input lists.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits (`cos`, `k`, `node`). `error.name` names the input and `error.reason` gives the cause. Correct that input.
- **Example:**

```python
import pyrmathframe as pf

k = [10.0, 0.0, 0.0, 0.0, 20.0, 0.0, 0.0, 0.0, 5.0]
f = [7.0, 0.0, 0.0]
k, f = pf.inclined_restrain(k, f, 0, 0.6, 0.8)
print(k)
print(f)
```

Output:

```text
(16.4, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 5.0)
(4.2, 0.0, 0.0)
```

- **Method:** It rotates the rows and the columns of the node, then sets the local y row, column and load to the unit pair.

### `inclined_restore`

**In plain words:** Turns the values of one node from the axes of an inclined support back to the global axes. Use it on the result of `ldlt_solve`.

- **Call:** `inclined_restore(v: Sequence[float], node: int, cos: float, sin: float) -> Vector`
- **Single precision:** `inclined_restore_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `v` | `Sequence[float]` | units of the values | the values of all nodes | a multiple of 3 values |
  | `node` | `int` | none | the node, counted from 0 | not negative; `3 × node + 3` is at most the number of values |
  | `cos` | `float` | none | cosine of the angle of the surface | finite; `cos² + sin² = 1` within 64 eps |
  | `sin` | `float` | none | sine of the angle of the surface | finite; `cos² + sin² = 1` within 64 eps |

- **Result:** `Vector`. A tuple of floats: the new values. The call does not change your input list.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits (`cos`, `node`). `error.name` names the input and `error.reason` gives the cause. Correct that input.
- **Example:**

```python
import pyrmathframe as pf

print(pf.inclined_restore([1.0, 0.0, 0.0], 0, 0.6, 0.8))
```

Output:

```text
(0.6, 0.8, 0.0)
```

- **Method:** It multiplies the node values by the transpose of the rotation.

### `half_bandwidth`

**In plain words:** Finds how far the non-zero values of a matrix are from the diagonal. Use it to choose `bw` for `band_from_dense`.

- **Call:** `half_bandwidth(a: Sequence[float], n: int) -> int`
- **Single precision:** `half_bandwidth_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Sequence[float]` | units of the matrix | the matrix, row by row | at least `n × n` values |
  | `n` | `int` | none | the number of rows | not negative |

- **Result:** `int`, unit: none. The half-bandwidth: 0 for a diagonal matrix.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits (`a`). `error.name` names the input and `error.reason` gives the cause. Correct that input.
- **Example:**

```python
import pyrmathframe as pf

print(pf.half_bandwidth([2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0], 3))
```

Output:

```text
1
```

- **Method:** It scans the lower triangle for the non-zero value that is farthest from the diagonal.

### `band_from_dense`

**In plain words:** Copies the lower band of a matrix into the compact storage of `band_ldlt_solve`.

- **Call:** `band_from_dense(a: Sequence[float], n: int, bw: int) -> Vector`
- **Single precision:** `band_from_dense_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Sequence[float]` | units of the matrix | the matrix, row by row | at least `n × n` values |
  | `n` | `int` | none | the number of rows | not negative |
  | `bw` | `int` | none | the half-bandwidth, from `half_bandwidth` | not negative |

- **Result:** `Vector`. A tuple of `n × (bw + 1)` floats, row by row: the diagonal and `bw` values to its left. The call does not change your input list.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits (`a`, `band`). `error.name` names the input and `error.reason` gives the cause. Correct that input.
- **Example:**

```python
import pyrmathframe as pf

print(pf.band_from_dense([2.0, -1.0, -1.0, 2.0], 2, 1))
```

Output:

```text
(2.0, 0.0, 2.0, -1.0)
```

- **Method:** It copies the diagonal and `bw` lower diagonals of each row, and fills the rest with zeros.

### `band_ldlt_solve`

**In plain words:** Solves a set of linear equations with a symmetric positive definite band matrix. It is faster than `ldlt_solve` for a long band.

- **Call:** `band_ldlt_solve(band: Sequence[float], bw: int, b: Sequence[float]) -> Vector`
- **Single precision:** `band_ldlt_solve_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `band` | `Sequence[float]` | units of the matrix | the band, from `band_from_dense` | at least `n × (bw + 1)` values |
  | `bw` | `int` | none | the half-bandwidth | not negative |
  | `b` | `Sequence[float]` | units of the load | the right side; `n` is its length | finite values |

- **Result:** `Vector`. A tuple of floats: the solution `x`. The call does not change your input lists.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits (`band`). `error.name` names the input and `error.reason` gives the cause. Correct that input.
  - `UnstableError` (also an `ArithmeticError`): the system is a mechanism and has no answer. `error.index` is the degree of freedom that failed. Add supports.
- **Example:**

```python
import pyrmathframe as pf

print(pf.band_ldlt_solve([2.0, 0.0, 2.0, -1.0], 1, [1.0, 1.0]))
```

Output:

```text
(1.0, 1.0)
```

- **Method:** It splits the band into `L D Lᵀ` inside the band and solves by substitution.

### `frame_local_stiffness`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

- **Call:** `frame_local_stiffness(e: float, a: float, i: float, l: float) -> Matrix`
- **Single precision:** `frame_local_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[u1, v1, θ1, u2, v2, θ2]`: along, across and turn at the start end, then at the end. The axes are the local axes of the member.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.frame_local_stiffness(2.0e8, 0.01, 8.0e-5, 4.0)[1]])
```

Output:

```text
[0.0, 3000.0, 6000.0, 0.0, -3000.0, 6000.0]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.frame_local_stiffness(Uncertain(2.0e8, 1.0e6), 0.01, 8.0e-5, 4.0)
value = result[1][1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
3000.0 15.0
```

- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### `frame_global_stiffness`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

- **Call:** `frame_global_stiffness(e: float, a: float, i: float, start: Point, end: Point) -> Matrix`
- **Single precision:** `frame_global_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `start` | `Sequence[float]` | length | start point `[x, y]` | two finite values; not equal to `end` |
  | `end` | `Sequence[float]` | length | end point `[x, y]` | two finite values; not equal to `start` |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[x1, y1, θ1, x2, y2, θ2]`: right, up and turn at the start end, then at the end. The axes are the global axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print(
    [round(v, 3) for v in pf.frame_global_stiffness(2.0e8, 0.01, 8.0e-5, [0.0, 0.0], [3.0, 4.0])[0]]
)
```

Output:

```text
[144983.04, 191262.72, -3072.0, -144983.04, -191262.72, -3072.0]
```

- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### `truss_global_stiffness`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

- **Call:** `truss_global_stiffness(e: float, a: float, start: Point, end: Point) -> Matrix`
- **Single precision:** `truss_global_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `start` | `Sequence[float]` | length | start point `[x, y]` | two finite values; not equal to `end` |
  | `end` | `Sequence[float]` | length | end point `[x, y]` | two finite values; not equal to `start` |

- **Result:** `Matrix`, unit: force/length. A tuple of 4 rows. Each row is a tuple of 4 floats. The order is `[x1, y1, x2, y2]`. The axes are the global axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.truss_global_stiffness(2.0e8, 0.01, [0.0, 0.0], [3.0, 4.0])[0]])
```

Output:

```text
[144000.0, 192000.0, -144000.0, -192000.0]
```

- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### `released_local_stiffness`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

- **Call:** `released_local_stiffness(e: float, a: float, i: float, l: float, release: int) -> Matrix`
- **Single precision:** `released_local_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `l` | `float` | length | member length | finite, > 0 |
  | `release` | `int` | none | which ends are hinges: `Release.NEITHER` (0), `START` (1), `END` (2) or `BOTH` (3) | 0 to 3 |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[u1, v1, θ1, u2, v2, θ2]`: along, across and turn at the start end, then at the end. The axes are the local axes of the member.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print(
    [round(v, 3) for v in pf.released_local_stiffness(2.0e8, 0.01, 8.0e-5, 4.0, pf.Release.BOTH)[1]]
)
```

Output:

```text
[0.0, -0.0, 0.0, 0.0, 0.0, 0.0]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.released_local_stiffness(Uncertain(2.0e8, 1.0e6), 0.01, 8.0e-5, 4.0, pf.Release.BOTH)
value = result[0][0]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
500000.0 2500.0
```

- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### `spring_local_stiffness`

**In plain words:** Tells you how stiff a beam is when each end joins its neighbour through a turn spring. A spring of 0 is a hinge. A very stiff spring is a rigid joint.

- **Call:** `spring_local_stiffness(e: float, a: float, i: float, l: float, k1: float, k2: float) -> Matrix`
- **Single precision:** `spring_local_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `l` | `float` | length | member length | finite, > 0 |
  | `k1` | `float` | force·length/radian | turn spring at the start end | finite, ≥ 0 (0 is a hinge) |
  | `k2` | `float` | force·length/radian | turn spring at the end end | finite, ≥ 0 (0 is a hinge) |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[u1, v1, θ1, u2, v2, θ2]`: along, across and turn at the start end, then at the end. The axes are the local axes of the member.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.spring_local_stiffness(2.0e8, 0.01, 8.0e-5, 4.0, 1.0e4, 1.0e4)[1]])
```

Output:

```text
[0.0, 882.353, 1764.706, 0.0, -882.353, 1764.706]
```

- **Method:** It removes the two end turns by static condensation, with the end springs added to the turn stiffness.

### `timoshenko_local_stiffness`

**In plain words:** Tells you how stiff one beam is when you include the shear bend of a deep beam. Use it for short, deep members.

- **Call:** `timoshenko_local_stiffness(e: float, g: float, a: float, a_shear: float, i: float, l: float) -> Matrix`
- **Single precision:** `timoshenko_local_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `g` | `float` | force/length² | shear modulus | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `a_shear` | `float` | length² | shear area of the cross-section | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[u1, v1, θ1, u2, v2, θ2]`: along, across and turn at the start end, then at the end. The axes are the local axes of the member.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print(
    [round(v, 3) for v in pf.timoshenko_local_stiffness(2.0e8, 8.0e7, 0.01, 0.005, 8.0e-5, 4.0)[1]]
)
```

Output:

```text
[0.0, 2912.621, 5825.243, 0.0, -2912.621, 5825.243]
```

- **Method:** It builds the Timoshenko beam matrix, which adds a shear term to the Euler-Bernoulli bending terms.

### `timoshenko_global_stiffness`

**In plain words:** Tells you how stiff one deep beam is, with shear bend, when it lies at any angle. You give the two end points of the beam.

- **Call:** `timoshenko_global_stiffness(e: float, g: float, a: float, a_shear: float, i: float, start: Point, end: Point) -> Matrix`
- **Single precision:** `timoshenko_global_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `g` | `float` | force/length² | shear modulus | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `a_shear` | `float` | length² | shear area of the cross-section | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `start` | `Sequence[float]` | length | start point `[x, y]` | two finite values; not equal to `end` |
  | `end` | `Sequence[float]` | length | end point `[x, y]` | two finite values; not equal to `start` |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[x1, y1, θ1, x2, y2, θ2]`: right, up and turn at the start end, then at the end. The axes are the global axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print(
    [
        round(v, 3)
        for v in pf.timoshenko_global_stiffness(
            2.0e8, 8.0e7, 0.01, 0.005, 8.0e-5, [0.0, 0.0], [4.0, 0.0]
        )[0]
    ]
)
```

Output:

```text
[500000.0, 0.0, -0.0, -500000.0, -0.0, -0.0]
```

- **Method:** It builds the local Timoshenko matrix and turns it into global axes with the angle of the beam.

### `frame_local_geometric_stiffness`

**In plain words:** Tells you how an axial force changes the stiffness of a beam. A pull makes the beam stiffer. A push makes it softer. Use it for second-order (P-delta) work.

- **Call:** `frame_local_geometric_stiffness(n: float, l: float) -> Matrix`
- **Single precision:** `frame_local_geometric_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | force | axial force in the member; tension is positive | finite |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[u1, v1, θ1, u2, v2, θ2]`: along, across and turn at the start end, then at the end. The axes are the local axes of the member.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.frame_local_geometric_stiffness(30.0, 2.0)[1]])
```

Output:

```text
[0.0, 18.0, 3.0, 0.0, -18.0, 3.0]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.frame_local_geometric_stiffness(Uncertain(30.0, 1.0), 2.0)
value = result[1][1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
18.0 0.6
```

- **Method:** It builds the consistent geometric stiffness matrix with the factor `n/(30 l)`.

### `frame_global_geometric_stiffness`

**In plain words:** Tells you how an axial force changes the stiffness of a beam that lies at any angle. You give the two end points of the beam.

- **Call:** `frame_global_geometric_stiffness(n: float, start: Point, end: Point) -> Matrix`
- **Single precision:** `frame_global_geometric_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | force | axial force in the member; tension is positive | finite |
  | `start` | `Sequence[float]` | length | start point `[x, y]` | two finite values; not equal to `end` |
  | `end` | `Sequence[float]` | length | end point `[x, y]` | two finite values; not equal to `start` |

- **Result:** `Matrix`, unit: force/length. A tuple of 6 rows. Each row is a tuple of 6 floats. The order is `[x1, y1, θ1, x2, y2, θ2]`: right, up and turn at the start end, then at the end. The axes are the global axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.frame_global_geometric_stiffness(30.0, [0.0, 0.0], [0.0, 2.0])[0]])
```

Output:

```text
[18.0, -0.0, -3.0, -18.0, 0.0, -3.0]
```

- **Method:** It builds the local geometric stiffness and turns it into global axes with the angle of the beam.

### `fef_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

- **Call:** `fef_uniform(w: float, l: float) -> Vector`
- **Single precision:** `fef_uniform_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | `float` | force/length | even transverse load for each length | finite |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_uniform(-10.0, 4.0)])
```

Output:

```text
[0.0, 20.0, 13.333, 0.0, 20.0, -13.333]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_uniform(Uncertain(-10.0, 0.5), 4.0)
value = result[1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
20.0 1.0
```

- **Method:** It uses the closed formula for a beam with both ends held.

### `fef_partial_uniform`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

- **Call:** `fef_partial_uniform(w: float, a: float, b: float, l: float) -> Vector`
- **Single precision:** `fef_partial_uniform_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | `float` | force/length | even transverse load for each length | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `b` | `float` | length | end of the load, measured from the start node | finite, > `a`, ≤ `l` |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_partial_uniform(-10.0, 1.0, 3.0, 4.0)])
```

Output:

```text
[0.0, 10.0, 9.167, 0.0, 10.0, -9.167]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_partial_uniform(Uncertain(-10.0, 0.5), 1.0, 3.0, 4.0)
value = result[1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
10.0 0.5
```

- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### `fef_point`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

- **Call:** `fef_point(p: float, a: float, l: float) -> Vector`
- **Single precision:** `fef_point_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | force | force across the member | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_point(-20.0, 1.0, 4.0)])
```

Output:

```text
[0.0, 16.875, 11.25, 0.0, 3.125, -3.75]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_point(Uncertain(-20.0, 1.0), 1.0, 4.0)
value = result[1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
16.875 0.844
```

- **Method:** It uses the beam shape functions at the place of the force.

### `fef_couple`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

- **Call:** `fef_couple(m: float, a: float, l: float) -> Vector`
- **Single precision:** `fef_couple_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `float` | force·length | moment (a counterclockwise moment is positive) | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_couple(15.0, 1.0, 4.0)])
```

Output:

```text
[0.0, 4.219, -2.812, 0.0, -4.219, 4.688]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_couple(Uncertain(15.0, 1.0), 1.0, 4.0)
value = result[1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
4.219 0.281
```

- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### `fef_linear`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

- **Call:** `fef_linear(w1: float, w2: float, a: float, b: float, l: float) -> Vector`
- **Single precision:** `fef_linear_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | `float` | force/length | transverse load at `a` | finite |
  | `w2` | `float` | force/length | transverse load at `b` | finite |
  | `a` | `float` | length | start of the load, measured from the start node | finite, ≥ 0, < `b` |
  | `b` | `float` | length | end of the load, measured from the start node | finite, > `a`, ≤ `l` |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_linear(0.0, -12.0, 0.0, 4.0, 4.0)])
```

Output:

```text
[0.0, 7.2, 6.4, 0.0, 16.8, -9.6]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_linear(0.0, Uncertain(-12.0, 0.5), 0.0, 4.0, 4.0)
value = result[1]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
7.2 0.3
```

- **Method:** It integrates the straight-line load against the beam shape functions.

### `fef_axial_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

- **Call:** `fef_axial_uniform(n: float, l: float) -> Vector`
- **Single precision:** `fef_axial_uniform_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | force/length | axial load along the member, for each length | finite |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_axial_uniform(5.0, 4.0)])
```

Output:

```text
[-10.0, 0.0, 0.0, -10.0, 0.0, 0.0]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_axial_uniform(Uncertain(5.0, 0.2), 4.0)
value = result[0]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
-10.0 0.4
```

- **Method:** It shares the total load `n·l` equally between the two ends.

### `fef_axial_point`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

- **Call:** `fef_axial_point(p: float, a: float, l: float) -> Vector`
- **Single precision:** `fef_axial_point_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | force | force along the member | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_axial_point(8.0, 1.0, 4.0)])
```

Output:

```text
[-6.0, 0.0, 0.0, -2.0, 0.0, 0.0]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_axial_point(Uncertain(8.0, 0.4), 1.0, 4.0)
value = result[0]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
-6.0 0.3
```

- **Method:** It shares the force between the two ends in the ratio of the distances.

### `fef_thermal`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

- **Call:** `fef_thermal(e: float, a: float, i: float, alpha: float, dt: float, dt_grad: float, depth: float) -> Vector`
- **Single precision:** `fef_thermal_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `a` | `float` | length² | cross-section area | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `alpha` | `float` | 1/temperature | thermal expansion coefficient | finite |
  | `dt` | `float` | temperature | temperature change of the whole member | finite |
  | `dt_grad` | `float` | temperature | top temperature minus bottom temperature | finite |
  | `depth` | `float` | length | height of the cross-section | finite, > 0 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.fef_thermal(2.0e8, 0.01, 8.0e-5, 1.2e-5, 20.0, 10.0, 0.3)])
```

Output:

```text
[480.0, 0.0, -6.4, -480.0, 0.0, 6.4]
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.fef_thermal(2.0e8, 0.01, 8.0e-5, 1.2e-5, Uncertain(20.0, 1.0), 10.0, 0.3)
value = result[0]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
480.0 24.0
```

- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### `released_fixed_end`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

- **Call:** `released_fixed_end(l: float, fef: Sequence[float], release: int) -> Vector`
- **Single precision:** `released_fixed_end_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `float` | length | member length | finite, > 0 |
  | `fef` | `Sequence[float]` | force, force·length | six fixed-end forces from a `fef_` function | six finite values |
  | `release` | `int` | none | which ends are hinges: `Release.NEITHER` (0), `START` (1), `END` (2) or `BOTH` (3) | 0 to 3 |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print(
    [round(v, 3) for v in pf.released_fixed_end(4.0, pf.fef_uniform(-10.0, 4.0), pf.Release.START)]
)
```

Output:

```text
[0.0, 15.0, 0.0, 0.0, 25.0, -20.0]
```

- **Method:** It removes the moment of each hinged end by static condensation.

### `spring_fixed_end`

**In plain words:** Changes the end forces of a load when the ends of a member join through turn springs. Use it after a `fef_` function.

- **Call:** `spring_fixed_end(e: float, i: float, l: float, k1: float, k2: float, fef: Sequence[float]) -> Vector`
- **Single precision:** `spring_fixed_end_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `l` | `float` | length | member length | finite, > 0 |
  | `k1` | `float` | force·length/radian | turn spring at the start end | finite, ≥ 0 (0 is a hinge) |
  | `k2` | `float` | force·length/radian | turn spring at the end end | finite, ≥ 0 (0 is a hinge) |
  | `fef` | `Sequence[float]` | force, force·length | six fixed-end forces from a `fef_` function | six finite values |

- **Result:** `Vector`, unit: force, force·length. A tuple of 6 floats in local axes: `(axial1, shear1, moment1, axial2, shear2, moment2)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print(
    [
        round(v, 3)
        for v in pf.spring_fixed_end(2.0e8, 8.0e-5, 4.0, 1.0e4, 1.0e4, pf.fef_uniform(-10.0, 4.0))
    ]
)
```

Output:

```text
[0.0, 20.0, 7.407, 0.0, 20.0, -7.407]
```

- **Method:** It removes the two end turns by static condensation, as `spring_local_stiffness` does, and applies the result to the end forces.

### `local_load`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

- **Call:** `local_load(qx: float, qy: float, start: Point, end: Point) -> Vector`
- **Single precision:** `local_load_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qx` | `float` | force/length | load component in global X, for each length | finite |
  | `qy` | `float` | force/length | load component in global Y, for each length | finite |
  | `start` | `Sequence[float]` | length | start point `[x, y]` | two finite values; not equal to `end` |
  | `end` | `Sequence[float]` | length | end point `[x, y]` | two finite values; not equal to `start` |

- **Result:** `Vector`, unit: force/length. A tuple of 2 floats `(along, across)`: the load for each member length in local axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.local_load(0.0, -10.0, [0.0, 0.0], [3.0, 4.0])])
```

Output:

```text
[-8.0, -6.0]
```

- **Method:** It rotates the load by the angle of the member.

### `projected_load`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

- **Call:** `projected_load(qy: float, start: Point, end: Point) -> Vector`
- **Single precision:** `projected_load_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qy` | `float` | force/length | vertical load for each horizontal length | finite |
  | `start` | `Sequence[float]` | length | start point `[x, y]` | two finite values; not equal to `end` |
  | `end` | `Sequence[float]` | length | end point `[x, y]` | two finite values; not equal to `start` |

- **Result:** `Vector`, unit: force/length. A tuple of 2 floats `(along, across)`: the load for each member length in local axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `ValueError`: a point or a list does not have the right number of values. Give the number that Inputs shows.
- **Example:**

```python
import pyrmathframe as pf

print([round(v, 3) for v in pf.projected_load(-1.5, [0.0, 0.0], [4.0, 3.0])])
```

Output:

```text
[-0.72, -0.96]
```

- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### `truss_solve`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

- **Call:** `truss_solve(truss: dict, work: list[float], disp: list[float], react: list[float]) -> None`
- **Single precision:** `truss_solve_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | `dict` | none | the truss model (see [Number types](#number-types)) | valid model |
  | `work` | `list[float]` | none | work space that the call uses | at least `work_len(n)` values |
  | `disp` | `list[float]` | length, radian | the call fills it with the movement of each degree of freedom | exactly `n` values |
  | `react` | `list[float]` | force, force·length | the call fills it with the support force at each degree of freedom | exactly `n` values |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
    "bars": [(0, 1, 2.0e8, 0.004), (1, 2, 2.0e8, 0.004), (0, 2, 2.0e8, 0.004)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(2, (10.0, -20.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.truss_solve(model, work, disp, react)
print([round(v, 3) for v in disp])
print([round(v, 3) for v in react])
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, 0.0, -0.0]
[-10.0, 2.5, -0.0, 17.5, -0.0, 0.0]
```

- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `bar_forces`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

- **Call:** `bar_forces(truss: dict, disp: Sequence[float], out: list[float]) -> None`
- **Single precision:** `bar_forces_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | `dict` | none | the truss model (see [Number types](#number-types)) | valid model |
  | `disp` | `Sequence[float]` | length, radian | movements from a solve call | exactly `n` values |
  | `out` | `list[float]` | force, force·length | the call fills it with the result | see Result |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
    "bars": [(0, 1, 2.0e8, 0.004), (1, 2, 2.0e8, 0.004), (0, 2, 2.0e8, 0.004)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(2, (10.0, -20.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.truss_solve(model, work, disp, react)
forces = [0.0] * 3
pf.bar_forces(model, disp, forces)
print([round(v, 3) for v in forces])
```

Output:

```text
[11.667, -21.032, -3.005]
```

- **Method:** It multiplies the stiffness of each bar by the change of its length.

### `truss_solve_imposed`

**In plain words:** Tells you how a truss moves when some bars start longer or shorter (for example from heat) and when a support moves. It also gives the support forces.

- **Call:** `truss_solve_imposed(truss: dict, strain: Sequence[float], prescribed: Sequence[float], work: list[float], disp: list[float], react: list[float]) -> None`
- **Single precision:** `truss_solve_imposed_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | `dict` | none | the truss model (see [Number types](#number-types)) | valid model |
  | `strain` | `Sequence[float]` | none | initial strain of each bar; a longer bar is positive | one finite value for each bar |
  | `prescribed` | `Sequence[float]` | length, radian | imposed movement of each degree of freedom | exactly `n` finite values; not zero only at a fixed component |
  | `work` | `list[float]` | none | work space that the call uses | at least `work_len(n)` values |
  | `disp` | `list[float]` | length, radian | the call fills it with the movement of each degree of freedom | exactly `n` values |
  | `react` | `list[float]` | force, force·length | the call fills it with the support force at each degree of freedom | exactly `n` values |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
    "bars": [(0, 1, 2.0e8, 0.004), (1, 2, 2.0e8, 0.004), (0, 2, 2.0e8, 0.004)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(2, (10.0, -20.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.truss_solve_imposed(model, [0.0, 0.0, 1.0e-4], [0.0] * 6, work, disp, react)
print([round(v, 3) for v in disp])
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
```

- **Method:** It solves `K u = P` with the loads `EA × strain` along each bar and the imposed support movements moved to the right side.

### `bar_forces_imposed`

**In plain words:** Tells you the pull or push in each bar of a truss after `truss_solve_imposed`. It takes the start strain of each bar into account.

- **Call:** `bar_forces_imposed(truss: dict, strain: Sequence[float], disp: Sequence[float], out: list[float]) -> None`
- **Single precision:** `bar_forces_imposed_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | `dict` | none | the truss model (see [Number types](#number-types)) | valid model |
  | `strain` | `Sequence[float]` | none | initial strain of each bar; a longer bar is positive | one finite value for each bar |
  | `disp` | `Sequence[float]` | length, radian | movements from a solve call | exactly `n` values |
  | `out` | `list[float]` | force, force·length | the call fills it with the result | see Result |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)],
    "bars": [(0, 1, 2.0e8, 0.004), (1, 2, 2.0e8, 0.004), (0, 2, 2.0e8, 0.004)],
    "supports": [(0, (1, 1, 0), (0.0, 0.0, 0.0)), (1, (0, 1, 0), (0.0, 0.0, 0.0))],
    "loads": [(2, (10.0, -20.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
strain = [0.0, 0.0, 1.0e-4]
pf.truss_solve_imposed(model, strain, [0.0] * 6, work, disp, react)
forces = [0.0] * 3
pf.bar_forces_imposed(model, strain, disp, forces)
print([round(v, 3) for v in forces])
```

Output:

```text
[11.667, -21.032, -3.005]
```

- **Method:** It finds `EA × (change of length / length − strain)` for each bar.

### `frame_solve`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

- **Call:** `frame_solve(frame: dict, work: list[float], disp: list[float], react: list[float]) -> None`
- **Single precision:** `frame_solve_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | `dict` | none | the frame model (see [Number types](#number-types)) | valid model |
  | `work` | `list[float]` | none | work space that the call uses | at least `work_len(n)` values |
  | `disp` | `list[float]` | length, radian | the call fills it with the movement of each degree of freedom | exactly `n` values |
  | `react` | `list[float]` | force, force·length | the call fills it with the support force at each degree of freedom | exactly `n` values |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0)],
    "members": [(0, 1, 2.0e8, 0.01, 8.0e-5, 0)],
    "supports": [(0, (1, 1, 1), (0.0, 0.0, 0.0))],
    "loads": [(1, (0.0, -10.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.frame_solve(model, work, disp, react)
print([round(v, 3) for v in disp])
print([round(v, 3) for v in react])
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, -0.013, -0.005]
[0.0, 10.0, 40.0, -0.0, 0.0, 0.0]
```

- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `member_end_forces`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

- **Call:** `member_end_forces(frame: dict, disp: Sequence[float], out: list[float]) -> None`
- **Single precision:** `member_end_forces_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | `dict` | none | the frame model (see [Number types](#number-types)) | valid model |
  | `disp` | `Sequence[float]` | length, radian | movements from a solve call | exactly `n` values |
  | `out` | `list[float]` | force, force·length | the call fills it with the result | see Result |

- **Result:** `None`. Nothing. The call fills `out` with 6 floats for each member: `[N1, V1, M1, N2, V2, M2]` (axial force, shear force and moment at the start and at the end, in local axes).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0)],
    "members": [(0, 1, 2.0e8, 0.01, 8.0e-5, 0)],
    "supports": [(0, (1, 1, 1), (0.0, 0.0, 0.0))],
    "loads": [(1, (0.0, -10.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.frame_solve(model, work, disp, react)
out = [0.0] * 6
pf.member_end_forces(model, disp, out)
print([round(v, 3) for v in out])
```

Output:

```text
[0.0, 10.0, 40.0, 0.0, -10.0, -0.0]
```

- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### `frame_solve_with_axial`

**In plain words:** Tells you how a frame moves when you give the axial force of each member. A push makes the frame softer and a pull makes it stiffer. Use it for second-order work.

- **Call:** `frame_solve_with_axial(frame: dict, axial: Sequence[float], work: list[float], disp: list[float], react: list[float]) -> None`
- **Single precision:** `frame_solve_with_axial_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | `dict` | none | the frame model (see [Number types](#number-types)) | valid model |
  | `axial` | `Sequence[float]` | force | axial force of each member; tension is positive | one finite value for each member |
  | `work` | `list[float]` | none | work space that the call uses | at least `work_len(n)` values |
  | `disp` | `list[float]` | length, radian | the call fills it with the movement of each degree of freedom | exactly `n` values |
  | `react` | `list[float]` | force, force·length | the call fills it with the support force at each degree of freedom | exactly `n` values |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0)],
    "members": [(0, 1, 2.0e8, 0.01, 8.0e-5, 0)],
    "supports": [(0, (1, 1, 1), (0.0, 0.0, 0.0))],
    "loads": [(1, (0.0, -10.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
pf.frame_solve_with_axial(model, [-50.0], work, disp, react)
print([round(v, 3) for v in disp])
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, -0.014, -0.005]
```

- **Method:** It adds the geometric stiffness of each axial force to the member stiffness, then solves `K u = P`.

### `frame_solve_p_delta`

**In plain words:** Tells you how a frame moves when its own axial forces change its stiffness. The call repeats the solve until the movements stop changing.

- **Call:** `frame_solve_p_delta(frame: dict, max_iter: int, tol: float, axial: list[float], work: list[float], disp: list[float], react: list[float]) -> int`
- **Single precision:** `frame_solve_p_delta_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | `dict` | none | the frame model (see [Number types](#number-types)) | valid model |
  | `max_iter` | `int` | count | most solves that the call may do | ≥ 1 |
  | `tol` | `float` | none | relative change of the movements at which the call stops | finite, > 0 |
  | `axial` | `list[float]` | force | the call fills it with the axial force of each member | one value for each member |
  | `work` | `list[float]` | none | work space that the call uses | at least `work_len(n)` values |
  | `disp` | `list[float]` | length, radian | the call fills it with the movement of each degree of freedom | exactly `n` values |
  | `react` | `list[float]` | force, force·length | the call fills it with the support force at each degree of freedom | exactly `n` values |

- **Result:** `int`, unit: count. The number of solves that the call did. The call also fills `disp`, `react` and `axial`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units. This error also means that the iteration did not converge. Raise `max_iter` or `tol`.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0)],
    "members": [(0, 1, 2.0e8, 0.01, 8.0e-5, 0)],
    "supports": [(0, (1, 1, 1), (0.0, 0.0, 0.0))],
    "loads": [(1, (0.0, -10.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
axial = [0.0]
iterations = pf.frame_solve_p_delta(model, 50, 1.0e-8, axial, work, disp, react)
print(iterations)
print([round(v, 3) for v in disp])
print([round(v, 3) for v in axial])
```

Output:

```text
2
[0.0, 0.0, 0.0, 0.0, -0.013, -0.005]
[0.0]
```

- **Method:** It starts with zero axial force, solves, updates the axial force of each member from the member end forces, and repeats until the change is below `tol`.

### `frame_solve_prescribed`

**In plain words:** Tells you how a frame moves when a support moves by a known amount, for example a settlement. It also gives the support forces.

- **Call:** `frame_solve_prescribed(frame: dict, prescribed: Sequence[float], work: list[float], disp: list[float], react: list[float]) -> None`
- **Single precision:** `frame_solve_prescribed_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | `dict` | none | the frame model (see [Number types](#number-types)) | valid model |
  | `prescribed` | `Sequence[float]` | length, radian | imposed movement of each degree of freedom | exactly `n` finite values; not zero only at a fixed component |
  | `work` | `list[float]` | none | work space that the call uses | at least `work_len(n)` values |
  | `disp` | `list[float]` | length, radian | the call fills it with the movement of each degree of freedom | exactly `n` values |
  | `react` | `list[float]` | force, force·length | the call fills it with the support force at each degree of freedom | exactly `n` values |

- **Result:** `None`. Nothing. The call fills the lists that you give (see Inputs).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
  - `UnstableError` (also an `ArithmeticError`): the structure is a mechanism: it can move without bending, so it has no answer. `error.index` is the degree of freedom that failed. Add supports or members.
- **Example:**

```python
import pyrmathframe as pf

model = {
    "nodes": [(0.0, 0.0), (4.0, 0.0)],
    "members": [(0, 1, 2.0e8, 0.01, 8.0e-5, 0)],
    "supports": [(0, (1, 1, 1), (0.0, 0.0, 0.0))],
    "loads": [(1, (0.0, -10.0, 0.0))],
}
work = [0.0] * pf.work_len(6)
disp = [0.0] * 6
react = [0.0] * 6
settlement = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
pf.frame_solve_prescribed(model, settlement, work, disp, react)
print([round(v, 3) for v in disp])
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, -0.013, -0.005]
```

- **Method:** It solves `K u = P` for the free components, with the imposed movements moved to the right side.

### `section_forces`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

- **Call:** `section_forces(q: Sequence[float], w: float, n: float, l: float, x: float) -> Vector`
- **Single precision:** `section_forces_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `Sequence[float]` | force, force·length | six end forces of the member in local axes (from `member_end_forces`) | six finite values |
  | `w` | `float` | force/length | even transverse load for each length | finite |
  | `n` | `float` | force/length | even axial load for each length | finite |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: force, force·length. A tuple of 3 floats `(N, V, M)`: axial force, shear force and moment at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

q = [0.0, 20.0, 13.333333333333334, 0.0, 20.0, -13.333333333333334]
print([round(v, 3) for v in pf.section_forces(q, -10.0, 0.0, 4.0, 2.0)])
```

Output:

```text
[-0.0, 0.0, 6.667]
```

- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### `section_forces_point`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries one point force.

- **Call:** `section_forces_point(q: Sequence[float], p: float, a: float, l: float, x: float) -> Vector`
- **Single precision:** `section_forces_point_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `Sequence[float]` | force, force·length | six end forces of the member in local axes (from `member_end_forces`) | six finite values |
  | `p` | `float` | force | force across the member | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: force, force·length. A tuple of 3 floats `(N, V, M)`: axial force, shear force and moment at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

q = [0.0, 20.0, 13.333333333333334, 0.0, 20.0, -13.333333333333334]
print([round(v, 3) for v in pf.section_forces_point(q, -20.0, 1.0, 4.0, 2.0)])
```

Output:

```text
[-0.0, 0.0, 6.667]
```

- **Method:** It starts from the forces at the start end and adds the effect of the point force when the place is past it.

### `section_forces_couple`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries one turning force (a couple).

- **Call:** `section_forces_couple(q: Sequence[float], m: float, a: float, l: float, x: float) -> Vector`
- **Single precision:** `section_forces_couple_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `Sequence[float]` | force, force·length | six end forces of the member in local axes (from `member_end_forces`) | six finite values |
  | `m` | `float` | force·length | moment (a counterclockwise moment is positive) | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: force, force·length. A tuple of 3 floats `(N, V, M)`: axial force, shear force and moment at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

q = [0.0, 20.0, 13.333333333333334, 0.0, 20.0, -13.333333333333334]
print([round(v, 3) for v in pf.section_forces_couple(q, 15.0, 1.0, 4.0, 2.0)])
```

Output:

```text
[-0.0, 20.0, 11.667]
```

- **Method:** It starts from the forces at the start end and subtracts the couple when the place is past it.

### `section_forces_linear`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries a load that grows or falls in a straight line.

- **Call:** `section_forces_linear(q: Sequence[float], w1: float, w2: float, a: float, b: float, l: float, x: float) -> Vector`
- **Single precision:** `section_forces_linear_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `Sequence[float]` | force, force·length | six end forces of the member in local axes (from `member_end_forces`) | six finite values |
  | `w1` | `float` | force/length | transverse load at `a` | finite |
  | `w2` | `float` | force/length | transverse load at `b` | finite |
  | `a` | `float` | length | start of the load, measured from the start node | finite, ≥ 0, < `b` |
  | `b` | `float` | length | end of the load, measured from the start node | finite, > `a`, ≤ `l` |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: force, force·length. A tuple of 3 floats `(N, V, M)`: axial force, shear force and moment at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

q = [0.0, 20.0, 13.333333333333334, 0.0, 20.0, -13.333333333333334]
print([round(v, 3) for v in pf.section_forces_linear(q, 0.0, -12.0, 0.0, 4.0, 4.0, 2.0)])
```

Output:

```text
[-0.0, 14.0, 22.667]
```

- **Method:** It starts from the forces at the start end and adds the integral of the straight-line load up to the place.

### `section_deflection`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

- **Call:** `section_deflection(d: Sequence[float], e: float, i: float, w: float, l: float, x: float) -> Vector`
- **Single precision:** `section_deflection_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `Sequence[float]` | length, radian | six end movements of the member in local axes | six finite values |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `w` | `float` | force/length | even transverse load for each length | finite |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: length. A tuple of 2 floats `(u, v)`: the movement along the member and across it at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

d = [0.0, 0.0, 0.0, 0.0, -0.001, -0.0005]
print([round(v, 3) for v in pf.section_deflection(d, 2.0e8, 8.0e-5, -10.0, 4.0, 2.0)])
```

Output:

```text
[0.0, -0.001]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

### `section_deflection_point`

**In plain words:** Tells you how far a member bends at one place along its length when it carries one point force.

- **Call:** `section_deflection_point(d: Sequence[float], e: float, i: float, p: float, a: float, l: float, x: float) -> Vector`
- **Single precision:** `section_deflection_point_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `Sequence[float]` | length, radian | six end movements of the member in local axes | six finite values |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `p` | `float` | force | force across the member | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: length. A tuple of 2 floats `(u, v)`: the movement along the member and across it at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

d = [0.0, 0.0, 0.0, 0.0, -0.001, -0.0005]
print([round(v, 3) for v in pf.section_deflection_point(d, 2.0e8, 8.0e-5, -20.0, 1.0, 4.0, 2.0)])
```

Output:

```text
[0.0, -0.0]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the point force.

### `section_deflection_couple`

**In plain words:** Tells you how far a member bends at one place along its length when it carries one turning force (a couple).

- **Call:** `section_deflection_couple(d: Sequence[float], e: float, i: float, m: float, a: float, l: float, x: float) -> Vector`
- **Single precision:** `section_deflection_couple_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `Sequence[float]` | length, radian | six end movements of the member in local axes | six finite values |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `m` | `float` | force·length | moment (a counterclockwise moment is positive) | finite |
  | `a` | `float` | length | place of the load, measured from the start node | finite, 0 to `l` |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: length. A tuple of 2 floats `(u, v)`: the movement along the member and across it at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

d = [0.0, 0.0, 0.0, 0.0, -0.001, -0.0005]
print([round(v, 3) for v in pf.section_deflection_couple(d, 2.0e8, 8.0e-5, 15.0, 1.0, 4.0, 2.0)])
```

Output:

```text
[0.0, -0.0]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the couple.

### `section_deflection_linear`

**In plain words:** Tells you how far a member bends at one place along its length when it carries a load that grows or falls in a straight line.

- **Call:** `section_deflection_linear(d: Sequence[float], e: float, i: float, load: Sequence[float], l: float, x: float) -> Vector`
- **Single precision:** `section_deflection_linear_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `Sequence[float]` | length, radian | six end movements of the member in local axes | six finite values |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `i` | `float` | length⁴ | second moment of area of the cross-section | finite, > 0 |
  | `load` | `Sequence[float]` | force/length, length | the linear load `[w1, w2, a, b]` | four values; 0 ≤ `a` < `b` ≤ `l` |
  | `l` | `float` | length | member length | finite, > 0 |
  | `x` | `float` | length | place along the member, measured from the start node | finite, 0 to `l` |

- **Result:** `Vector`, unit: length. A tuple of 2 floats `(u, v)`: the movement along the member and across it at `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

d = [0.0, 0.0, 0.0, 0.0, -0.001, -0.0005]
print(
    [
        round(v, 3)
        for v in pf.section_deflection_linear(d, 2.0e8, 8.0e-5, [0.0, -12.0, 0.0, 4.0], 4.0, 2.0)
    ]
)
```

Output:

```text
[0.0, -0.001]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the straight-line load.

### `frame3d_rotation`

**In plain words:** Tells you how the axes of a 3-D member lie in the axes of the structure.

- **Call:** `frame3d_rotation(start: Sequence[float], end: Sequence[float], up: Sequence[float]) -> Matrix`
- **Single precision:** `frame3d_rotation_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `start` | `Sequence[float]` | length | x, y, z of the start node | three finite values |
  | `end` | `Sequence[float]` | length | x, y, z of the end node | three finite values, not equal to `start` |
  | `up` | `Sequence[float]` | none | a direction that sets the turn of the member about its own axis | three finite values, not along the member |

- **Result:** `Matrix`, no unit. A 3 by 3 list of rows: the local x, y and z axes in global axes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

r = pf.frame3d_rotation([0.0, 0.0, 0.0], [0.0, 0.0, 5.0], [1.0, 0.0, 0.0])
print([[round(v, 3) for v in row] for row in r])
```

Output:

```text
[[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
```

- **Method:** It takes the member direction as the first axis and builds the other two from the `up` direction by cross products.

### `frame3d_local_stiffness`

**In plain words:** Tells you how stiff one 3-D beam is, in the axes of the beam.

- **Call:** `frame3d_local_stiffness(e: float, g: float, area: float, iy: float, iz: float, j: float, l: float) -> Matrix`
- **Single precision:** `frame3d_local_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `g` | `float` | force/length² | shear modulus | finite, > 0 |
  | `area` | `float` | length² | area of the cross-section | finite, > 0 |
  | `iy` | `float` | length⁴ | second moment of area about the local y axis | finite, > 0 |
  | `iz` | `float` | length⁴ | second moment of area about the local z axis | finite, > 0 |
  | `j` | `float` | length⁴ | torsion constant | finite, > 0 |
  | `l` | `float` | length | member length | finite, > 0 |

- **Result:** `Matrix`, unit: force and length. A 12 by 12 list of rows, six movements at each end.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

k = pf.frame3d_local_stiffness(2.0e8, 8.0e7, 0.01, 1.0e-4, 1.0e-4, 2.0e-4, 5.0)
print(round(k[0][0], 1), round(k[0][6], 1))
```

Output:

```text
400000.0 -400000.0
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.frame3d_local_stiffness(
    Uncertain(2.0e8, 1.0e6), 8.0e7, 0.01, 1.0e-4, 1.0e-4, 2.0e-4, 5.0
)
value = result[0][0]
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
400000.0 2000.0
```

- **Method:** It uses the classical Euler-Bernoulli beam with a St Venant shaft, as in the Rust function `frame3d::local_stiffness`.

### `frame3d_global_stiffness`

**In plain words:** Tells you how stiff one 3-D beam is, when it lies at any angle in the structure.

- **Call:** `frame3d_global_stiffness(e: float, g: float, area: float, iy: float, iz: float, j: float, start: Sequence[float], end: Sequence[float], up: Sequence[float]) -> Matrix`
- **Single precision:** `frame3d_global_stiffness_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `float` | force/length² | modulus of elasticity | finite, > 0 |
  | `g` | `float` | force/length² | shear modulus | finite, > 0 |
  | `area` | `float` | length² | area of the cross-section | finite, > 0 |
  | `iy` | `float` | length⁴ | second moment of area about the local y axis | finite, > 0 |
  | `iz` | `float` | length⁴ | second moment of area about the local z axis | finite, > 0 |
  | `j` | `float` | length⁴ | torsion constant | finite, > 0 |
  | `start` | `Sequence[float]` | length | x, y, z of the start node | three finite values |
  | `end` | `Sequence[float]` | length | x, y, z of the end node | three finite values, not equal to `start` |
  | `up` | `Sequence[float]` | none | a direction that sets the turn of the member about its own axis | three finite values, not along the member |

- **Result:** `Matrix`, unit: force and length. A 12 by 12 list of rows in the axes of the structure.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

z = [0.0, 0.0, 0.0]
k = pf.frame3d_global_stiffness(
    2.0e8, 8.0e7, 0.01, 1.0e-4, 1.0e-4, 2.0e-4, z, [0.0, 0.0, 5.0], [1.0, 0.0, 0.0]
)
print(round(k[2][2], 1), round(k[0][0], 1))
```

Output:

```text
400000.0 1920.0
```

- **Method:** It turns the local stiffness into the axes of the structure with the rotation of `frame3d_rotation`.

### `frame3d_amplify_p_delta_af`

**In plain words:** Tells you how much a sway result grows when the axial force of a member makes the frame softer.

- **Call:** `frame3d_amplify_p_delta_af(first_order: float, p: float, p_cr: float) -> float`
- **Single precision:** `frame3d_amplify_p_delta_af_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `first_order` | `float` | any | the first-order sway result | finite |
  | `p` | `float` | force | the axial force | finite, 0 ≤ `p` < `p_cr` |
  | `p_cr` | `float` | force | the elastic critical force | finite, > `p` |

- **Result:** `float`, unit: the unit of `first_order`. The amplified result.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print(pf.frame3d_amplify_p_delta_af(10.0, 200.0, 1000.0))
```

Output:

```text
12.5
```

- **Example with an uncertain input:** `Uncertain` is a small class made for this page; use your own.

```python
import math

import pyrmathframe as pf


class Uncertain:
    """A number with a standard deviation; it supports the operators that the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Uncertain(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Uncertain(factor * self.nominal, abs(factor) * self.std_dev)

    def __add__(self, other):
        spread = getattr(other, "std_dev", 0.0)
        value = getattr(other, "nominal", other)
        return Uncertain(self.nominal + value, math.hypot(self.std_dev, spread))

    __radd__ = __add__


result = pf.frame3d_amplify_p_delta_af(Uncertain(10.0, 0.5), 200.0, 1000.0)
value = result
print(round(value.nominal, 3), round(value.std_dev, 3))
```

Output:

```text
12.5 0.625
```

- **Method:** It divides the first-order result by `1 - p / p_cr`. Use it for sway results only.

### `frame3d_combine`

**In plain words:** Adds result lists together, each times a factor you give.

- **Call:** `frame3d_combine(cases: Sequence[Sequence[float]], factors: Sequence[float]) -> Vector`
- **Single precision:** `frame3d_combine_f32` has the same inputs and result. It calculates in f32.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cases` | `Sequence[Sequence[float]]` | one unit set | the result lists of the load cases | at most 64 cases, all of one length, finite |
  | `factors` | `Sequence[float]` | none | one factor for each case | finite, one per case |

- **Result:** `Vector`, unit: that of the cases. The sum of each case times its factor.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside its limits. `error.name` names the input, `error.position` gives its place, and `error.reason` gives the cause. Correct that input.
  - `NoValueError` (also an `ArithmeticError`): a result is not finite, for example when a value is too large for the type. Use smaller values or other units.
- **Example:**

```python
import pyrmathframe as pf

print(pf.frame3d_combine([[1.0, 2.0], [3.0, 4.0]], [1.5, 2.0]))
```

Output:

```text
(7.5, 11.0)
```

- **Method:** It adds the cases by linear superposition. The caller gives the factors; no design code is used.

## Errors

A failed call raises a subclass of `FrameError`. Each class also derives from a built-in class, so `except ValueError` works too.

| Class | Built-in base class | When it is raised |
| --- | --- | --- |
| `FrameError` | `Exception` | The base of all errors of this package. |
| `InvalidInputError` | `ValueError` | An input is not finite or is outside its limits. |
| `UnstableError` | `ArithmeticError` | The structure is a mechanism, or the matrix is not positive definite. |
| `NoValueError` | `ArithmeticError` | A result is not finite, or an iteration did not converge. |
| `NullPointerError` | `ValueError` | A required value is missing. |
| `PanicError` | `RuntimeError` | The library stopped on an internal fault. |
| `UnknownError` | `RuntimeError` | An error kind that this package does not know. |
| `LibraryNotFoundError` | `OSError` | The compiled library is not found when you import the package. |

A `FrameError` has these attributes: `status`, `kind`, `kind_name`, `name`, `reason`, `position`, `expected`, `found`, `index`, `expected_value` and `found_value`. An attribute is `None` when the error does not set it.

This program catches an error and reads its attributes.

```python
import pyrmathframe as pf

try:
    pf.fef_uniform(-10.0, 0.0)
except pf.InvalidInputError as error:
    print("input", error.name, "is wrong:", error.reason)
    print("position", error.position, "kind", error.kind_name)
except pf.UnstableError as error:
    print("mechanism at degree of freedom", error.index)
```

Output:

```text
input l is wrong: must be finite and greater than 0
position 1 kind invalid_input
```

## Number types

- Float inputs calculate in f64 (64-bit floats). Integers, fractions and NumPy singles select the forms described below. A function with the suffix `_f32` calculates in f32 (32-bit floats).
- Vectors and matrices come back as tuples.
- Output lists (`work`, `disp`, `react`, `out`, `axial`) are lists of floats that the call fills. Make them with the length that Inputs shows. `work_len(n)` gives the length of `work` for `n` degrees of freedom.
- A model is a dict. A truss has the keys `nodes`, `bars`, `supports` and `loads`. A frame has `nodes`, `members`, `supports`, `loads` and `member_loads`. Each key holds a list of rows:
  - a node is `(x, y)`;
  - a truss bar is `(start node, end node, e, area)`;
  - a frame member is `(start node, end node, e, area, inertia, release)`;
  - a support is `(node, (fix x, fix y, fix turn), (spring x, spring y, spring turn))`, with 1 for fixed and 0 for free;
  - a nodal load is `(node, (force x, force y, moment))`;
  - a member load is `(member, (six fixed-end forces))`.
- `Release` is an `IntEnum` with `NEITHER` (0), `START` (1), `END` (2) and `BOTH` (3).
- A degree of freedom is one way a node can move. A truss node has 2. A frame node has 3 (right, up and turn).

Float arguments keep the existing float result and bits. Integers and
`fractions.Fraction` arguments select the ratio form when all real arguments
(including entries of fixed arrays) are exact. A rounded ratio form rejects an
integer that a float cannot hold exactly. Mixed floats and exact numbers use the
plain form after checking each integer. An exact result is a `Fraction`.
`bool` is refused as a real argument. Fractions need a nonzero denominator and
signed 64-bit numerator and denominator for the C ratio call.

```python
from fractions import Fraction
import pyrmathframe as frame

print(frame.frame3d_amplify_p_delta_af(1.0, 1.0, 4.0))
print(frame.frame3d_amplify_p_delta_af(1, 1, 4))
print(frame.frame3d_amplify_p_delta_af(Fraction(1, 3), 1, 4))
```

Output:

```text
1.3333333333333333
4/3
4/9
```

If NumPy is already imported, all `numpy.float32` real arguments select the f32
backend. The package never imports NumPy itself. For example,
`frame.fef_axial_uniform(numpy.float32(2), numpy.float32(4))` returns
`(-4.0, 0.0, 0.0, -4.0, 0.0, 0.0)`. Values outside the finite f32 range
are errors. Existing explicit `_f32` names remain supported.

<!-- number-form-exclusions -->
The following catalogue functions have no ratio or integer dispatch here: `band_from_dense`, `band_ldlt_solve`, `bar_forces`, `bar_forces_imposed`, `frame3d_combine`, `frame3d_member_end_forces`, `frame3d_solve`, `frame3d_solve_p_delta_gs`, `frame_solve`, `frame_solve_p_delta`, `frame_solve_prescribed`, `frame_solve_with_axial`, `half_bandwidth`, `inclined_restore`, `inclined_restrain`, `ldlt_solve`, `member_end_forces`, `truss_solve`, `truss_solve_imposed`. Their model, callback, variable workspace or absent plain binding has no fixed ratio ABI. Existing float and explicit `_f32` bindings remain available where documented above.
<!-- /number-form-exclusions -->

## Accuracy

Each result has the same bits as the result of the Rust library, in the same precision.
The tests compared the Rust library with a reference that uses 60 digits (mpmath), and with independent numpy and scipy calculations.
The [validation report](https://github.com/ricemath/ricemath-frame/blob/main/docs/validation-report.json) covers 21 functions, with 2,449 rows in f64 and 2,353 rows in f32.
The largest error that the report shows is 6578. The unit is `eps × scale`: `eps` is the smallest step of the number type, and `scale` is the size of the numbers in that row. This is not a percentage, and it is not a guarantee for each model.

## Release notes

### Python 0.1.1 (2026-12-11)

- First release of the Python package `pyrmathframe` on PyPI: `pip install pyrmathframe`.
- Every function works in f64 and f32, and gives the same bits as the native build.
- It is safe to call from many threads.

### Rust library 0.1.1 and 0.1.0 (2026-12-08)

- The functions of this package come from the Rust library `ricemath-frame`.
- Stiffness of beam elements and truss bars, hinges at member ends, loads on a member, load direction, the solvers, and results along a member.
- The library gives displacements, reactions and member forces. It does not check a design against a standard.

The [full list of changes](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.d/_frame.md) is in CHANGELOG.md.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-frame/issues).
The licence is `MIT OR Apache-2.0`.

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
