# Go library

The pure Go package `frame` ports every public Rust function for plane frame and truss mechanics.
Use consistent units. An engineer must check the model, loads and results; the package makes no design checks.

## Status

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
| 9 | cgo package | Done |

## Use

Module `ricemath.com/frame`, package `frame`, requires Go 1.24 or newer and only the standard library.
Install it from the module proxy:

```sh
go get ricemath.com/frame@latest
```

See [go/README.md](../go/README.md) for the install steps and an example.
Import as `frame "ricemath.com/frame"`.

## API

The type set `Float` supports `float32`, `float64` and types with either underlying type.
Matrices and small vectors are fixed arrays. Solvers write caller-provided slices and return `error`;
small-result functions return `(value, error)`. `WorkLen` returns a count. Solvers allocate internal indexing storage.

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
| `Release::Neither`, `Release::Start`, `Release::End`, `Release::Both` | `ReleaseNeither`, `ReleaseStart`, `ReleaseEnd`, `ReleaseBoth` | Retain or release end moments |
| `Truss::check`, `Frame::check` | `Truss.Check`, `Frame.Check` | Validate model data |
| `Truss::dofs`, `Frame::dofs` | `Truss.Dofs`, `Frame.Dofs` | Total degrees of freedom |
| `Error` | `error` | Go error interface; variants below |

Units are neutral: use consistent force F, length L and temperature Θ. E is F/L², Area L², Inertia L⁴,
translations L, distributed loads F/L, moments F·L and thermal alpha 1/Θ. Rotations are radians.
Global X is right, Y up, and rotations counterclockwise. Local x runs start to end; local y turns x by +90 degrees.

## Errors

Use `errors.Is` for the category and `errors.As` to read fields through a pointer to the error pointer (example below).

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

Invalid input reports the first bad argument; model errors name the slice. Unstable identifies the global pivot dof.
No value means a nonfinite result or failure to converge. A nonfinite float32 input is invalid; a nonfinite result is no value.

## Results and bits

Go functions follow the computation steps of the Rust code. Go's `math` routines use algorithms that can differ from
`libm`, and float32 math calls are computed in float64 and rounded back to float32. Results can differ from Rust in the
last bits: they are not guaranteed to be bit-identical. The Go tests hold every replayed result within its fixture row's
tolerance, with the same bounds as the Rust tests. Products that feed a sum are written `T(x*y) + z`; the explicit
rounding prevents an architecture from fusing the product and sum into an FMA.

## Tests

The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, and the paired float64/float32 files in
`tests/data/`: `geometric`, `timoshenko`, `semi_rigid`, `p_delta`, `truss_imposed`, `diagram_loads` and
`diagram_deflection` (each `.tsv` and `_f32.tsv`). They also check errors and mechanics properties.

Run `nice -n 10 tools/gate.sh` from the repository root. Its Go steps are:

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

`golangci-lint` uses `go/.golangci.yml`. Formatters must print nothing. Missing optional tools print SKIPPED.
The gate runs offline with `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOWORK=off` and empty `GOFLAGS`; success ends `GATE GREEN`.
Without a C compiler it runs ordinary tests. Cross builds include big-endian linux/s390x without executing target binaries.

## Example

These bodies from `go/example_test.go` use `errors`, `fmt` and the `frame` import above; numeric output has ten significant digits.
The document tests check the marked snippets, output and all 41 function names. Stiffness and errors use the first good
and `InvalidInput:e` fixture rows. Other examples cover `LocalLoad`, `Solve` and `LdltSolve`; the latter uses
`TestLdltSolve`’s matrix because LDLᵀ has no standalone fixture row.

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

## cgo package

Import `ricemath.com/frame/cgo` as `framecgo` to get the
Rust results through the C library. Build the static library first, then build
with cgo enabled and a C compiler:

```sh
cargo build --release -p ricemath-frame-capi
cd go
CGO_ENABLED=1 go test -race ./cgo
```

Small-result functions use the names of package `frame`, with `float64`
arguments; the `F32` suffix selects `float32`. Models use `frame.Truss` and
`frame.Frame`; `TrussCheck` and `FrameCheck` run the C checks. `WorkLen` has the
same integer preconditions as the pure Go function and panics on overflow.
Errors support `errors.As` with the error types of package `frame`. Each call
owns its error details and model storage, so independent calls may run concurrently.
The package comment lists the functions that have no C counterpart and remain
pure Go only. The current C header declares no callback API.

With `CGO_ENABLED=0`, only the package documentation is built. The static
library is needed only for cgo builds. The current link flags target host
systems with `dl`, `pthread` and `m` libraries.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/`, CPU model
Intel Xeon E5-2650 v4 @ 2.20GHz:

| Benchmark | ns/op |
|---|---:|
| FrameLocalStiffnessGo | 38797 |
| FrameLocalStiffnessCgo | 26748 |
| FefLinearGo | 11702 |
| FefLinearCgo | 10359 |

One iteration includes cold-call costs; these numbers are an example, not a
throughput estimate. Choose pure Go by default for simple builds, cross builds
and standard-library-only use. Choose cgo when the Rust implementation's results are
required. Agreement tests replay both precision fixtures: equal bits on
2282/2386 successful f64 rows and 2287/2287 successful f32 rows in this run;
all results meet their oracle and cross-package tolerance bounds.

## Numbers with an uncertainty

A function with `U` at the end of its name takes one `Measured` (value, standard deviation) for
each input, in the order of the plain function. Plain calls do not change.

```go
plain, _ := frame.FefUniform(-10.0, 4.0)
out, _ := frame.FefUniformU(frame.Measured{Value: -10, StdDev: 0.5}, frame.Measured{Value: 4, StdDev: 0.1})
// out[2].Value equals plain[2]; out[2].StdDev, out[2].Gradient and out[2].Warning are new.
```

The `Propagate` form (for example `FefUniformPropagate`) takes slices of values and standard
deviations and an optional correlation matrix. An input within 2 standard deviations of its limit
gives the result with a `near_limit: <input>` warning. A bad standard deviation gives a
`*BadStdDevError`; a bad matrix gives a `*BadCorrelationError`. Every function with an uncertainty form in the C header has a `U` and a `Propagate` form: the
`Fef*` functions (`FefUniform`, `FefPartialUniform`, `FefPoint`, `FefCouple`, `FefLinear`,
`FefAxialUniform`, `FefAxialPoint`, `FefThermal`), `LocalStiffness`, `LocalGeometricStiffness`,
`LocalStiffness3`, `AmplifyPDeltaAF3`, `InclinedRotation`, `ReleasedLocalStiffness`,
`SpringLocalStiffness` and `TimoshenkoLocalStiffness`. A test reads the C header and fails when one is missing.
`go/testdata/uncertain_reference.tsv` is a copy of
`tests/data/uncertain_reference.tsv`; a test checks that they are equal.
