# Go library

The pure Go package `frame` ports every public function of the Rust crate in this
repository. It computes plane frame and truss mechanics, with no design checks.
Use one consistent set of units. An engineer must check the model, loads and every
result used for a structure.

## Status

Nothing is published. The pure Go port is complete; a cgo package is planned.

| Part | Scope | Status |
|---|---|---|
| 1 | Module, float helpers, errors and fixture reader | Done |
| 2 | Model types, checks and LDLᵀ solver | Done |
| 3 | Element stiffness | Done |
| 4 | Releases and end springs | Done |
| 5 | Fixed-end loads, thermal loads and projection | Done |
| 6 | Truss and frame solvers | Done |
| 7 | Varying loads and section diagrams | Done |
| 8 | Document, checked examples and README | Done |
| 9 | cgo package | Planned |

## Use

The module path is `github.com/ricemath/ricemath-frame-rust/go`, the package name
is `frame`, and Go 1.24 or newer is required. It uses only the standard library:
there is no third-party Go module, `require` directive or `go.sum`.

Before publication, use a clone and add this line to your application's `go.mod`,
with the absolute path of the clone's `go/` directory:

```gomod
replace github.com/ricemath/ricemath-frame-rust/go => /absolute/path/to/clone/go
```

From your application directory, record the local dependency:

```sh
go get github.com/ricemath/ricemath-frame-rust/go
```

Import it in Go code:

```go
import frame "github.com/ricemath/ricemath-frame-rust/go"
```

## API

The type set `Float` supports `float32` and `float64`, including defined types
with either underlying type. Numeric functions are generic; inputs select the
precision. For example, use `LocalStiffness[float32]` for single precision.
Matrices are Go arrays (`[6][6]T` or `[4][4]T`), points are `[2]T`, and vectors
are fixed arrays. Solvers write caller-provided slices and return an `error`;
small-result functions return `(value, error)`. `WorkLen` returns a count directly.
The Go solvers also allocate internal indexing storage.

| Rust function | Go function | Purpose |
|---|---|---|
| `frame_local_stiffness` | `LocalStiffness` | Local frame stiffness |
| `frame_global_stiffness` | `GlobalStiffness` | Global frame stiffness |
| `truss_global_stiffness` | `TrussGlobalStiffness` | Global truss stiffness |
| `frame_local_geometric_stiffness` | `LocalGeometricStiffness` | Local geometric stiffness |
| `frame_global_geometric_stiffness` | `GlobalGeometricStiffness` | Global geometric stiffness |
| `fef_uniform` | `FefUniform` | Uniform transverse load |
| `fef_partial_uniform` | `FefPartialUniform` | Partial uniform transverse load |
| `fef_point` | `FefPoint` | Transverse point load |
| `fef_couple` | `FefCouple` | Point couple |
| `frame_solve` | `Solve` | Frame displacements and reactions |
| `member_end_forces` | `MemberEndForces` | Local member-end forces |
| `frame_solve_with_axial` | `SolveWithAxial` | Frame with supplied axial forces |
| `frame_solve_p_delta` | `SolvePDelta` | Iterated P-Delta frame |
| `frame_solve_prescribed` | `SolvePrescribed` | Frame with prescribed displacements |
| `ldlt_solve` | `LdltSolve` | In-place dense LDLᵀ solve |
| `check_slices` | `CheckSlices` | Workspace and output slice checks |
| `work_len` | `WorkLen` | Workspace count n(n + 1) |
| `local_load` | `LocalLoad` | Load rotation to local axes |
| `projected_load` | `ProjectedLoad` | Load per horizontal projected length |
| `released_local_stiffness` | `ReleasedLocalStiffness` | Released local stiffness |
| `timoshenko_local_stiffness` | `TimoshenkoLocalStiffness` | Local shear-flexible stiffness |
| `timoshenko_global_stiffness` | `TimoshenkoGlobalStiffness` | Global shear-flexible stiffness |
| `released_fixed_end` | `ReleasedFixedEnd` | Released fixed-end forces |
| `spring_local_stiffness` | `SpringLocalStiffness` | Local stiffness with end springs |
| `spring_fixed_end` | `SpringFixedEnd` | Fixed-end forces with end springs |
| `fef_thermal` | `FefThermal` | Restrained thermal forces |
| `truss_solve` | `TrussSolve` | Truss displacements and reactions |
| `bar_forces` | `BarForces` | Axial bar forces |
| `truss_solve_imposed` | `TrussSolveImposed` | Truss with imposed strain and displacement |
| `bar_forces_imposed` | `BarForcesImposed` | Bar forces with imposed strain |
| `fef_linear` | `FefLinear` | Linearly varying transverse load |
| `fef_axial_uniform` | `FefAxialUniform` | Uniform axial load |
| `fef_axial_point` | `FefAxialPoint` | Axial point load |
| `section_forces` | `SectionForces` | Section forces with uniform loads |
| `section_deflection` | `SectionDeflection` | Section deflection with uniform load |
| `section_forces_point` | `SectionForcesPoint` | Section forces with a point load |
| `section_forces_linear` | `SectionForcesLinear` | Section forces with a linear load |
| `section_forces_couple` | `SectionForcesCouple` | Section forces with a couple |
| `section_deflection_point` | `SectionDeflectionPoint` | Section deflection with a point load |
| `section_deflection_couple` | `SectionDeflectionCouple` | Section deflection with a couple |
| `section_deflection_linear` | `SectionDeflectionLinear` | Section deflection with a linear load |

