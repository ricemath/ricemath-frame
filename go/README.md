# frame, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/frame.svg)](https://pkg.go.dev/ricemath.com/frame)

The Go package `frame` is the Go version of the Rust library `ricemath-frame`.

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

## Install

- Install it with `go get ricemath.com/frame@v0.1.2`. You can also build it from a checkout.
- You need Go 1.24 or later and no C compiler. The package is pure Go and needs no other module.
- It runs on every platform that Go supports.

Get the code and run its tests:

```sh
git clone https://github.com/ricemath/ricemath-frame
cd ricemath-frame/go
go test ./...
```

To use the package in your own program, point your module at the checkout:

```sh
go work init
go work use . /path/to/ricemath-frame/go
```

Import line:

```text
import frame "ricemath.com/frame"
```

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	frame "ricemath.com/frame"
)

func main() {
	k, err := frame.LocalStiffness(200000000.0, 0.004, 8e-05, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("local stiffness row 0: %.10g\n", k[0])
}
```

```text
local stiffness row 0: [200000 0 0 -200000 0 0]
```

This program shows an error:

```go
package main

import (
	"errors"
	"fmt"

	frame "ricemath.com/frame"
)

func main() {
	_, err := frame.LocalStiffness(0.0, 0.004, 8e-05, 4.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, frame.ErrInvalidInput))
	var detail *frame.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
argument: e
reason: must be finite and greater than 0
error: invalid input e: must be finite and greater than 0
```

## Functions

Each function works with `float64` and `float32`. The examples below assume `import "fmt"` and `import frame "ricemath.com/frame"`.

| Go name | What it does |
|---|---|
| [`LocalStiffness`](#localstiffness) | Tells you how stiff one beam is, in the axes of the beam. |
| [`GlobalStiffness`](#globalstiffness) | Tells you how stiff one beam is, when it lies at any angle in the structure. |
| [`TrussGlobalStiffness`](#trussglobalstiffness) | Tells you how stiff one truss bar is, when it lies at any angle. |
| [`LocalGeometricStiffness`](#localgeometricstiffness) | Tells you how an axial force changes the stiffness of one beam, in the axes of the beam. |
| [`GlobalGeometricStiffness`](#globalgeometricstiffness) | Tells you how an axial force changes the stiffness of one beam that lies at any angle. |
| [`FefUniform`](#fefuniform) | Tells you the end forces of a beam that carries an even load along its whole length. |
| [`FefPartialUniform`](#fefpartialuniform) | Tells you the end forces of a beam when an even load covers only a part of it. |
| [`FefPoint`](#fefpoint) | Tells you the end forces of a beam that carries one force at one place. |
| [`FefCouple`](#fefcouple) | Tells you the end forces of a beam that carries one turning force at one place. |
| [`LdltSolve`](#ldltsolve) | Solves a small system of equations `A x = b` for the symmetric matrix `A`. |
| [`WorkLen`](#worklen) | Tells you how much work space the solvers need. |
| [`CheckSlices`](#checkslices) | Checks that the work, movement and reaction lists are long enough for `n` degrees of freedom. |
| [`LocalLoad`](#localload) | Turns a load that you know in global directions into the directions along and across a member. |
| [`ProjectedLoad`](#projectedload) | Turns a vertical load that is given for each horizontal length into a load for each member length. |
| [`ReleasedLocalStiffness`](#releasedlocalstiffness) | Tells you how stiff a beam is when one or both ends have a hinge. |
| [`TimoshenkoLocalStiffness`](#timoshenkolocalstiffness) | Tells you how stiff one beam is when the beam can also bend by shear. |
| [`TimoshenkoGlobalStiffness`](#timoshenkoglobalstiffness) | Tells you how stiff one shear-flexible beam is when it lies at any angle. |
| [`ReleasedFixedEnd`](#releasedfixedend) | Changes the end forces of a load when a member has a hinge. |
| [`SpringLocalStiffness`](#springlocalstiffness) | Tells you how stiff a beam is when each end sits in a rotation spring. |
| [`SpringFixedEnd`](#springfixedend) | Changes the end forces of a load when the member ends sit in rotation springs. |
| [`FefThermal`](#fefthermal) | Tells you the end forces that heat puts into a beam that cannot grow or bend. |
| [`FefLinear`](#feflinear) | Tells you the end forces of a beam that carries a load that grows or falls in a straight line. |
| [`FefAxialUniform`](#fefaxialuniform) | Tells you the end forces of a beam that carries an even load along its own axis. |
| [`FefAxialPoint`](#fefaxialpoint) | Tells you the end forces of a beam that carries one push or pull along its axis at one place. |
| [`Solve`](#solve) | Tells you how a whole frame moves under its loads, and what force and moment each support gives. |
| [`MemberEndForces`](#memberendforces) | Tells you the forces at both ends of each member after you solved a frame. |
| [`SolveWithAxial`](#solvewithaxial) | Tells you how a frame moves when you give the axial force of each member. |
| [`SolvePDelta`](#solvepdelta) | Tells you how a frame moves when its own axial forces change its stiffness. |
| [`SolvePrescribed`](#solveprescribed) | Tells you how a frame behaves when a support moves by a known amount, for example a support that settles. |
| [`TrussSolve`](#trusssolve) | Tells you how a whole truss moves under its loads, and what force each support gives. |
| [`BarForces`](#barforces) | Tells you the pull or push in each bar of a truss after you solved it. |
| [`TrussSolveImposed`](#trusssolveimposed) | Tells you how a truss moves when some bars have an imposed strain (for example from heat) or when a support moves by a known amount. |
| [`BarForcesImposed`](#barforcesimposed) | Tells you the pull or push in each bar of a truss that you solved with an imposed strain. |
| [`SectionForces`](#sectionforces) | Tells you the axial force, shear force and moment at one place along a member. |
| [`SectionDeflection`](#sectiondeflection) | Tells you how far a member bends at one place along its length. |
| [`SectionForcesPoint`](#sectionforcespoint) | Tells you the axial force, shear force and moment at one place along a member that carries one point force. |
| [`SectionForcesLinear`](#sectionforceslinear) | Tells you the axial force, shear force and moment at one place along a member that carries a load that grows or falls in a straight line. |
| [`SectionForcesCouple`](#sectionforcescouple) | Tells you the axial force, shear force and moment at one place along a member that carries one turning force (a couple). |
| [`SectionDeflectionPoint`](#sectiondeflectionpoint) | Tells you how far a member bends at one place when it carries one point force. |
| [`SectionDeflectionCouple`](#sectiondeflectioncouple) | Tells you how far a member bends at one place when it carries one turning force (a couple). |
| [`SectionDeflectionLinear`](#sectiondeflectionlinear) | Tells you how far a member bends at one place when it carries a load that grows or falls in a straight line. |

### `LocalStiffness`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

- **Call:** `func LocalStiffness[T Float](e, a, i, l T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6][6]T`. A 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`). The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `LocalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.LocalStiffness(200000.0, 0.01, 0.0001, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("row 0: %.10g\n", r[0])
```

