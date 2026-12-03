package frame

import (
	"errors"
	"math"
	"testing"
)

func modelError(t *testing.T, err error, name string) {
	t.Helper()
	var got *InvalidInputError
	if (name == "" && err != nil) || (name != "" && (!errors.As(err, &got) || got.Name != name)) {
		t.Fatalf("error %v, want InvalidInput:%s (empty means success)", err, name)
	}
}

func TestFrameBarMemberNodalLoadChecks(t *testing.T) {
	testModelChecks[float64](t)
	testModelChecks[float32](t)
}

// Given shared model fields, checks reject the first invalid field for both precisions.
func testModelChecks[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name   string
		change func(*Frame[T])
	}{
		{"", func(*Frame[T]) {}},
		{"nodes", func(f *Frame[T]) { f.Nodes[0][0] = T(math.NaN()); f.Members[0].End = 9 }},
		{"members", func(f *Frame[T]) { f.Members[0].Start = -1 }},
		{"members", func(f *Frame[T]) { f.Members[0].End = 9 }},
		{"members", func(f *Frame[T]) { f.Members[0].End = 0 }},
		{"members", func(f *Frame[T]) { f.Nodes[1] = f.Nodes[0] }},
		{"members", func(f *Frame[T]) { f.Members[0].E = T(math.Inf(1)) }},
		{"members", func(f *Frame[T]) { f.Members[0].Area = -1 }},
		{"supports", func(f *Frame[T]) { f.Supports[0].Node = -1 }},
		{"supports", func(f *Frame[T]) { f.Supports[0].Node = 9; f.Loads[0].Node = 9 }},
		{"supports", func(f *Frame[T]) { f.Supports[0].Spring[0] = -1 }},
		{"supports", func(f *Frame[T]) { f.Supports[0].Spring[0] = T(math.NaN()) }},
		{"supports", func(f *Frame[T]) { f.Supports[0].Fix[0] = true; f.Supports[0].Spring[0] = 1 }},
		{"loads", func(f *Frame[T]) { f.Loads[0].Node = -1 }},
		{"loads", func(f *Frame[T]) { f.Loads[0].Node = 9; f.MemberLoads[0].Member = 9 }},
		{"loads", func(f *Frame[T]) { f.Loads[0].Force[0] = T(math.Inf(1)) }},
		{"member_loads", func(f *Frame[T]) { f.MemberLoads[0].Member = -1 }},
		{"member_loads", func(f *Frame[T]) { f.MemberLoads[0].Member = 1 }},
		{"member_loads", func(f *Frame[T]) { f.MemberLoads[0].Fef[1] = T(math.Inf(1)) }},
	} {
		f := Frame[T]{Nodes: [][2]T{{0, 0}, {4, 0}}, Members: []Member[T]{{0, 1, 2, 3, 4, ReleaseNeither}}, Supports: []Support[T]{{}}, Loads: []NodalLoad[T]{{}}, MemberLoads: []MemberLoad[T]{{}}}
		tc.change(&f)
		modelError(t, f.Check(), tc.name)
		m := f.Members[0]
		tr := Truss[T]{f.Nodes, []Bar[T]{{m.Start, m.End, m.E, m.Area}}, f.Supports, f.Loads}
		name := tc.name
		if name == "members" {
			name = "bars"
		}
		if name == "member_loads" {
			name = ""
		}
		modelError(t, tr.Check(), name)
		if f.Dofs() != 6 || tr.Dofs() != 4 {
			t.Fatal("dofs")
		}
	}
	modelError(t, (Frame[T]{}).Check(), "")
	modelError(t, (Truss[T]{}).Check(), "")
	modelError(t, (Frame[T]{Nodes: [][2]T{{0, 0}, {1, 0}}, Members: []Member[T]{{0, 1, 1, 1, 0, ReleaseBoth}}}).Check(), "members")
	modelError(t, (Truss[T]{Nodes: [][2]T{{0, 0}}, Supports: []Support[T]{{Fix: [3]bool{false, false, true}}}}).Check(), "supports")
	modelError(t, (Truss[T]{Nodes: [][2]T{{0, 0}}, Supports: []Support[T]{{Spring: [3]T{0, 0, 1}}}}).Check(), "supports")
	load := []NodalLoad[T]{{Force: [3]T{0, 0, 1}}}
	modelError(t, (Frame[T]{Nodes: [][2]T{{0, 0}}, Loads: load}).Check(), "")
	modelError(t, (Truss[T]{Nodes: [][2]T{{0, 0}}, Loads: load}).Check(), "loads")
}

func TestCheckSlicesRelease(t *testing.T) {
	if WorkLen(6) != 42 || WorkLen(0) != 0 {
		t.Fatal("work length")
	}
	for _, tc := range []struct {
		w, d, r int
		name    string
	}{
		{42, 6, 6, ""}, {43, 6, 6, ""}, {41, 5, 5, "work"}, {42, 5, 5, "disp"}, {42, 6, 5, "react"}, {42, 7, 6, "disp"}, {42, 6, 7, "react"},
	} {
		modelError(t, CheckSlices(6, make([]float64, tc.w), make([]float64, tc.d), make([]float64, tc.r)), tc.name)
	}
	modelError(t, CheckSlices[float32](0, nil, nil, nil), "")
	for i, want := range []string{"Neither", "Start", "End", "Both", "Release(4)"} {
		if Release(i).String() != want {
			t.Fatal(i, want)
		}
	}
	if Release(-1).String() != "Release(-1)" {
		t.Fatal("negative release")
	}
}
