package frame

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func frameModel[T Float](d data[T]) (f Frame[T]) {
	f.Nodes = d.nodes
	for _, m := range d.members {
		f.Members = append(f.Members, Member[T]{m.start, m.end, m.e, m.area, m.inertia, Release(m.release)})
	}
	for _, s := range d.supports {
		f.Supports = append(f.Supports, Support[T]{s.node, s.fix, s.spring})
	}
	for _, l := range d.loads {
		f.Loads = append(f.Loads, NodalLoad[T]{l.node, l.force})
	}
	for _, l := range d.memberLoads {
		f.MemberLoads = append(f.MemberLoads, MemberLoad[T]{l.member, l.fef})
	}
	return f
}

func frameBuffers[T Float](f *Frame[T]) (w, u, r []T) {
	return make([]T, WorkLen(f.Dofs())), make([]T, f.Dofs()), make([]T, f.Dofs())
}

func frameReplay[T Float](t *testing.T) {
	t.Helper()
	solvers := []func(*Frame[T], []T, []T, []T) error{FrameSolve[T], func(f *Frame[T], w, u, r []T) error {
		return FrameSolveWithAxial(f, make([]T, len(f.Members)), w, u, r)
	}, func(f *Frame[T], w, u, r []T) error { return FrameSolvePrescribed(f, make([]T, f.Dofs()), w, u, r) }, func(f *Frame[T], w, u, r []T) error {
		_, err := FrameSolvePDelta(f, 1, T(1), make([]T, len(f.Members)), w, u, r)
		return err
	}}
	for mode, solve := range append(solvers, FrameSolve[T]) {
		name, counts := "frame_solve", [3]int{156, 6, 150}
		if mode == 4 {
			name, counts = "member_end_forces", [3]int{114, 6, 108}
		}
		rep := replay(t, name, func(a []T) (T, error) {
			d := frame(a)
			f := frameModel(d)
			w, u, r := frameBuffers(&f)
			if err := solve(&f, w, u, r); err != nil {
				return 0, err
			}
			if mode != 4 {
				return pick(d, u, r), nil
			}
			q := make([][6]T, len(f.Members))
			err := MemberEndForces(&f, u, q)
			return q[d.index/6][d.index%6], err
		})
		if rep.counts() != counts {
			t.Fatal(rep)
		}
		t.Logf("%s mode %d: %+v", fileOf[T](), mode, rep)
	}
}
func TestFrameSolveReplays(t *testing.T) { frameReplay[float64](t); frameReplay[float32](t) }
func vectorNumbers(s string) []float64 {
	parts := strings.Split(s, ",")
	v := make([]float64, len(parts))
	for i, p := range parts {
		v[i] = num(p)
	}
	return v
}

func pDeltaReplay[T Float](t *testing.T) {
	t.Helper()
	name, tol := "p_delta.tsv", T(1e-12)
	if is32[T]() {
		name, tol = "p_delta_f32.tsv", T(1e-5)
	}
	contents, err := os.ReadFile("../tests/data/" + name)
	if err != nil {
		t.Fatal(err)
	}
	counts := [2]int{}
	for _, line := range strings.Split(strings.TrimSpace(string(contents)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		cols := strings.Split(line, "\t")
		nums := vectorNumbers(cols[1])
		a := make([]T, len(nums))
		for i, v := range nums {
			a[i] = T(v)
		}
		f := frameModel(frame(a))
		axial := append([]T(nil), a[len(a)-len(f.Members):]...)
		w, u, r := frameBuffers(&f)
		if cols[0] == "frame_solve_p_delta" {
			_, err = FrameSolvePDelta(&f, 200, tol, axial, w, u, r)
		} else {
			err = FrameSolveWithAxial(&f, axial, w, u, r)
		}
		if cols[2] != "-" {
			if !errorMatches(cols[2], err) {
				t.Fatal(err)
			}
			counts[1]++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		oracle, scale, x := vectorNumbers(cols[3]), vectorNumbers(cols[4]), vectorNumbers(cols[6])
		actual := append(u, r...)
		if len(oracle) != len(actual) {
			t.Fatal("vector length")
		}
		for i, v := range actual {
			if math.Abs(float64(v)-oracle[i]) > num(cols[5])*float64(epsilon[T]())*scale[i] || math.Abs(x[i]-oracle[i]) > 1e-9*scale[i] {
				t.Fatalf("%s entry %d: %g", name, i, v)
			}
		}
		counts[0]++
	}
	if counts != [2]int{24, 2} {
		t.Fatal(counts)
	}
	t.Logf("%s: %v", name, counts)
}

func TestFrameSolvePDeltaOracleBoundsAndErrors(t *testing.T) {
	pDeltaReplay[float64](t)
	pDeltaReplay[float32](t)
}

// Given a mechanism or short slices, when solved, then errors name the global pivot or first bad input.
func TestFrameSolveMechanismAndSliceErrors(t *testing.T) {
	f := Frame[float64]{Nodes: [][2]float64{{0, 0}, {4, 0}}, Members: []Member[float64]{{0, 1, 128, 2, 0.5, ReleaseBoth}}, Supports: []Support[float64]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{true, true, false}}}}
	w, u, r := frameBuffers(&f)
	var unstable *UnstableError
	if err := FrameSolve(&f, w, u, r); !errors.As(err, &unstable) || unstable.Dof != 2 {
		t.Fatal(err)
	}
	for _, c := range []struct {
		err  error
		name string
	}{{FrameSolve(&f, nil, nil, nil), "work"}, {FrameSolve(&f, w, nil, nil), "disp"}, {FrameSolve(&f, w, u, nil), "react"}, {MemberEndForces(&f, nil, nil), "disp"}, {MemberEndForces(&f, u, nil), "out"}} {
		var bad *InvalidInputError
		if !errors.As(c.err, &bad) || bad.Name != c.name {
			t.Fatal(c.err)
		}
	}
}
