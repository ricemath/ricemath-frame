package main

import (
	"fmt"

	frame "ricemath.com/frame"
)

func example0() {
	r, err := frame.LocalStiffness(200000.0, 0.01, 0.0001, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 0: %.10g\n", r[0])
}

func example1() {
	r, err := frame.GlobalStiffness(200000.0, 0.01, 0.0001, [2]float64{0, 0}, [2]float64{3, 4})
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 0: %.10g\n", r[0])
}

func example2() {
	r, err := frame.TrussGlobalStiffness(200000.0, 0.01, [2]float64{0, 0}, [2]float64{3, 4})
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 0: %.10g\n", r[0])
}

func example3() {
	r, err := frame.LocalGeometricStiffness(100.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 0: %.10g\n", r[0])
}

func example4() {
	r, err := frame.GlobalGeometricStiffness(100.0, [2]float64{0, 0}, [2]float64{3, 4})
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 0: %.10g\n", r[0])
}

func example5() {
	r, err := frame.FefUniform(-10.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example6() {
	r, err := frame.FefPartialUniform(-10.0, 1.0, 3.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example7() {
	r, err := frame.FefPoint(-20.0, 1.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example8() {
	r, err := frame.FefCouple(15.0, 1.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example9() {
	a := []float64{4, 1, 1, 3}
	b := []float64{1, 2}
	if err := frame.LdltSolve(a, b); err != nil {
		panic(err)
	}
	fmt.Printf("x: %.10g\n", b)
}

func example10() {
	r := frame.WorkLen(6)
	fmt.Printf("work numbers: %d\n", r)
}

func example11() {
	err := frame.CheckSlices(6, make([]float64, 42), make([]float64, 6), make([]float64, 6))
	fmt.Printf("lists fit: %t\n", err == nil)
}

func example12() {
	r, err := frame.LocalLoad(3.0, -10.0, [2]float64{0, 0}, [2]float64{4, 0})
	if err != nil {
		panic(err)
	}
	fmt.Printf("along, across: %.10g\n", r)
}

func example13() {
	r, err := frame.ProjectedLoad(-2.0, [2]float64{0, 0}, [2]float64{4, 3})
	if err != nil {
		panic(err)
	}
	fmt.Printf("along, across: %.10g\n", r)
}

func example14() {
	r, err := frame.ReleasedLocalStiffness(200000.0, 0.01, 0.0001, 4.0, frame.ReleaseEnd)
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 1: %.10g\n", r[1])
}

func example15() {
	r, err := frame.TimoshenkoLocalStiffness(200000.0, 80000.0, 0.01, 0.005, 0.0001, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 1: %.10g\n", r[1])
}

func example16() {
	r, err := frame.TimoshenkoGlobalStiffness(200000.0, 80000.0, 0.01, 0.005, 0.0001, [2]float64{0, 0}, [2]float64{3, 4})
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 1: %.10g\n", r[1])
}

func example17() {
	fef, err := frame.FefUniform(-10.0, 4.0)
	if err != nil {
		panic(err)
	}
	r, err := frame.ReleasedFixedEnd(4.0, fef, frame.ReleaseStart)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example18() {
	r, err := frame.SpringLocalStiffness(200000.0, 0.01, 0.0001, 4.0, 500.0, 800.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("row 1: %.10g\n", r[1])
}

func example19() {
	fef, err := frame.FefUniform(-10.0, 4.0)
	if err != nil {
		panic(err)
	}
	r, err := frame.SpringFixedEnd(200000.0, 0.0001, 4.0, 500.0, 800.0, fef)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example20() {
	r, err := frame.FefThermal(200000.0, 0.01, 0.0001, 1.2e-05, 20.0, 5.0, 0.3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example21() {
	r, err := frame.FefLinear(0.0, -12.0, 0.0, 4.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example22() {
	r, err := frame.FefAxialUniform(2.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example23() {
	r, err := frame.FefAxialPoint(8.0, 1.0, 4.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("end forces: %.10g\n", r)
}

func example24() {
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
}

func example25() {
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
}

func example26() {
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
}

func example27() {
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
}

func example28() {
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
}

func example29() {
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
}

func example30() {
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
}

func example31() {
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
}

func example32() {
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
}

func example33() {
	r, err := frame.SectionForces([6]float64{0, 20, 13.3333333333, 0, 20, -13.3333333333}, -10.0, 0.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("N, V, M: %.10g\n", r)
}

func example34() {
	r, err := frame.SectionDeflection([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, -10.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u, v: %.10g\n", r)
}

func example35() {
	r, err := frame.SectionForcesPoint([6]float64{0, 15, 10, 0, 5, -5}, -20.0, 1.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("N, V, M: %.10g\n", r)
}

func example36() {
	r, err := frame.SectionForcesLinear([6]float64{0, 12, 8, 0, 12, -8}, 0.0, -12.0, 0.0, 4.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("N, V, M: %.10g\n", r)
}

func example37() {
	r, err := frame.SectionForcesCouple([6]float64{0, 3, 2, 0, -3, 1}, 15.0, 1.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("N, V, M: %.10g\n", r)
}

func example38() {
	r, err := frame.SectionDeflectionPoint([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, -20.0, 1.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u, v: %.10g\n", r)
}

func example39() {
	r, err := frame.SectionDeflectionCouple([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, 15.0, 1.0, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u, v: %.10g\n", r)
}

func example40() {
	r, err := frame.SectionDeflectionLinear([6]float64{0, 0, 0, 0, -0.01, -0.004}, 200000.0, 0.0001, frame.LinearLoad[float64]{W1: 0, W2: -12, A: 0, B: 4}, 4.0, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u, v: %.10g\n", r)
}

func main() {
	fmt.Println("=== 0")
	example0()
	fmt.Println("=== 1")
	example1()
	fmt.Println("=== 2")
	example2()
	fmt.Println("=== 3")
	example3()
	fmt.Println("=== 4")
	example4()
	fmt.Println("=== 5")
	example5()
	fmt.Println("=== 6")
	example6()
	fmt.Println("=== 7")
	example7()
	fmt.Println("=== 8")
	example8()
	fmt.Println("=== 9")
	example9()
	fmt.Println("=== 10")
	example10()
	fmt.Println("=== 11")
	example11()
	fmt.Println("=== 12")
	example12()
	fmt.Println("=== 13")
	example13()
	fmt.Println("=== 14")
	example14()
	fmt.Println("=== 15")
	example15()
	fmt.Println("=== 16")
	example16()
	fmt.Println("=== 17")
	example17()
	fmt.Println("=== 18")
	example18()
	fmt.Println("=== 19")
	example19()
	fmt.Println("=== 20")
	example20()
	fmt.Println("=== 21")
	example21()
	fmt.Println("=== 22")
	example22()
	fmt.Println("=== 23")
	example23()
	fmt.Println("=== 24")
	example24()
	fmt.Println("=== 25")
	example25()
	fmt.Println("=== 26")
	example26()
	fmt.Println("=== 27")
	example27()
	fmt.Println("=== 28")
	example28()
	fmt.Println("=== 29")
	example29()
	fmt.Println("=== 30")
	example30()
	fmt.Println("=== 31")
	example31()
	fmt.Println("=== 32")
	example32()
	fmt.Println("=== 33")
	example33()
	fmt.Println("=== 34")
	example34()
	fmt.Println("=== 35")
	example35()
	fmt.Println("=== 36")
	example36()
	fmt.Println("=== 37")
	example37()
	fmt.Println("=== 38")
	example38()
	fmt.Println("=== 39")
	example39()
	fmt.Println("=== 40")
	example40()
}