```text
row 0: [500 0 0 -500 0 0]
```

- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

#### frame_local_stiffness (the name of this function in the other languages)

### `GlobalStiffness`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

- **Call:** `func GlobalStiffness[T Float](e, a, i T, start, end [2]T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `start` | `[2]T` | length | start point [x, y] | finite, not the same as end |
| `end` | `[2]T` | length | end point [x, y] | finite, not the same as start |

- **Result:** `[6][6]T`. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `GlobalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.GlobalStiffness(200000.0, 0.01, 0.0001, [2]float64{0, 0}, [2]float64{3, 4})
if err != nil {
	panic(err)
}
fmt.Printf("row 0: %.10g\n", r[0])
```

```text
row 0: [145.2288 191.0784 -3.84 -145.2288 -191.0784 -3.84]
```

- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

#### frame_global_stiffness (the name of this function in the other languages)

### `TrussGlobalStiffness`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

- **Call:** `func TrussGlobalStiffness[T Float](e, a T, start, end [2]T) ([4][4]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `start` | `[2]T` | length | start point [x, y] | finite, not the same as end |
| `end` | `[2]T` | length | end point [x, y] | finite, not the same as start |

- **Result:** `[4][4]T`. A 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `TrussGlobalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.TrussGlobalStiffness(200000.0, 0.01, [2]float64{0, 0}, [2]float64{3, 4})
if err != nil {
	panic(err)
}
fmt.Printf("row 0: %.10g\n", r[0])
```

```text
row 0: [144 192 -144 -192]
```

- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### `LocalGeometricStiffness`

**In plain words:** Tells you how an axial force changes the stiffness of one beam, in the axes of the beam. A pull makes the beam stiffer. A push makes it softer. Use it for second-order work.

- **Call:** `func LocalGeometricStiffness[T Float](n, l T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | force | axial force of the member (a pull is positive) | finite |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6][6]T`. A 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `LocalGeometricStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.LocalGeometricStiffness(100.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("row 0: %.10g\n", r[0])
```

```text
row 0: [0 0 0 -0 0 0]
```

- **Method:** It builds the standard geometric stiffness table of a beam from the axial force `n` and the length `l`.

### `GlobalGeometricStiffness`

**In plain words:** Tells you how an axial force changes the stiffness of one beam that lies at any angle. You give the two end points of the beam.

- **Call:** `func GlobalGeometricStiffness[T Float](n T, start, end [2]T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | force | axial force of the member (a pull is positive) | finite |
| `start` | `[2]T` | length | start point [x, y] | finite, not the same as end |
| `end` | `[2]T` | length | end point [x, y] | finite, not the same as start |

- **Result:** `[6][6]T`. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `n` is not finite, a point is not finite, the two points are the same, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `GlobalGeometricStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.GlobalGeometricStiffness(100.0, [2]float64{0, 0}, [2]float64{3, 4})
if err != nil {
	panic(err)
}
fmt.Printf("row 0: %.10g\n", r[0])
```

```text
row 0: [15.36 -11.52 -8 -15.36 11.52 -8]
```

- **Method:** It builds the local geometric table and turns it into global axes with the angle of the beam.

### `FefUniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

- **Call:** `func FefUniform[T Float](w, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `T` | force per length | even transverse load | finite |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `w` is not finite, `l` is not finite or not more than 0, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefUniform[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefUniform(-10.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 20 13.33333333 0 20 -13.33333333]
```

- **Method:** It uses the closed formula for a beam with both ends held.

### `FefPartialUniform`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

- **Call:** `func FefPartialUniform[T Float](w, a, b, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `T` | force per length | even transverse load | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `b` | `T` | length | end of the load, measured from the start node | more than a, up to l |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefPartialUniform[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefPartialUniform(-10.0, 1.0, 3.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 10 9.166666667 0 10 -9.166666667]
```

- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### `FefPoint`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

- **Call:** `func FefPoint[T Float](p, a, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | force | force across the member | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefPoint[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefPoint(-20.0, 1.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 16.875 11.25 0 3.125 -3.75]
```

- **Method:** It uses the beam shape functions at the place of the force.

### `FefCouple`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

- **Call:** `func FefCouple[T Float](m, a, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | force times length | moment | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefCouple[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefCouple(15.0, 1.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 4.21875 -2.8125 0 -4.21875 4.6875]
```

- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### `LdltSolve`

**In plain words:** Solves a small system of equations `A x = b` for the symmetric matrix `A`. The solvers use the same method.

- **Call:** `func LdltSolve[T Float](a, b []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | as the system | the matrix, row by row (only the lower part is read) | n * n numbers |
| `b` | `[]T` | as the system | the right-hand side; the function replaces it with the answer | n numbers |

- **Result:** nothing (only `error`). The answer replaces `b`. The matrix `a` holds the factors afterwards.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the lists are too short, or a pivot is too small (error `Unstable`). The field `Name` names the input. Correct that input.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `LdltSolve[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
a := []float64{4, 1, 1, 3}
b := []float64{1, 2}
if err := frame.LdltSolve(a, b); err != nil {
	panic(err)
}
fmt.Printf("x: %.10g\n", b)
```

```text
x: [0.09090909091 0.6363636364]
```

- **Method:** It factors the matrix as L D Lᵀ (a dense LDLT factorization), then solves by substitution.

### `WorkLen`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

- **Call:** `func WorkLen(n int) int { return n * (n + 1) }`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | number of degrees of freedom | 0 or more; n * (n + 1) must fit the integer type |

- **Result:** `int`. The number `n * (n + 1)`.
- **Errors:**
  - None. The function gives no error.
- **Single precision:** call `WorkLen[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r := frame.WorkLen(6)
fmt.Printf("work numbers: %d\n", r)
```

```text
work numbers: 42
```

- **Method:** It multiplies `n` by `n + 1`.

### `CheckSlices`

**In plain words:** Checks that the work, movement and reaction lists are long enough for `n` degrees of freedom. Use it before you call a solver.

- **Call:** `func CheckSlices[T any](n int, work, disp, react []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | number of degrees of freedom | 0 or more; n * (n + 1) must fit the integer type |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (only `error`). Nothing when the lists fit.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `work` has fewer than `n * (n + 1)` numbers, or `disp` or `react` does not have exactly `n` numbers. The field `Name` names the input. Correct that input.
- **Single precision:** call `CheckSlices[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
err := frame.CheckSlices(6, make([]float64, 42), make([]float64, 6), make([]float64, 6))
fmt.Printf("lists fit: %t\n", err == nil)
```

```text
lists fit: true
```

- **Method:** It compares each length with `n * (n + 1)` for the work list, and with `n` for the others.

### `LocalLoad`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

- **Call:** `func LocalLoad[T Float](qx, qy T, start, end [2]T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `qx` | `T` | force per length | load in global X | finite |
| `qy` | `T` | force per length | load in global Y | finite |
| `start` | `[2]T` | length | start point [x, y] | finite, not the same as end |
| `end` | `[2]T` | length | end point [x, y] | finite, not the same as start |

- **Result:** `[2]T`. Two numbers `[along, across]`, the load for each length in local axes.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `LocalLoad[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.LocalLoad(3.0, -10.0, [2]float64{0, 0}, [2]float64{4, 0})
if err != nil {
	panic(err)
}
fmt.Printf("along, across: %.10g\n", r)
```

```text
along, across: [3 -10]
```

- **Method:** It rotates the load by the angle of the member.

### `ProjectedLoad`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

- **Call:** `func ProjectedLoad[T Float](qy T, start, end [2]T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `qy` | `T` | force per length | load in global Y | finite |
| `start` | `[2]T` | length | start point [x, y] | finite, not the same as end |
| `end` | `[2]T` | length | end point [x, y] | finite, not the same as start |

- **Result:** `[2]T`. Two numbers `[along, across]`, the load for each member length in local axes.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `ProjectedLoad[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.ProjectedLoad(-2.0, [2]float64{0, 0}, [2]float64{4, 3})
if err != nil {
	panic(err)
}
fmt.Printf("along, across: %.10g\n", r)
```

```text
along, across: [-0.96 -1.28]
```

- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### `ReleasedLocalStiffness`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

- **Call:** `func ReleasedLocalStiffness[T Float](e, a, i, l T, release Release) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `l` | `T` | length | member length | finite, more than 0 |
| `release` | `Release` | none | which member ends are hinges | `ReleaseNeither`, `ReleaseStart`, `ReleaseEnd` or `ReleaseBoth` |

- **Result:** `[6][6]T`. A 6 by 6 table in local axes. A hinged end carries no moment.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `ReleasedLocalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.ReleasedLocalStiffness(200000.0, 0.01, 0.0001, 4.0, frame.ReleaseEnd)
if err != nil {
	panic(err)
}
fmt.Printf("row 1: %.10g\n", r[1])
```

```text
row 1: [0 0.9375 3.75 0 -0.9375 0]
```

- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### `TimoshenkoLocalStiffness`

**In plain words:** Tells you how stiff one beam is when the beam can also bend by shear. Use it for a short, deep beam.

- **Call:** `func TimoshenkoLocalStiffness[T Float](e, g, a, aShear, i, l T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `g` | `T` | force per area | shear modulus | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `aShear` | `T` | length squared | shear area of the cross-section | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6][6]T`. A 6 by 6 table in local axes, in the order `[u1, v1, turn1, u2, v2, turn2]`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `g`, `a`, `a_shear`, `i` or `l` is not finite or not more than 0, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `TimoshenkoLocalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.TimoshenkoLocalStiffness(200000.0, 80000.0, 0.01, 0.005, 0.0001, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("row 1: %.10g\n", r[1])
```

```text
row 1: [0 3.614457831 7.228915663 0 -3.614457831 7.228915663]
```

- **Method:** It builds the Timoshenko beam table from `EA/l`, the bending terms and the shear factor `12EI/(G·a_shear·l²)`.

### `TimoshenkoGlobalStiffness`

**In plain words:** Tells you how stiff one shear-flexible beam is when it lies at any angle. You give the two end points.

- **Call:** `func TimoshenkoGlobalStiffness[T Float](e, g, a, aShear, i T, start, end [2]T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `g` | `T` | force per area | shear modulus | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `aShear` | `T` | length squared | shear area of the cross-section | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `start` | `[2]T` | length | start point [x, y] | finite, not the same as end |
| `end` | `[2]T` | length | end point [x, y] | finite, not the same as start |

- **Result:** `[6][6]T`. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `g`, `a`, `a_shear` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `TimoshenkoGlobalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.TimoshenkoGlobalStiffness(200000.0, 80000.0, 0.01, 0.005, 0.0001, [2]float64{0, 0}, [2]float64{3, 4})
if err != nil {
	panic(err)
}
fmt.Printf("row 1: %.10g\n", r[1])
```

```text
row 1: [191.1 256.675 2.8125 -191.1 -256.675 2.8125]
```

- **Method:** It builds the local Timoshenko table and turns it into global axes with the angle of the beam.

### `ReleasedFixedEnd`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

- **Call:** `func ReleasedFixedEnd[T Float](l T, fef [6]T, release Release) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `T` | length | member length | finite, more than 0 |
| `fef` | `[6]T` | force and moment | six end forces from a fef function | all finite |
| `release` | `Release` | none | which member ends are hinges | `ReleaseNeither`, `ReleaseStart`, `ReleaseEnd` or `ReleaseBoth` |

- **Result:** `[6]T`. Six end forces for the member with the hinge.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `ReleasedFixedEnd[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
fef, err := frame.FefUniform(-10.0, 4.0)
if err != nil {
	panic(err)
}
r, err := frame.ReleasedFixedEnd(4.0, fef, frame.ReleaseStart)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 15 0 0 25 -20]
```

- **Method:** It removes the moment of each hinged end by static condensation.

### `SpringLocalStiffness`

**In plain words:** Tells you how stiff a beam is when each end sits in a rotation spring. A very stiff spring acts like a held end. A zero spring acts like a hinge.

- **Call:** `func SpringLocalStiffness[T Float](e, a, i, l, k1, k2 T) ([6][6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `l` | `T` | length | member length | finite, more than 0 |
| `k1` | `T` | moment per radian | spring stiffness of the start end | finite, 0 or more |
| `k2` | `T` | moment per radian | spring stiffness of the end end | finite, 0 or more |

- **Result:** `[6][6]T`. A 6 by 6 table in local axes.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `a`, `i` or `l` is not finite or not more than 0, `k1` or `k2` is not finite or is negative, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SpringLocalStiffness[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SpringLocalStiffness(200000.0, 0.01, 0.0001, 4.0, 500.0, 800.0)
if err != nil {
	panic(err)
}
fmt.Printf("row 1: %.10g\n", r[1])
```

```text
row 1: [0 3.575826882 7.125263899 0 -3.575826882 7.178043631]
```

- **Method:** It condenses the turn of each end through its spring stiffness (static condensation).

### `SpringFixedEnd`

**In plain words:** Changes the end forces of a load when the member ends sit in rotation springs. Use it after one of the `fef_` functions.

- **Call:** `func SpringFixedEnd[T Float](e, i, l, k1, k2 T, fef [6]T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `l` | `T` | length | member length | finite, more than 0 |
| `k1` | `T` | moment per radian | spring stiffness of the start end | finite, 0 or more |
| `k2` | `T` | moment per radian | spring stiffness of the end end | finite, 0 or more |
| `fef` | `[6]T` | force and moment | six end forces from a fef function | all finite |

- **Result:** `[6]T`. Six end forces for the member with springs.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `i` or `l` is not finite or not more than 0, `k1` or `k2` is not finite or is negative, a value of `fef` is not finite, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SpringFixedEnd[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
fef, err := frame.FefUniform(-10.0, 4.0)
if err != nil {
	panic(err)
}
r, err := frame.SpringFixedEnd(200000.0, 0.0001, 4.0, 500.0, 800.0, fef)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 19.92962702 12.97990461 0 20.07037298 -13.26139651]
```

- **Method:** It condenses the end turns through the spring stiffness, as `spring_local_stiffness` does.

### `FefThermal`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

- **Call:** `func FefThermal[T Float](e, a, i, alpha, dt, dtGrad, depth T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `a` | `T` | length squared | cross-section area | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `alpha` | `T` | 1 per degree of temperature | expansion for each degree of temperature | finite |
| `dt` | `T` | degrees of temperature | change of temperature of the whole member | finite |
| `dtGrad` | `T` | degrees of temperature | top temperature minus bottom temperature | finite |
| `depth` | `T` | length | height of the cross-section | finite, more than 0 |

- **Result:** `[6]T`. Six end forces in local axes: an axial pair and a moment pair.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefThermal[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefThermal(200000.0, 0.01, 0.0001, 1.2e-05, 20.0, 5.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0.48 0 -0.004 -0.48 0 0.004]
```

- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### `FefLinear`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

- **Call:** `func FefLinear[T Float](w1, w2, a, b, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w1` | `T` | force per length | load at a | finite |
| `w2` | `T` | force per length | load at b | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `b` | `T` | length | end of the load, measured from the start node | more than a, up to l |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefLinear[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefLinear(0.0, -12.0, 0.0, 4.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [0 7.2 6.4 0 16.8 -9.6]
```

- **Method:** It integrates the straight-line load against the beam shape functions.

### `FefAxialUniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

- **Call:** `func FefAxialUniform[T Float](n, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | force per length | even load along the member axis | finite |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefAxialUniform[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefAxialUniform(2.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [-4 0 0 -4 0 0]
```

- **Method:** It shares the total load `n·l` equally between the two ends.

### `FefAxialPoint`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

- **Call:** `func FefAxialPoint[T Float](p, a, l T) ([6]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | force | force along the member | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |

- **Result:** `[6]T`. Six end forces. Only the two axial values are not zero.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `FefAxialPoint[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.FefAxialPoint(8.0, 1.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("end forces: %.10g\n", r)
```

```text
end forces: [-6 0 0 -2 0 0]
```

- **Method:** It shares the force between the two ends in the ratio of the distances.

### `Solve`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

- **Call:** `func Solve[T Float](frame *Frame[T], work, disp, react []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frame` | `*Frame[T]` | model | the frame model | must pass the model check |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (only `error`). `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `Solve[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Frame[float64]{
	Nodes:    [][2]float64{{0, 0}, {4, 0}},
	Members:  []frame.Member[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.004, Inertia: 8e-05}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -10, 5}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
if err := frame.Solve(&model, work, disp, react); err != nil {
	panic(err)
}
fmt.Printf("displacements: %.10g\n", disp)
fmt.Printf("reactions: %.10g\n", react)
```

```text
displacements: [0 0 0 0 -0.01083333333 -0.00375]
reactions: [0 10 35 -0 0 0]
```

- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

#### frame_solve (the name of this function in the other languages)

### `MemberEndForces`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

- **Call:** `func MemberEndForces[T Float](frame *Frame[T], disp []T, out [][6]T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frame` | `*Frame[T]` | model | the frame model | must pass the model check |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `out` | `[][6]T` | force | list that the function fills | one number (or row) for each bar or member |

- **Result:** nothing (only `error`). Each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `MemberEndForces[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Frame[float64]{
	Nodes:    [][2]float64{{0, 0}, {4, 0}},
	Members:  []frame.Member[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.004, Inertia: 8e-05}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -10, 5}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
if err := frame.Solve(&model, work, disp, react); err != nil {
	panic(err)
}
out := make([][6]float64, 1)
if err := frame.MemberEndForces(&model, disp, out); err != nil {
	panic(err)
}
fmt.Printf("N1 V1 M1 N2 V2 M2: %.10g\n", out[0])
```

```text
N1 V1 M1 N2 V2 M2: [0 10 35 0 -10 5]
```

- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### `SolveWithAxial`

**In plain words:** Tells you how a frame moves when you give the axial force of each member. A pull makes the frame stiffer. A push makes it softer.

- **Call:** `func SolveWithAxial[T Float](frame *Frame[T], axial, work, disp, react []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frame` | `*Frame[T]` | model | the frame model | must pass the model check |
| `axial` | `[]T` | force | axial force of each member | one finite number for each member |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (only `error`). `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, an axial force is not finite, the frame is a mechanism (error `Unstable`), or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `SolveWithAxial[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Frame[float64]{
	Nodes:    [][2]float64{{0, 0}, {4, 0}},
	Members:  []frame.Member[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.004, Inertia: 8e-05}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -10, 5}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
axial := []float64{50}
if err := frame.SolveWithAxial(&model, axial, work, disp, react); err != nil {
	panic(err)
}
fmt.Printf("displacements: %.10g\n", disp)
fmt.Printf("reactions: %.10g\n", react)
```

```text
displacements: [0 0 0 0 -0.01062297578 -0.003668321728]
reactions: [0 10 34.46885121 -0 0 0]
```

- **Method:** It adds the geometric stiffness of each member to the stiffness matrix, then solves `K u = P` as `frame_solve` does.

### `SolvePDelta`

**In plain words:** Tells you how a frame moves when its own axial forces change its stiffness. The function repeats the solve until the axial forces stop changing.

- **Call:** `func SolvePDelta[T Float](frame *Frame[T], maxIter int, tol T, axial, work, disp, react []T) (count int, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frame` | `*Frame[T]` | model | the frame model | must pass the model check |
| `maxIter` | `int` | count | most number of rounds | more than 0 |
| `tol` | `T` | as the movements | stop limit for the change between rounds | finite, more than 0 |
| `axial` | `[]T` | force | axial force of each member | one finite number for each member |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** `int` (the number of rounds). The number of rounds that it used. `axial` holds the final axial force of each member. `disp` and `react` hold the answer.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, `max_iter` is not more than 0, `tol` is not finite or not more than 0, the frame is a mechanism (error `Unstable`), or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `SolvePDelta[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Frame[float64]{
	Nodes:    [][2]float64{{0, 0}, {4, 0}},
	Members:  []frame.Member[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.004, Inertia: 8e-05}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -10, 5}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
axial := make([]float64, 1)
count, err := frame.SolvePDelta(&model, 20, 1e-9, axial, work, disp, react)
if err != nil {
	panic(err)
}
fmt.Printf("rounds: %d\n", count)
fmt.Printf("displacements: %.10g\n", disp)
```

```text
rounds: 2
displacements: [0 0 0 0 -0.01083333333 -0.00375]
```

- **Method:** It solves, finds the axial force of each member, adds the geometric stiffness, and repeats until the change is below `tol`.

### `SolvePrescribed`

**In plain words:** Tells you how a frame behaves when a support moves by a known amount, for example a support that settles.

- **Call:** `func SolvePrescribed[T Float](frame *Frame[T], prescribed, work, disp, react []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `frame` | `*Frame[T]` | model | the frame model | must pass the model check |
| `prescribed` | `[]T` | length and radian | imposed movement of each degree of freedom | one number for each degree of freedom; not zero only at a fixed component |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (only `error`). `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, a value is not finite, a value is not zero at a component that is not fixed, the frame is a mechanism (error `Unstable`), or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `SolvePrescribed[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Frame[float64]{
	Nodes:    [][2]float64{{0, 0}, {4, 0}},
	Members:  []frame.Member[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.004, Inertia: 8e-05}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -10, 5}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
prescribed := []float64{0, -0.01, 0, 0, 0, 0}
if err := frame.SolvePrescribed(&model, prescribed, work, disp, react); err != nil {
	panic(err)
}
fmt.Printf("displacements: %.10g\n", disp)
fmt.Printf("reactions: %.10g\n", react)
```

```text
displacements: [0 -0.01 0 0 -0.02083333333 -0.00375]
reactions: [0 10 35 -0 0 0]
```

- **Method:** It moves the known part of the movement to the right side of `K u = P` and solves for the rest.

### `TrussSolve`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

- **Call:** `func TrussSolve[T Float](truss *Truss[T], work, disp, react []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `truss` | `*Truss[T]` | model | the truss model | must pass the model check |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (only `error`). `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `TrussSolve[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Truss[float64]{
	Nodes:    [][2]float64{{0, 0}, {3, 0}, {3, 4}},
	Bars:     []frame.Bar[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.002}, {Start: 1, End: 2, E: 200000000, Area: 0.002}, {Start: 0, End: 2, E: 200000000, Area: 0.002}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{false, true, false}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 2, Force: [3]float64{10, 0, 0}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
if err := frame.TrussSolve(&model, work, disp, react); err != nil {
	panic(err)
}
fmt.Printf("displacements: %.10g\n", disp)
fmt.Printf("reactions: %.10g\n", react)
```

```text
displacements: [0 0 0 0 0.000525 -0.0001333333333]
reactions: [-10 -13.33333333 -0 13.33333333 -0 0]
```

- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `BarForces`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

- **Call:** `func BarForces[T Float](truss *Truss[T], disp, out []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `truss` | `*Truss[T]` | model | the truss model | must pass the model check |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `out` | `[]T` | force | list that the function fills | one number (or row) for each bar or member |

- **Result:** nothing (only `error`). `out` holds the axial force of each bar. A pull is positive.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `BarForces[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Truss[float64]{
	Nodes:    [][2]float64{{0, 0}, {3, 0}, {3, 4}},
	Bars:     []frame.Bar[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.002}, {Start: 1, End: 2, E: 200000000, Area: 0.002}, {Start: 0, End: 2, E: 200000000, Area: 0.002}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{false, true, false}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 2, Force: [3]float64{10, 0, 0}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
if err := frame.TrussSolve(&model, work, disp, react); err != nil {
	panic(err)
}
out := make([]float64, 3)
if err := frame.BarForces(&model, disp, out); err != nil {
	panic(err)
}
fmt.Printf("bar forces: %.10g\n", out)
```

```text
bar forces: [0 -13.33333333 16.66666667]
```

- **Method:** It multiplies the stiffness of each bar by the change of its length.

### `TrussSolveImposed`

**In plain words:** Tells you how a truss moves when some bars have an imposed strain (for example from heat) or when a support moves by a known amount.

- **Call:** `func TrussSolveImposed[T Float](truss *Truss[T], strain, prescribed, work, disp, react []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `truss` | `*Truss[T]` | model | the truss model | must pass the model check |
| `strain` | `[]T` | none | imposed strain of each bar (a longer bar is positive) | one finite number for each bar |
| `prescribed` | `[]T` | length and radian | imposed movement of each degree of freedom | one number for each degree of freedom; not zero only at a fixed component |
| `work` | `[]T` | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `react` | `[]T` | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (only `error`). `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, a value is not finite, a movement is not zero at a component that is not fixed, the truss is a mechanism (error `Unstable`), or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `*UnstableError` (test: `errors.Is(err, frame.ErrUnstable)`): the model is a mechanism. The field `Dof` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `TrussSolveImposed[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Truss[float64]{
	Nodes:    [][2]float64{{0, 0}, {3, 0}, {3, 4}},
	Bars:     []frame.Bar[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.002}, {Start: 1, End: 2, E: 200000000, Area: 0.002}, {Start: 0, End: 2, E: 200000000, Area: 0.002}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{false, true, false}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 2, Force: [3]float64{10, 0, 0}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
strain := []float64{1e-05, 0, 0}
prescribed := make([]float64, 6)
if err := frame.TrussSolveImposed(&model, strain, prescribed, work, disp, react); err != nil {
	panic(err)
}
fmt.Printf("displacements: %.10g\n", disp)
fmt.Printf("reactions: %.10g\n", react)
```

```text
displacements: [0 0 3e-05 0 0.000525 -0.0001333333333]
reactions: [-10 -13.33333333 -0 13.33333333 -0 0]
```

- **Method:** It turns each imposed strain into an equal load `E·A·strain` and solves `K u = P` with the known movements moved to the right side.

### `BarForcesImposed`

**In plain words:** Tells you the pull or push in each bar of a truss that you solved with an imposed strain. The strain itself does not count as a force.

- **Call:** `func BarForcesImposed[T Float](truss *Truss[T], strain, disp, out []T) (err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `truss` | `*Truss[T]` | model | the truss model | must pass the model check |
| `strain` | `[]T` | none | imposed strain of each bar (a longer bar is positive) | one finite number for each bar |
| `disp` | `[]T` | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `out` | `[]T` | force | list that the function fills | one number (or row) for each bar or member |

- **Result:** nothing (only `error`). `out` holds the axial force of each bar. A pull is positive.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when the model is not valid, a list has the wrong length, a value is not finite, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `BarForcesImposed[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
model := frame.Truss[float64]{
	Nodes:    [][2]float64{{0, 0}, {3, 0}, {3, 4}},
	Bars:     []frame.Bar[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.002}, {Start: 1, End: 2, E: 200000000, Area: 0.002}, {Start: 0, End: 2, E: 200000000, Area: 0.002}},
	Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{false, true, false}}},
	Loads:    []frame.NodalLoad[float64]{{Node: 2, Force: [3]float64{10, 0, 0}}},
}
disp, react := make([]float64, 6), make([]float64, 6)
work := make([]float64, frame.WorkLen(6))
strain := []float64{1e-05, 0, 0}
if err := frame.TrussSolveImposed(&model, strain, make([]float64, 6), work, disp, react); err != nil {
	panic(err)
}
out := make([]float64, 3)
if err := frame.BarForcesImposed(&model, strain, disp, out); err != nil {
	panic(err)
}
fmt.Printf("bar forces: %.10g\n", out)
```

```text
bar forces: [0 -13.33333333 16.66666667]
```

- **Method:** It gives `bar_forces` minus `E·A·strain` for each bar.

### `SectionForces`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

- **Call:** `func SectionForces[T Float](q [6]T, w, n, l, x T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[6]T` | force and moment | six end forces from member_end_forces | all finite |
| `w` | `T` | force per length | even transverse load | finite |
| `n` | `T` | force per length | even load along the member axis | finite |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[3]T`. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionForces[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionForces([6]float64{0, 20, 13.3333333333, 0, 20, -13.3333333333}, -10.0, 0.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("N, V, M: %.10g\n", r)
```

```text
N, V, M: [-0 0 6.666666667]
```

- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### `SectionDeflection`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

- **Call:** `func SectionDeflection[T Float](d [6]T, e, i, w, l, x T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `[6]T` | length and radian | six end movements in local axes | all finite |
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `w` | `T` | force per length | even transverse load | finite |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[2]T`. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionDeflection[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionDeflection([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, -10.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("u, v: %.10g\n", r)
```

```text
u, v: [0 -0.3363333333]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

### `SectionForcesPoint`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries one point force. Use it to find the largest moment.

- **Call:** `func SectionForcesPoint[T Float](q [6]T, p, a, l, x T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[6]T` | force and moment | six end forces from member_end_forces | all finite |
| `p` | `T` | force | force across the member | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[3]T`. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `q` or `p` is not finite, `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionForcesPoint[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionForcesPoint([6]float64{0, 15, 10, 0, 5, -5}, -20.0, 1.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("N, V, M: %.10g\n", r)
```

```text
N, V, M: [-0 -5 0]
```

- **Method:** It starts from the forces at the start end and adds the effect of the point force when `x` is past its place.

### `SectionForcesLinear`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries a load that grows or falls in a straight line.

- **Call:** `func SectionForcesLinear[T Float](q [6]T, w1, w2, a, b, l, x T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[6]T` | force and moment | six end forces from member_end_forces | all finite |
| `w1` | `T` | force per length | load at a | finite |
| `w2` | `T` | force per length | load at b | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `b` | `T` | length | end of the load, measured from the start node | more than a, up to l |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[3]T`. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `q`, `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` or `b` does not fit 0 <= a < b <= l, `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionForcesLinear[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionForcesLinear([6]float64{0, 12, 8, 0, 12, -8}, 0.0, -12.0, 0.0, 4.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("N, V, M: %.10g\n", r)
```

```text
N, V, M: [-0 6 12]
```

- **Method:** It starts from the forces at the start end and adds the integral of the straight-line load up to `x`.

### `SectionForcesCouple`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries one turning force (a couple). The moment jumps at the place of the couple.

- **Call:** `func SectionForcesCouple[T Float](q [6]T, m, a, l, x T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[6]T` | force and moment | six end forces from member_end_forces | all finite |
| `m` | `T` | force times length | moment | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[3]T`. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `q` or `m` is not finite, `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionForcesCouple[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionForcesCouple([6]float64{0, 3, 2, 0, -3, 1}, 15.0, 1.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("N, V, M: %.10g\n", r)
```

```text
N, V, M: [-0 3 -11]
```

- **Method:** It starts from the forces at the start end and adds the jump of the couple when `x` is past its place.

### `SectionDeflectionPoint`

**In plain words:** Tells you how far a member bends at one place when it carries one point force.

- **Call:** `func SectionDeflectionPoint[T Float](d [6]T, e, i, p, a, l, x T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `[6]T` | length and radian | six end movements in local axes | all finite |
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `p` | `T` | force | force across the member | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[2]T`. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `d` or `p` is not finite, `e`, `i` or `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionDeflectionPoint[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionDeflectionPoint([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, -20.0, 1.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("u, v: %.10g\n", r)
```

```text
u, v: [0 -0.1696666667]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the point force.

### `SectionDeflectionCouple`

**In plain words:** Tells you how far a member bends at one place when it carries one turning force (a couple).

- **Call:** `func SectionDeflectionCouple[T Float](d [6]T, e, i, m, a, l, x T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `[6]T` | length and radian | six end movements in local axes | all finite |
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `m` | `T` | force times length | moment | finite |
| `a` | `T` | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[2]T`. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `d` or `m` is not finite, `e`, `i` or `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionDeflectionCouple[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionDeflectionCouple([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, 15.0, 1.0, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("u, v: %.10g\n", r)
```

```text
u, v: [0 0.1845]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the couple.

### `SectionDeflectionLinear`

**In plain words:** Tells you how far a member bends at one place when it carries a load that grows or falls in a straight line.

- **Call:** `func SectionDeflectionLinear[T Float](d [6]T, e, i T, load LinearLoad[T], l, x T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `[6]T` | length and radian | six end movements in local axes | all finite |
| `e` | `T` | force per area | modulus of elasticity | finite, more than 0 |
| `i` | `T` | length to the 4th power | second moment of area | finite, more than 0 |
| `load` | `LinearLoad[T]` | force per length and length | linear load with the fields `W1`, `W2`, `A` and `B` | 0 <= a < b <= l |
| `l` | `T` | length | member length | finite, more than 0 |
| `x` | `T` | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** `[2]T`. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `*InvalidInputError` (test: `errors.Is(err, frame.ErrInvalidInput)`): It fails when a value of `d` or of the load is not finite, `e`, `i` or `l` is not finite or not more than 0, the load does not fit 0 <= a < b <= l, `x` is outside 0 to `l`, or a result is not finite. The field `Name` names the input. Correct that input.
  - `*NoValueError` (test: `errors.Is(err, frame.ErrNoValue)`): the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `SectionDeflectionLinear[float32](...)` with `float32` values. The result type then uses `float32`.
- **Example:**

```go
r, err := frame.SectionDeflectionLinear([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, frame.LinearLoad[float64]{W1: 0, W2: -12, A: 0, B: 4}, 4.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("u, v: %.10g\n", r)
```

```text
u, v: [0 -0.203]
```

- **Method:** It mixes the end movements with the beam shape functions and adds the double integral of the fixed-end moment divided by `E·I`.

### Inclined supports and banded storage

For a roller on a sloped surface, call `InclinedRestrain`, then `LdltSolve`, then `InclinedRestore`.
`InclinedRotation` gives the node matrix. For a banded system, call `HalfBandwidth`, `BandFromDense`
and `BandLdltSolve`. `go doc` gives the inputs, the layout and the errors.

### Space-frame and geometric stiffness names

These C header functions use the following Go names. The plain functions accept `float64`
or `float32` through their type parameter. The measured forms use `Measured` inputs and
return `Uncertain` outputs; `Propagate` takes input values, standard deviations and a
correlation matrix. `go doc` gives each signature, input range and result layout.

| C header function (without `rm_frame_`) | Go name |
|---|---|
| `frame3d_amplify_p_delta_af` | `AmplifyPDeltaAF3` |
| `frame3d_amplify_p_delta_af_propagate` | `AmplifyPDeltaAF3Propagate` |
| `frame3d_amplify_p_delta_af_u` | `AmplifyPDeltaAF3U` |
| `frame3d_combine` | `Combine3` |
| `frame3d_global_stiffness` | `GlobalStiffness3` |
| `frame3d_global_stiffness_propagate` | `GlobalStiffness3Propagate` |
| `frame3d_global_stiffness_u` | `GlobalStiffness3U` |
| `frame3d_local_stiffness` | `LocalStiffness3` |
| `frame3d_local_stiffness_propagate` | `LocalStiffness3Propagate` |
| `frame3d_local_stiffness_u` | `LocalStiffness3U` |
| `frame3d_rotation` | `Rotation3` |
| `frame_global_geometric_stiffness` | `GlobalGeometricStiffness` |
| `frame_global_geometric_stiffness_propagate` | `GlobalGeometricStiffnessPropagate` |
| `frame_global_geometric_stiffness_u` | `GlobalGeometricStiffnessU` |
| `frame_local_geometric_stiffness` | `LocalGeometricStiffness` |
| `frame_local_geometric_stiffness_propagate` | `LocalGeometricStiffnessPropagate` |
| `frame_local_geometric_stiffness_u` | `LocalGeometricStiffnessU` |
| `frame_solve_p_delta` | `SolvePDelta` |
| `frame_solve_prescribed` | `SolvePrescribed` |
| `frame_solve_with_axial` | `SolveWithAxial` |

## Errors

Each function that can fail returns an `error`. The error has one of three types. Test the group with `errors.Is`. Read the fields with `errors.As`.

| Type | Group (for `errors.Is`) | Fields | Meaning |
|---|---|---|---|
| `*InvalidInputError` | `ErrInvalidInput` | `Name`, `Reason` | An input is wrong. `Name` is the input. `Reason` says why. |
| `*UnstableError` | `ErrUnstable` | `Dof` | The model is a mechanism. `Dof` is the degree of freedom that failed. |
| `*NoValueError` | `ErrNoValue` | `Reason` | The input is valid, but a result is not a finite number. |

The messages have this form:

```text
invalid input {name}: {reason}
unstable: the stiffness matrix is singular at dof {dof}
no value: {reason}
```

## Numbers with an uncertainty

Read this section only if your inputs are measured numbers. A plain call, as above, does not change. A function with the suffix `U` takes one `Measured` number (a value and a standard deviation) for each input, in the order of the plain function, and gives each output as an `Uncertain` with the same value as the plain call.

```go
plain, _ := FefUniform(-10.0, 4.0)
measured, _ := FefUniformU(Measured{Value: -10, StdDev: 0.5}, Exact(4))
```

`Exact(x)` is an input with no uncertainty. The `StdDev` field of each output is its standard deviation. The `Warning` field is not empty when an input plus or minus 2 standard deviations leaves its range. The inputs count as independent; `FefUniformPropagate` takes arrays and a correlation matrix. See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-frame/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Number types

The type set `Float` holds `float32`, `float64` and every type with one of them as its underlying type. Go infers the type from the arguments. To choose, write the type in brackets, for example `frame.FefUniform[float32](-10, 4)`. A call with `float32` does its steps in `float32`. The record types `Bar`, `Member`, `Support`, `NodalLoad`, `MemberLoad`, `LinearLoad`, `Truss` and `Frame` take the same type parameter. `Release` is the hinge type, with the values `ReleaseNeither`, `ReleaseStart`, `ReleaseEnd` and `ReleaseBoth`.

## Accuracy

The Go functions follow the same steps as the Rust library. A Go result can differ from the Rust result in the last bits. The Go tests compare every result with the stored reference results of the Rust tests, and each one stays inside its limit.

The Rust library was compared with a reference that uses 60 digits. The validation report holds 42 lines (21 functions, in `f64` and `f32`) and 4802 compared results. The largest measured error is 6578, for `truss_solve`. The unit of this number is the smallest step of the number type, times the size of the values. It is not a percentage and it is not a promise for each model.

## Release notes

- **v0.1.2 (newest).** The Go module is on the Go module proxy: `go get ricemath.com/frame@v0.1.2`. You can also build it from a checkout, as the Install section shows.
- The numbers come from the Rust library `ricemath-frame`. That library has the releases 0.1.1 and 0.1.0 (both 2026-12-08) on crates.io.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.d/_frame.md).

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-frame/issues).

## Technical notes

- The version of the Go package is the version of the Rust library. A release is the git tag `go/vX.Y.Z`. Version v0 makes no promise of stability.
- Go math routines can differ from `libm`, and `float32` math is computed in `float64` and rounded back. So the last bits can differ from Rust. A product that feeds a sum is written `T(x*y) + z`, so that no processor fuses it into one step.
- The folder `cgo/` holds a second package that calls the Rust C library. Build it with the tag `ricemath_capi`.
- The maintainer notes are in [docs/go.md](https://github.com/ricemath/ricemath-frame/blob/main/docs/go.md). The install notes are in [INSTALL.md](https://github.com/ricemath/ricemath-frame/blob/main/go/INSTALL.md).
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-frame/blob/main/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-frame/blob/main/go/LICENSE-APACHE).

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
