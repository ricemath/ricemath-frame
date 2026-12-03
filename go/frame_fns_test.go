package frame

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-frame-rust/go/internal/fixture"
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

func frameReplay[T Float](t *testing.T) {
	solvers := []func(*Frame[T], []T, []T, []T) error{Solve[T], func(f *Frame[T], w, u, r []T) error { return SolvePrescribed(f, make([]T, f.Dofs()), w, u, r) }}
	solvers = append(solvers, func(f *Frame[T], w, u, r []T) error { return SolveWithAxial(f, make([]T, len(f.Members)), w, u, r) })
	for mode, solve := range append(solvers, Solve[T]) {
		name, counts := "frame_solve", [3]int{156, 6, 150}
		if mode == 3 {
			name, counts = "member_end_forces", [3]int{114, 6, 108}
		}
		replayCase(t, name, func(a []T) (T, error) {
			d := frame(a)
			f := frameModel(d)
			w, u, r := make([]T, WorkLen(f.Dofs())), make([]T, f.Dofs()), make([]T, f.Dofs())
			if err := solve(&f, w, u, r); err != nil {
				return 0, err
			}
			if mode != 3 {
				return pick(d, u, r), nil
			}
			q := make([][6]T, len(f.Members))
			err := MemberEndForces(&f, u, q)
			return q[d.index/6][d.index%6], err
		}, counts)
	}
}
func TestFrameSolveReplays(t *testing.T) { frameReplay[float64](t); frameReplay[float32](t) }
func pDeltaReplay[T Float](t *testing.T) {
	name, tol, counts := "p_delta.tsv", T(1e-12), [2]int{}
	if is32[T]() {
		name, tol = "p_delta_f32.tsv", T(1e-5)
	}
	contents := must(os.ReadFile(filepath.Clean("../tests/data/" + name)))
	var err error
	for _, line := range strings.Split(strings.TrimSpace(string(contents)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		cols := strings.Split(line, "\t")
		nums := must(fixture.Floats(cols[1], ","))
		a := make([]T, len(nums))
		for i, v := range nums {
			a[i] = T(v)
		}
		f := frameModel(frame(a))
		axial := append([]T(nil), a[len(a)-len(f.Members):]...)
		w, u, r := make([]T, WorkLen(f.Dofs())), make([]T, f.Dofs()), make([]T, f.Dofs())
		if cols[0] == "frame_solve_p_delta" {
			_, err = SolvePDelta(&f, 200, tol, axial, w, u, r)
		} else {
			err = SolveWithAxial(&f, axial, w, u, r)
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
		oracle, scale, x := must(fixture.Floats(cols[3], ",")), must(fixture.Floats(cols[4], ",")), must(fixture.Floats(cols[6], ","))
		actual := append(append([]T(nil), u...), r...)
		for i, v := range actual {
			if math.Abs(float64(v)-oracle[i]) > num(cols[5])*float64(epsilon[T]())*scale[i] || math.Abs(x[i]-oracle[i]) > 1e-9*scale[i] {
				t.Fatalf("%s entry %d: %g", name, i, v)
			}
		}
		pDeltaProperties(t, &f, axial, w, u, r)
		counts[0]++
	}
	if counts != [2]int{24, 2} {
		t.Fatal(counts)
	}
	t.Logf("%s: %v", name, counts)
}

func TestFrameSolvePDelta(t *testing.T) { pDeltaReplay[float64](t); pDeltaReplay[float32](t) }

func frameTestModel() Frame[float64] {
	return Frame[float64]{
		Nodes:    [][2]float64{{0, 0}, {4, 0}},
		Members:  []Member[float64]{{Start: 0, End: 1, E: 128, Area: 2, Inertia: 0.5}},
		Supports: []Support[float64]{{Node: 0, Fix: [3]bool{true, true, true}}},
		Loads:    []NodalLoad[float64]{{Node: 1, Force: [3]float64{0, -3, 0}}},
	}
}
func frameBuffers[T Float](f *Frame[T]) (w, u, r []T) {
	return make([]T, WorkLen(f.Dofs())), make([]T, f.Dofs()), make([]T, f.Dofs())
}
func frameClose(t *testing.T, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Max(1, math.Abs(want)) {
		t.Fatalf("got %g, want %g", got, want)
	}
}

// Given a cantilever, when solved, then displacement and base moment match closed forms.
func TestFrameSolveCantilever(t *testing.T) {
	f := frameTestModel()
	w, u, r := frameBuffers(&f)
	if err := Solve(&f, w, u, r); err != nil {
		t.Fatal(err)
	}
	frameClose(t, u[4], -3*math.Pow(4, 3)/(3*128*0.5), 8*epsilon[float64]())
	frameClose(t, r[2], 12, 8*epsilon[float64]())
}

// Given a loaded portal with a release, when solved, then global and member equilibrium hold.
func TestFrameSolvePortalEquilibriumAndRelease(t *testing.T) {
	f := frameTestModel()
	f.Nodes = [][2]float64{{0, 0}, {0, 3}, {4, 3}, {4, 0}}
	m := f.Members[0]
	m.End = 1
	f.Members = []Member[float64]{m, m, m}
	f.Members[1].Start = 1
	f.Members[1].End = 2
	f.Members[1].Release = ReleaseEnd
	f.Members[2].Start = 3
	f.Members[2].End = 2
	f.Supports = append(f.Supports, Support[float64]{Node: 3, Fix: [3]bool{true, true, true}})
	f.Loads = []NodalLoad[float64]{{Node: 1, Force: [3]float64{5, -2, 1}}}
	f.MemberLoads = []MemberLoad[float64]{{Member: 1, Fef: [6]float64{0, 6, 4, 0, 6, -4}}}
	w, u, r := frameBuffers(&f)
	q := make([][6]float64, len(f.Members))
	if err := Solve(&f, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := MemberEndForces(&f, u, q); err != nil {
		t.Fatal(err)
	}
	total := [3]float64{5, -14, -38}
	for i, p := range f.Nodes {
		total[0] += r[3*i]
		total[1] += r[3*i+1]
		total[2] += r[3*i+2] + p[0]*r[3*i+1] - p[1]*r[3*i]
	}
	for _, v := range total {
		frameClose(t, v, 0, 1e-9)
	}
	for i, m := range f.Members {
		a, b, v := f.Nodes[m.Start], f.Nodes[m.End], q[i]
		l := math.Hypot(b[0]-a[0], b[1]-a[1])
		shear, moment := 0.0, 0.0
		if i == 1 {
			shear, moment = 12, 24
		}
		frameClose(t, v[0]+v[3], 0, 1e-9)
		frameClose(t, v[1]+v[4], shear, 1e-9)
		frameClose(t, v[2]+v[5]+l*v[4], moment, 1e-9)
	}
	if math.Float64bits(q[1][5]) != 0 {
		t.Fatal("released moment", q[1][5])
	}
}
func frameInputError(t *testing.T, err error, name string) {
	t.Helper()
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

// Given a mechanism or wrong buffers, when called, then errors identify the global pivot or input.
func TestFrameSolveMechanismAndSliceErrors(t *testing.T) {
	f := frameTestModel()
	f.Members[0].Release = ReleaseBoth
	f.Supports = []Support[float64]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{true, true, false}}}
	f.Loads = nil
	w, u, r := frameBuffers(&f)
	var unstable *UnstableError
	if err := Solve(&f, w, u, r); !errors.As(err, &unstable) || unstable.Dof != 2 {
		t.Fatal(err)
	}
	for _, tc := range []struct {
		name string
		err  error
	}{
		{"work", Solve(&f, nil, nil, nil)}, {"disp", Solve(&f, w, nil, nil)}, {"react", Solve(&f, w, u, nil)},
		{"disp", MemberEndForces(&f, nil, nil)}, {"out", MemberEndForces(&f, u, nil)},
	} {
		frameInputError(t, tc.err, tc.name)
	}
}
func pDeltaProperties[T Float](t *testing.T, f *Frame[T], axial, w, u, r []T) {
	t.Helper()
	solved := append([]T(nil), u...)
	if err := Solve(f, w, u, r); err != nil {
		t.Fatal(err)
	}
	linear := append(append([]T(nil), u...), r...)
	clear(axial)
	if err := SolveWithAxial(f, axial, w, u, r); err != nil {
		t.Fatal(err)
	}
	for i, v := range append(append([]T(nil), u...), r...) {
		if math.Float64bits(float64(v)) != math.Float64bits(float64(linear[i])) {
			t.Fatal("zero axial changed linear result")
		}
	}
	if _, err := SolvePDelta(f, 1, epsilon[T](), axial, w, u, r); !errors.Is(err, ErrNoValue) {
		t.Fatal("one iteration", err)
	}
	for _, tc := range []struct {
		count int
		tol   T
		name  string
	}{{0, 1, "max_iter"}, {1, 0, "tol"}} {
		_, err := SolvePDelta(f, tc.count, tc.tol, axial, w, u, r)
		frameInputError(t, err, tc.name)
	}
	unloaded := *f
	unloaded.Loads = nil
	unloaded.MemberLoads = nil
	if n, err := SolvePDelta(&unloaded, 1, epsilon[T](), axial, w, u, r); err != nil || n != 1 {
		t.Fatal(n, err)
	}
	for i := range axial {
		axial[i] = 1
	}
	if err := SolveWithAxial(f, axial, w, u, r); err != nil {
		t.Fatal(err)
	}
	if u[f.Dofs()-3] >= linear[f.Dofs()-3] {
		t.Fatal("tension did not stiffen")
	}
	if len(f.Members) == 8 {
		h, p := float64(f.Loads[0].Force[0]), -float64(f.Loads[0].Force[1])
		v := 8 * math.Sqrt(p/1000)
		exact := h * 512 / 3000 * 3 * (math.Tan(v) - v) / math.Pow(v, 3)
		if math.Abs(float64(solved[24])/exact-1) >= 0.01 {
			t.Fatal("continuum limit", solved[24], exact)
		}
	}
}

// Given prescribed support motion, when solved, then rigid translation is force-free and zero motion preserves bits.
func TestFrameSolvePrescribed(t *testing.T) {
	f := frameTestModel()
	f.Loads = nil
	w, u, r := frameBuffers(&f)
	q := make([][6]float64, 1)
	if err := SolvePrescribed(&f, []float64{0.125, 0.125, 0, 0, 0, 0}, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := MemberEndForces(&f, u, q); err != nil {
		t.Fatal(err)
	}
	for _, v := range q[0] {
		frameClose(t, v, 0, 128*epsilon[float64]())
	}
	frameClose(t, u[3], 0.125, 8*epsilon[float64]())
	frameClose(t, u[4], 0.125, 8*epsilon[float64]())
	if err := Solve(&f, w, u, r); err != nil {
		t.Fatal(err)
	}
	linear := append(append([]float64(nil), u...), r...)
	p := make([]float64, f.Dofs())
	for i := range p {
		p[i] = math.Copysign(0, -1)
	}
	if err := SolvePrescribed(&f, p, w, u, r); err != nil {
		t.Fatal(err)
	}
	for i, v := range append(append([]float64(nil), u...), r...) {
		if math.Float64bits(v) != math.Float64bits(linear[i]) {
			t.Fatalf("zero prescription changed bits at %d", i)
		}
	}
}

// Given multiple invalid inputs, when called, then validation reports the first argument in Rust order.
func TestFrameSolveValidationOrder(t *testing.T) {
	f := frameTestModel()
	w, u, r := frameBuffers(&f)
	p := make([]float64, f.Dofs())
	for _, tc := range []struct {
		name string
		err  error
	}{
		{"prescribed", SolvePrescribed(&f, nil, nil, nil, nil)},
		{"prescribed", SolvePrescribed(&f, []float64{0, 0, 0, 1, 0, 0}, nil, nil, nil)},
		{"prescribed", SolvePrescribed(&f, []float64{math.NaN(), 0, 0, 0, 0, 0}, nil, nil, nil)},
		{"work", SolvePrescribed(&f, p, nil, nil, nil)},
		{"axial", SolveWithAxial(&f, nil, nil, nil, nil)},
		{"axial", SolveWithAxial(&f, []float64{math.Inf(1)}, nil, nil, nil)},
		{"work", SolveWithAxial(&f, []float64{0}, nil, nil, nil)},
	} {
		frameInputError(t, tc.err, tc.name)
	}
	for _, tc := range []struct {
		count int
		tol   float64
		axial []float64
		name  string
	}{
		{-1, math.NaN(), nil, "max_iter"}, {0, 0, nil, "max_iter"}, {1, 0, nil, "tol"},
		{1, math.NaN(), nil, "tol"}, {1, math.Inf(1), nil, "tol"}, {1, 1, nil, "axial"},
		{1, 1, []float64{math.NaN()}, "axial"},
	} {
		_, err := SolvePDelta(&f, tc.count, tc.tol, tc.axial, w, u, r)
		frameInputError(t, err, tc.name)
	}
	f.Nodes[0][0] = math.NaN()
	for _, err := range []error{Solve(&f, nil, nil, nil), SolvePrescribed(&f, nil, nil, nil, nil), SolveWithAxial(&f, nil, nil, nil, nil), MemberEndForces(&f, nil, nil)} {
		frameInputError(t, err, "nodes")
	}
	_, err := SolvePDelta(&f, 0, 0, nil, nil, nil, nil)
	frameInputError(t, err, "nodes")
}
