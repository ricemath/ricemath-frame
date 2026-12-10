# frame

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/frame.svg)](https://pkg.go.dev/ricemath.com/frame)

The package `frame` calculates the mechanics of plane frames and trusses: displacements, reactions, member forces, element stiffness, fixed-end loads and section diagrams. It is a port of the Rust crate `ricemath-frame` of the ricemath-frame repository.

## Install

```sh
go get ricemath.com/frame@latest
```

The module needs the Go version of the `go` line of [go.mod](go.mod). It needs no cgo and no other module.

## Example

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

## Functions

| Go name | Purpose |
|---|---|
| `LocalStiffness` | Local frame stiffness |
| `GlobalStiffness` | Global frame stiffness |
| `TrussGlobalStiffness` | Global truss stiffness |
| `LocalGeometricStiffness` | Local geometric stiffness |
| `GlobalGeometricStiffness` | Global geometric stiffness |
| `FefUniform` | Uniform transverse load |
| `FefPartialUniform` | Partial uniform transverse load |
| `FefPoint` | Transverse point load |
| `FefCouple` | Point couple |
| `Solve` | Frame displacements and reactions |
| `MemberEndForces` | Local member-end forces |
| `SolveWithAxial` | Frame with supplied axial forces |
| `SolvePDelta` | Iterated P-Delta frame |
| `SolvePrescribed` | Frame with prescribed displacements |
| `LdltSolve` | In-place dense LDLᵀ solve |
| `CheckSlices` | Workspace and output slice checks |
| `WorkLen` | Workspace count n(n + 1) |
| `LocalLoad` | Load rotation to local axes |
| `ProjectedLoad` | Load per horizontal projected length |
| `ReleasedLocalStiffness` | Released local stiffness |
| `TimoshenkoLocalStiffness` | Local shear-flexible stiffness |
| `TimoshenkoGlobalStiffness` | Global shear-flexible stiffness |
| `ReleasedFixedEnd` | Released fixed-end forces |
| `SpringLocalStiffness` | Local stiffness with end springs |
| `SpringFixedEnd` | Fixed-end forces with end springs |
| `FefThermal` | Restrained thermal forces |
| `TrussSolve` | Truss displacements and reactions |
| `BarForces` | Axial bar forces |
| `TrussSolveImposed` | Truss with imposed strain and displacement |
| `BarForcesImposed` | Bar forces with imposed strain |
| `FefLinear` | Linearly varying transverse load |
| `FefAxialUniform` | Uniform axial load |
| `FefAxialPoint` | Axial point load |
| `SectionForces` | Section forces with uniform loads |
| `SectionDeflection` | Section deflection with uniform load |
| `SectionForcesPoint` | Section forces with a point load |
| `SectionForcesLinear` | Section forces with a linear load |
| `SectionForcesCouple` | Section forces with a couple |
| `SectionDeflectionPoint` | Section deflection with a point load |
| `SectionDeflectionCouple` | Section deflection with a couple |
| `SectionDeflectionLinear` | Section deflection with a linear load |

| Type | Meaning |
|---|---|
| `Float` | Supported numeric types |
| `Bar` | Start, End, E, Area |
| `Member` | Start, End, E, Area, Inertia, Release |
| `Support` | Node, Fix, Spring in X, Y, rotation order |
| `NodalLoad` | Node and global Force vector |
| `MemberLoad` | Member and local unreleased Fef vector |
| `Truss` | Nodes, Bars, Supports, Loads |
| `Frame` | Nodes, Members, Supports, Loads, MemberLoads |
| `LinearLoad` | W1, W2 at stations A, B |
| `Release` | End moment release enum |

## Errors

Each function returns an error. Use `errors.Is` with `ErrInvalidInput`, `ErrUnstable` or `ErrNoValue` to find the category. Use `errors.As` with `*InvalidInputError`, `*UnstableError` or `*NoValueError` to read the fields.

```text
invalid input {name}: {reason}
unstable: the stiffness matrix is singular at dof {dof}
no value: {reason}
```

## Accuracy

Go functions follow the computation steps of the Rust code. Results can differ from Rust in the last bits: they are not bit-identical. The tests hold every replayed result within the tolerance of its fixture row.

## Versions

The version is the version of the Rust crate. Each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/frame
- https://github.com/ricemath/ricemath-frame/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