The names above are the functions in the public-function coverage map. Model
methods and public types have these names:

| Rust type or method | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Supported numeric types |
| `Bar` | `Bar` | Start, End, E, Area |
| `Member` | `Member` | Start, End, E, Area, Inertia, Release |
| `Support` | `Support` | Node, Fix, Spring in X, Y, rotation order |
| `NodalLoad` | `NodalLoad` | Node and global Force vector |
| `MemberLoad` | `MemberLoad` | Member and local unreleased Fef vector |
| `Truss` | `Truss` | Nodes, Bars, Supports, Loads |
| `Frame` | `Frame` | Nodes, Members, Supports, Loads, MemberLoads |
| `LinearLoad` | `LinearLoad` | W1, W2 at stations A, B |
| `Release` | `Release` | End moment release enum |
| `Release::Neither` | `ReleaseNeither` | Retain both end moments |
| `Release::Start` | `ReleaseStart` | Release start moment |
| `Release::End` | `ReleaseEnd` | Release end moment |
| `Release::Both` | `ReleaseBoth` | Release both moments |
| `Truss::check`, `Frame::check` | `Truss.Check`, `Frame.Check` | Validate model data |
| `Truss::dofs`, `Frame::dofs` | `Truss.Dofs`, `Frame.Dofs` | Total degrees of freedom |
| `Release` debug formatting | `Release.String` | Release name |
| Crate version | `Version` | Ported crate version |
| `Error` | `error` | Go error interface; variants below |

Units are neutral: let F mean force, L length and Θ temperature difference.
E has units F/L², Area L², Inertia L⁴, coordinates and translations L,
distributed loads F/L, moments F·L, thermal alpha 1/Θ, and temperature differences Θ.
Rotations are radians. Translational springs have units F/L; rotational springs
have units F·L per radian. Stiffness entries map displacement to force or moment.
Global X points right, Y up; moments and rotations are counterclockwise positive.
Local x points from start to end, and local y is x turned by +90 degrees.
End displacements are `[u1, v1, theta1, u2, v2, theta2]`; end forces on the member
are `[N1, V1, M1, N2, V2, M2]`. Bar axial force is positive in tension.

Use `n = model.Dofs()`, `make([]T, WorkLen(n))` for work, and n values each for
displacements and reactions. Count arithmetic must fit `int`. Force output slices
have one entry per bar or one six-value vector per member. Do not overlap mutable
buffers. Failed calls may overwrite them. Fixed components have zero displacement
unless prescribed; springs give reactions `-k*u`, and free reactions are zero.
Model checks require finite coordinates and loads, positive E, Area and Inertia,
distinct endpoints, valid indices, and finite nonnegative springs. A component
cannot be both fixed and on a spring. Trusses have no rotational restraints or
loads. Multiple supports combine; member loads add before release condensation.

