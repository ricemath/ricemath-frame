package frame_test

import (
	"errors"
	"fmt"

	frame "github.com/ricemath/ricemath-frame-rust/go"
)

func ExampleFrame_localStiffness() {
	// docs:start
	k, err := frame.LocalStiffness(200000000.0, 0.004, 8e-05, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("local stiffness row 0: %.10g\n", k[0])
	// docs:end

	// Output:
	// local stiffness row 0: [200000 0 0 -200000 0 0]
}

func ExampleLdltSolve() {
	// LdltSolve has no standalone fixture row; use the matrix of TestLdltSolve.
	a := []float64{4, 2, 0, 2, 5, 1, 0, 1, 3}
	b := []float64{0, -5, 7}
	if err := frame.LdltSolve(a, b); err != nil {
		panic(err)
	}
	fmt.Printf("solution: %.10g\n", b)
	// Output:
	// solution: [1 -2 3]
}

func ExampleLocalLoad() {
	load, err := frame.LocalLoad(0.0, -10.0, [2]float64{0, 0}, [2]float64{3, 4})
	if err != nil {
		panic(err)
	}
	fmt.Printf("local load: %.10g\n", load)
	// Output:
	// local load: [-8 -6]
}

func ExampleFrame_solve() {
	model := frame.Frame[float64]{
		Nodes:    [][2]float64{{0, 0}, {4, 0}},
		Members:  []frame.Member[float64]{{Start: 0, End: 1, E: 200000000, Area: 0.004, Inertia: 8e-05, Release: frame.ReleaseNeither}},
		Supports: []frame.Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
		Loads:    []frame.NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -10, 5}}},
	}
	work := make([]float64, frame.WorkLen(model.Dofs()))
	disp, react := make([]float64, model.Dofs()), make([]float64, model.Dofs())
	if err := frame.Solve(&model, work, disp, react); err != nil {
		panic(err)
	}
	fmt.Printf("displacements: %.10g\nreactions: %.10g\n", disp, react)
	// Output:
	// displacements: [0 0 0 0 -0.01083333333 -0.00375]
	// reactions: [0 10 35 -0 0 0]
}

func Example_errors() {
	// docs:start
	_, err := frame.LocalStiffness(0.0, 0.004, 8e-05, 4.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, frame.ErrInvalidInput))
	var detail *frame.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: e
	// reason: must be finite and greater than 0
	// error: invalid input e: must be finite and greater than 0
}
