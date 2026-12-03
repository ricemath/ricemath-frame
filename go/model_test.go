package frame

import (
	"errors"
	"math"
	"testing"
)

func modelError(t *testing.T, err error, name string) {
	t.Helper()
	if name == "" {
		if err != nil {
			t.Fatal(err)
		}
		return
	}
	var got *InvalidInputError
	if !errors.As(err, &got) || got.Name != name {
		t.Fatalf("error %v, want InvalidInput:%s", err, name)
	}
}

func TestBarTrussChecks(t *testing.T) {
	t.Run("f64", func(t *testing.T) { testTrussChecks[float64](t) })
	t.Run("f32", func(t *testing.T) { testTrussChecks[float32](t) })
}

func testTrussChecks[T Float](t *testing.T) {
	t.Helper()
	valid := func() Truss[T] {
		return Truss[T]{
			Nodes: [][2]T{{0, 0}, {4, 0}, {2, 3}}, Bars: []Bar[T]{{0, 1, 2e8, 1e-3}, {1, 2, 2e8, 1e-3}},
			Supports: []Support[T]{{Node: 0, Fix: [3]bool{true, true, false}}}, Loads: []NodalLoad[T]{{2, [3]T{1, -2, 0}}},
		}
	}
	for _, tc := range []struct {
		name, input string
		change      func(*Truss[T])
	}{
		{"valid", "", func(*Truss[T]) {}},
		{"node", "nodes", func(f *Truss[T]) { f.Nodes[0][1] = T(math.NaN()); f.Bars[0].End = 9 }},
		{"end index", "bars", func(f *Truss[T]) { f.Bars[0].End = 3 }},
		{"negative index", "bars", func(f *Truss[T]) { f.Bars[0].Start = -1 }},
		{"same index", "bars", func(f *Truss[T]) { f.Bars[0].End = 0 }},
		{"area", "bars", func(f *Truss[T]) { f.Bars[0].Area = -1 }},
		{"modulus", "bars", func(f *Truss[T]) { f.Bars[0].E = T(math.Inf(1)) }},
		{"coincident", "bars", func(f *Truss[T]) { f.Nodes[1] = f.Nodes[0] }},
		{"support index", "supports", func(f *Truss[T]) { f.Supports[0].Node = 3 }},
		{"support negative index", "supports", func(f *Truss[T]) { f.Supports[0].Node = -1 }},
		{"rotation fix", "supports", func(f *Truss[T]) { f.Supports[0].Fix[2] = true }},
		{"rotation spring", "supports", func(f *Truss[T]) { f.Supports[0].Spring[2] = 1 }},
		{"fixed spring", "supports", func(f *Truss[T]) { f.Supports[0].Spring[0] = 5 }},
		{"negative spring", "supports", func(f *Truss[T]) { f.Supports[0].Spring[1] = -1 }},
		{"nan spring", "supports", func(f *Truss[T]) { f.Supports[0].Spring[2] = T(math.NaN()) }},
		{"moment", "loads", func(f *Truss[T]) { f.Loads[0].Force[2] = 1 }},
		{"load index", "loads", func(f *Truss[T]) { f.Loads[0].Node = 9 }},
		{"load negative index", "loads", func(f *Truss[T]) { f.Loads[0].Node = -1 }},
		{"load infinity", "loads", func(f *Truss[T]) { f.Loads[0].Force[0] = T(math.Inf(1)) }},
	} {
		t.Run(tc.name, func(t *testing.T) { f := valid(); tc.change(&f); modelError(t, f.Check(), tc.input) })
	}
	f := valid()
	if f.Dofs() != 6 {
		t.Fatal(f.Dofs())
	}
	modelError(t, (Truss[T]{}).Check(), "")
	// Checks follow field order even when several fields are invalid.
	f.Bars[0].E = 0
	f.Supports[0].Node = 9
	f.Loads[0].Node = 9
	modelError(t, f.Check(), "bars")
	f.Bars = nil
	modelError(t, f.Check(), "supports")
	f.Supports = nil
	modelError(t, f.Check(), "loads")
}

func TestFrameMemberLoadChecks(t *testing.T) {
	t.Run("f64", func(t *testing.T) { testFrameChecks[float64](t) })
	t.Run("f32", func(t *testing.T) { testFrameChecks[float32](t) })
}