## Errors

Use `errors.Is` for the category, including wrapped errors. Use `errors.As` with
a pointer to the error pointer to read its fields, as in the example below.
The three concrete types implement `Error` and `Is` methods.

| Rust variant | Go type | Go sentinel | Fields |
|---|---|---|---|
| `Error::InvalidInput` | `InvalidInputError` | `ErrInvalidInput` | Name, Reason |
| `Error::Unstable` | `UnstableError` | `ErrUnstable` | Dof |
| `Error::NoValue` | `NoValueError` | `ErrNoValue` | Reason |

Their error texts match the Rust `Display` templates:

```text
invalid input {name}: {reason}
unstable: the stiffness matrix is singular at dof {dof}
no value: {reason}
```

Invalid inputs report the first invalid argument in the function's check order;
model errors name the slice, such as `members`. An unstable error identifies the
global degree of freedom of a failed positive pivot. No value means valid inputs
could not produce a finite result, or a P-Delta iteration did not converge.
An input not finite in float32 is invalid; a nonfinite float32 result gives no value.

## Results and bits

Go functions follow the computation steps of the Rust code. Go's `math` routines
use algorithms that can differ from `libm`, and float32 math calls are computed
in float64 and rounded back to float32. Results can differ from Rust in the last
bits: they are not guaranteed to be bit-identical. The Go tests hold every replayed
result within its fixture row's tolerance, with the same bounds as the Rust tests.
Products that feed a sum are written `T(x*y) + z`; the explicit rounding prevents
an architecture from fusing the product and sum into an FMA.

The fixture bound is `|y - o| <= k * (eps * scale + tiny)`, where eps and tiny
belong to the chosen precision. Each row supplies its own scale and k. The
ill-conditioned mixed truss is excluded from float32 because its pivot test fails.
Fixture coverage is evidence for those cases, not an error bound for every model.

## Tests

The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, and the paired
float64/float32 files in `tests/data/`: `geometric`, `timoshenko`, `end_springs`,
`p_delta`, `truss_imposed`, `diagram_loads` and `diagram_deflection` (each `.tsv`
and `_f32.tsv`). They also check errors and mechanics properties.

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

Its Go steps use the following commands (from the repository root unless shown):

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`golangci-lint` uses `go/.golangci.yml` (found from the module directory).
The formatters must print nothing. The gate sets `GOTOOLCHAIN=local`,
`GOPROXY=off` and `GOWORK=off`, and clears `GOFLAGS`. Missing optional tools
print SKIPPED. Without a C compiler it runs ordinary tests instead of race tests.
The last successful gate line is `GATE GREEN`. The cross builds include
big-endian linux/s390x; they build packages without executing target binaries.

## Example

These snippets are function bodies from `go/example_test.go`, in package
`frame_test`, using the imports `errors`, `fmt` and `frame` shown above.
`TestDocsGoHoldsTheExample` keeps these marked snippets and their combined output
equal to the source. `TestDocsGoNamesEveryFunction` checks the API names.
All numeric output uses ten significant digits. The stiffness example and error
example use the first success and first `InvalidInput:e` rows for
`frame_local_stiffness` in `values.tsv`. The other executable examples cover
`LdltSolve`, `LocalLoad` and `Solve`; LDLᵀ has no standalone fixture row, so its
example uses the existing `TestLdltSolve` matrix.

```go
k, err := frame.LocalStiffness(200000000.0, 0.004, 8e-05, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("local stiffness row 0: %.10g\n", k[0])
```

```go
_, err := frame.LocalStiffness(0.0, 0.004, 8e-05, 4.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, frame.ErrInvalidInput))
var detail *frame.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument: %s\nreason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
local stiffness row 0: [200000 0 0 -200000 0 0]
invalid input: true
argument: e
reason: must be finite and greater than 0
error: invalid input e: must be finite and greater than 0
```