func testFrameChecks[T Float](t *testing.T) {
	t.Helper()
	valid := func() Frame[T] {
		return Frame[T]{Nodes: [][2]T{{0, 0}, {4, 0}}, Members: []Member[T]{{0, 1, 2e8, 4e-3, 8e-5, ReleaseNeither}}}
	}
	for _, tc := range []struct {
		name, input string
		change      func(*Frame[T])
	}{
		{"valid", "", func(*Frame[T]) {}},
		{"node", "nodes", func(f *Frame[T]) { f.Nodes[0][0] = T(math.Inf(1)) }},
		{"end", "members", func(f *Frame[T]) { f.Members[0].End = 2 }},
		{"same end", "members", func(f *Frame[T]) { f.Members[0].End = 0 }},
		{"coincident", "members", func(f *Frame[T]) { f.Nodes[1] = f.Nodes[0] }},
		{"modulus", "members", func(f *Frame[T]) { f.Members[0].E = 0 }},
		{"area", "members", func(f *Frame[T]) { f.Members[0].Area = T(math.NaN()) }},
		{"inertia", "members", func(f *Frame[T]) { f.Members[0].Inertia = 0 }},
		{"member load index", "member_loads", func(f *Frame[T]) { f.MemberLoads = []MemberLoad[T]{{Member: 1}} }},
		{"negative member load", "member_loads", func(f *Frame[T]) { f.MemberLoads = []MemberLoad[T]{{Member: -1}} }},
		{"member load finite", "member_loads", func(f *Frame[T]) { f.MemberLoads = []MemberLoad[T]{{Fef: [6]T{0, T(math.Inf(1))}}} }},
		{"rotational spring", "", func(f *Frame[T]) {
			f.Supports = []Support[T]{{Node: 1, Fix: [3]bool{false, true, false}, Spring: [3]T{0, 0, 3}}}
		}},
		{"moment allowed", "", func(f *Frame[T]) { f.Loads = []NodalLoad[T]{{1, [3]T{0, 0, 1}}} }},
	} {
		t.Run(tc.name, func(t *testing.T) { f := valid(); tc.change(&f); modelError(t, f.Check(), tc.input) })
	}
	f := valid()
	if f.Dofs() != 6 {
		t.Fatal(f.Dofs())
	}
	for r := ReleaseNeither; r <= ReleaseBoth; r++ {
		f.Members[0].Release = r
		modelError(t, f.Check(), "")
	}
	modelError(t, (Frame[T]{}).Check(), "")
}

func TestCheckSlices(t *testing.T) {
	if WorkLen(6) != 42 || WorkLen(0) != 0 {
		t.Fatal("work length")
	}
	for _, tc := range []struct {
		n, w, d, r int
		name       string
	}{
		{6, 42, 6, 6, ""},
		{6, 43, 6, 6, ""},
		{6, 41, 5, 5, "work"},
		{6, 42, 5, 5, "disp"},
		{6, 42, 6, 5, "react"},
		{6, 42, 7, 6, "disp"},
		{6, 42, 6, 7, "react"},
		{0, 0, 0, 0, ""},
	} {
		modelError(t, CheckSlices(tc.n, make([]float64, tc.w), make([]float64, tc.d), make([]float64, tc.r)), tc.name)
	}
}

func TestRelease(t *testing.T) {
	for r, want := range []string{"Neither", "Start", "End", "Both"} {
		if got := Release(r).String(); got != want {
			t.Fatalf("%d: %s", r, got)
		}
	}
	if Release(-1).String() != "Release(-1)" || Release(4).String() != "Release(4)" {
		t.Fatal("unknown release")
	}
}

// Given split uniform spans, the two fixed-end vectors sum to the whole span.
func TestMemberLoadSpanSuperposition(t *testing.T) {
	t.Run("f64", func(t *testing.T) { testSpanSuperposition[float64](t) })
	t.Run("f32", func(t *testing.T) { testSpanSuperposition[float32](t) })
}

func testSpanSuperposition[T Float](t *testing.T) {
	t.Helper()
	for _, w := range []T{3, -1.5} {
		full := must(FefUniform(w, T(4)))
		whole := must(FefPartialUniform(w, 0, 4, 4))
		for i, v := range full {
			if abs(v-whole[i]) > 64*epsilon[T]()*(abs(v)+abs(whole[i])) {
				t.Fatalf("whole span entry %d", i)
			}
		}
		for _, c := range []T{0.5, 1, 2.5, 3.25} {
			left := must(FefPartialUniform(w, 0, c, 4))
			right := must(FefPartialUniform(w, c, 4, 4))
			for i, v := range full {
				if abs(left[i]+right[i]-v) > 64*epsilon[T]()*(abs(left[i])+abs(right[i])+abs(v)) {
					t.Fatalf("split %g entry %d", c, i)
				}
			}
		}
	}
}

func TestFrameValidationOrder(t *testing.T) {
	f := Frame[float64]{
		Nodes: [][2]float64{{0, 0}, {4, 0}}, Members: []Member[float64]{{0, 1, 1, 1, 1, ReleaseNeither}},
		Supports: []Support[float64]{{Node: 9}}, Loads: []NodalLoad[float64]{{Node: 9}}, MemberLoads: []MemberLoad[float64]{{Member: 9}},
	}
	modelError(t, f.Check(), "supports")
	f.Supports = nil
	modelError(t, f.Check(), "loads")
	f.Loads = nil
	modelError(t, f.Check(), "member_loads")
	// Indices are checked before properties, which are checked before length.
	f.Members[0].End = 9
	f.Members[0].E = 0
	var got *InvalidInputError
	if err := f.Check(); !errors.As(err, &got) || got.Reason != "a node index is out of range, or start equals end" {
		t.Fatal(err)
	}
	f.Members[0].End = 1
	f.Nodes[1] = f.Nodes[0]
	if err := f.Check(); !errors.As(err, &got) || got.Reason != "a value must be finite and greater than 0" {
		t.Fatal(err)
	}
	f.Members[0].E = 1
	if err := f.Check(); !errors.As(err, &got) || got.Reason != "the two end nodes are at one point" {
		t.Fatal(err)
	}
}
