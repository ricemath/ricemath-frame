package frame

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func trussModel[T Float](d data[T]) Truss[T] {
	tr := Truss[T]{Nodes: d.nodes}
	for _, b := range d.bars {
		tr.Bars = append(tr.Bars, Bar[T]{b.start, b.end, b.e, b.area})
	}
	for _, s := range d.supports {
		tr.Supports = append(tr.Supports, Support[T]{s.node, s.fix, s.spring})
	}
	for _, l := range d.loads {
		tr.Loads = append(tr.Loads, NodalLoad[T]{l.node, l.force})
	}
	return tr
}

func solveRow[T Float](a []T) (T, error) {
	d := truss(a)
	tr := trussModel(d)
	n := tr.Dofs()
	u, r := make([]T, n), make([]T, n)
	err := TrussSolve(&tr, make([]T, WorkLen(n)), u, r)
	return pick(d, u, r), err
}

func forcesRow[T Float](a []T) (T, error) {
	d := truss(a)
	tr := trussModel(d)
	n := tr.Dofs()
	u, r, out := make([]T, n), make([]T, n), make([]T, len(tr.Bars))
	if err := TrussSolve(&tr, make([]T, WorkLen(n)), u, r); err != nil {
		return 0, err
	}
	err := BarForces(&tr, u, out)
	return out[d.index], err
}

func TestTrussSolveReplays(t *testing.T) {
	replayCase(t, "truss_solve", solveRow[float64], [3]int{114, 6, 108})
	replayCase(t, "truss_solve", solveRow[float32], [3]int{98, 6, 92})
}

func TestBarForcesReplays(t *testing.T) {
	replayCase(t, "bar_forces", forcesRow[float64], [3]int{38, 6, 32})
	replayCase(t, "bar_forces", forcesRow[float32], [3]int{33, 6, 27})
}

var triangle = [][2]float64{{0, 0}, {4, 0}, {2, 3}}

func tbar(s, e int) Bar[float64] { return Bar[float64]{s, e, 2e8, 1e-3} }
func tsup(node int, x bool) Support[float64] {
	return Support[float64]{Node: node, Fix: [3]bool{x, true, false}}
}

func results(t *testing.T, tr *Truss[float64]) (u, r, out []float64) {
	t.Helper()
	n := tr.Dofs()
	w := make([]float64, WorkLen(n))
	u, r, out = make([]float64, n), make([]float64, n), make([]float64, len(tr.Bars))
	for _, s := range [][]float64{w, u, r, out} {
		for i := range s {
			s[i] = 7
		}
	}
	if err := TrussSolve(tr, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := BarForces(tr, u, out); err != nil {
		t.Fatal(err)
	}
	return u, r, out
}

func equilibrium(t *testing.T, tr *Truss[float64]) {
	t.Helper()
	_, r, _ := results(t, tr)
	var fx, fy, moment, load, coord float64 = 0, 0, 0, 0, 1
	for i, p := range tr.Nodes {
		fx += r[2*i]
		fy += r[2*i+1]
		moment += p[0]*r[2*i+1] - p[1]*r[2*i]
		coord = math.Max(coord, math.Max(math.Abs(p[0]), math.Abs(p[1])))
	}
	for _, l := range tr.Loads {
		p := tr.Nodes[l.Node]
		fx += l.Force[0]
		fy += l.Force[1]
		moment += p[0]*l.Force[1] - p[1]*l.Force[0]
		load = math.Max(load, math.Max(math.Abs(l.Force[0]), math.Abs(l.Force[1])))
	}
	if math.Max(math.Abs(fx), math.Max(math.Abs(fy), math.Abs(moment))) > 1e-9*load*coord {
		t.Errorf("not in equilibrium: %v %v %v", fx, fy, moment)
	}
}

func TestTrussSolveTriangleEquilibriumAndMethodOfJoints(t *testing.T) {
	bars := []Bar[float64]{tbar(0, 1), tbar(0, 2), tbar(1, 2)}
	supports := []Support[float64]{tsup(0, true), tsup(1, false)}
	loads := []NodalLoad[float64]{{2, [3]float64{0, -12, 0}}}
	tr := Truss[float64]{triangle, bars, supports, loads}
	equilibrium(t, &tr)
	_, _, out := results(t, &tr)
	for i, want := range []float64{4, -2 * math.Sqrt(13), -2 * math.Sqrt(13)} {
		within64(t, out[i], want, 8)
	}
	tr.Loads = nil
	u, r, out := results(t, &tr)
	for _, s := range [][]float64{u, r, out} {
		for _, x := range s {
			within64(t, math.Abs(x), 0, 0)
		}
	}
}

func TestTrussSolvePrattEquilibrium(t *testing.T) {
	nodes := [][2]float64{{0, 0}, {2, 0}, {4, 0}, {6, 0}, {8, 0}, {2, 3}, {4, 3}, {6, 3}}
	bars := make([]Bar[float64], 0, 13)
	for _, p := range [][2]int{{0, 1}, {1, 2}, {2, 3}, {3, 4}, {0, 5}, {5, 6}, {6, 7}, {7, 4}, {1, 5}, {2, 6}, {3, 7}, {5, 2}, {2, 7}} {
		bars = append(bars, tbar(p[0], p[1]))
	}
	supports := []Support[float64]{tsup(0, true), tsup(4, false)}
	loads := []NodalLoad[float64]{{5, [3]float64{3, -7, 0}}, {6, [3]float64{0, -11, 0}}, {7, [3]float64{-2, -5, 0}}}
	tr := Truss[float64]{nodes, bars, supports, loads}
	equilibrium(t, &tr)
}

func TestTrussSolveSquareIsUnstableWithGlobalPivot(t *testing.T) {
	nodes := [][2]float64{{0, 0}, {4, 0}, {4, 4}, {0, 4}}
	bars := []Bar[float64]{tbar(0, 1), tbar(1, 2), tbar(2, 3), tbar(3, 0)}
	supports := []Support[float64]{tsup(0, true), tsup(1, false)}
	tr := Truss[float64]{nodes, bars, supports, nil}
	err := TrussSolve(&tr, make([]float64, 72), make([]float64, 8), make([]float64, 8))
	var u *UnstableError
	if !errors.As(err, &u) || u.Dof != 6 {
		t.Fatalf("got %v", err)
	}
}

func TestTrussSolveSliceErrorsNameFirstArgument(t *testing.T) {
	tr := Truss[float64]{Nodes: triangle}
	z := func(n int) []float64 { return make([]float64, n) }
	for _, tc := range []struct {
		err  error
		name string
	}{
		{TrussSolve(&tr, nil, nil, nil), "work"},
		{TrussSolve(&tr, z(42), nil, nil), "disp"},
		{TrussSolve(&tr, z(42), z(6), nil), "react"},
		{BarForces(&tr, nil, nil), "disp"},
		{BarForces(&tr, z(6), z(1)), "out"},
		{BarForcesImposed(&tr, z(1), nil, nil), "strain"},
	} {
		var in *InvalidInputError
		if !errors.As(tc.err, &in) || in.Name != tc.name {
			t.Errorf("want %s: %v", tc.name, tc.err)
		}
	}
}

func numbers[T Float](s string) []T {
	fields := strings.Split(s, ",")
	out := make([]T, 0, len(fields))
	for _, f := range fields {
		out = append(out, T(num(f)))
	}
	return out
}

func imposedParse[T Float](s string) (data[T], []T, []T) {
	g := strings.Split(s, ";")
	return truss(numbers[T](g[0])), numbers[T](g[1]), numbers[T](g[2])
}

func bitsOf[T Float](vs ...[]T) []uint64 {
	values := float64s(vs...)
	out := make([]uint64, len(values))
	for i, v := range values {
		out[i] = math.Float64bits(v)
	}
	return out
}

func imposedReplay[T Float](t *testing.T, file string) {
	text, err := os.ReadFile(filepath.Clean(filepath.Join("..", "tests", "data", file)))
	if err != nil {
		t.Fatal(err)
	}
	var lines [][]string
	for _, l := range strings.Split(string(text), "\n") {
		if l != "" && !strings.HasPrefix(l, "#") {
			lines = append(lines, strings.Split(l, "\t"))
		}
	}
	counts := [2]int{}
	for _, c := range lines {
		if imposedRow[T](t, c, lines[0][2], &counts) {
			counts[0]++
		}
	}
	t.Logf("%s: ok rows %d, error rows %d", file, counts[0], counts[1])
	if counts != [2]int{8, 4} {
		t.Errorf("%s: counts %v", file, counts)
	}
}

// imposedRow checks one row; it reports true for a value row that passed.
func imposedRow[T Float](t *testing.T, c []string, first string, counts *[2]int) bool {
	t.Helper()
	spec := first
	if c[3] == "-" {
		spec = c[2]
	}
	d, strain, prescribed := imposedParse[T](spec)
	switch c[3] {
	case "strain":
		strain = nil
	case "prescribed":
		prescribed[0] = T(math.Inf(1))
	case "nonfixed":
		d.supports[0].fix[0] = false
	case "Unstable":
		d.supports = nil
		clear(prescribed)
	}
	tr := trussModel(d)
	n := tr.Dofs()
	w, u, r, f := make([]T, WorkLen(n)), make([]T, n), make([]T, n), make([]T, len(tr.Bars))
	err := TrussSolveImposed(&tr, strain, prescribed, w, u, r)
	if c[3] != "-" {
		want := map[string]string{"nonfixed": "prescribed"}[c[3]]
		if want == "" {
			want = c[3]
		}
		var in *InvalidInputError
		ok := errors.Is(err, ErrUnstable) && c[3] == "Unstable" || errors.As(err, &in) && in.Name == want
		if !ok {
			t.Errorf("%s: got %v", c[3], err)
		}
		counts[1]++
		return false
	}
	if err != nil {
		t.Fatalf("case %s: %v", c[1], err)
	}
	if err := BarForcesImposed(&tr, strain, u, f); err != nil {
		t.Fatal(err)
	}
	imposedBounds(t, c, float64(epsilon[T]()), float64s(u, r, f))
	return imposedZero(t, &tr, strain, prescribed, w, u, r, f)
}

func float64s[T Float](vs ...[]T) (out []float64) {
	for _, v := range vs {
		for _, x := range v {
			out = append(out, float64(x))
		}
	}
	return out
}

func imposedBounds(t *testing.T, c []string, eps float64, y []float64) {
	t.Helper()
	o, scale, x := numbers[float64](c[4]), numbers[float64](c[5]), numbers[float64](c[7])
	k := num(c[6])
	if len(y) != len(o) {
		t.Fatalf("case %s: output length %d, want %d", c[1], len(y), len(o))
	}
	for i := range y {
		if !(math.Abs(y[i]-o[i]) <= k*eps*scale[i]) || !(math.Abs(x[i]-o[i]) <= 1e-9*scale[i]) {
			t.Errorf("case %s entry %d: %v vs %v", c[1], i, y[i], o[i])
		}
	}
}

func imposedZero[T Float](t *testing.T, tr *Truss[T], strain, prescribed, w, u, r, f []T) bool {
	t.Helper()
	if err := TrussSolve(tr, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := BarForces(tr, u, f); err != nil {
		t.Fatal(err)
	}
	old := bitsOf(u, r, f)
	clear(strain)
	for i := range prescribed {
		prescribed[i] = T(math.Copysign(0, -1))
	}
	if err := TrussSolveImposed(tr, strain, prescribed, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := BarForcesImposed(tr, strain, u, f); err != nil {
		t.Fatal(err)
	}
	got := bitsOf(u, r, f)
	for i := range got {
		if got[i] != old[i] {
			t.Errorf("zero strain differs from TrussSolve at %d", i)
			return false
		}
	}
	return true
}

func TestTrussSolveImposedGeneratedBoundsErrorsAndZeroEquivalence(t *testing.T) {
	imposedReplay[float64](t, "truss_imposed.tsv")
	imposedReplay[float32](t, "truss_imposed_f32.tsv")
}

func imposedProperties[T Float](t *testing.T) {
	t.Helper()
	tr := Truss[T]{
		Nodes: [][2]T{{0, 0}, {4, 0}}, Bars: []Bar[T]{{0, 1, 8, 2}},
		Supports: []Support[T]{{Node: 0, Fix: [3]bool{true, true, false}}, {Node: 1, Fix: [3]bool{true, true, false}}},
	}
	w, u, r, f := make([]T, 20), make([]T, 4), make([]T, 4), make([]T, 1)
	solve := func(strain, prescribed []T) {
		t.Helper()
		if err := TrussSolveImposed(&tr, strain, prescribed, w, u, r); err != nil {
			t.Fatal(err)
		}
		if err := BarForcesImposed(&tr, strain, u, f); err != nil {
			t.Fatal(err)
		}
	}
	for _, fixed := range []bool{true, false} {
		tr.Supports[1].Fix[0] = fixed
		solve([]T{0.125}, make([]T, 4))
		want := T(0)
		if fixed {
			want = -2
		}
		if f[0] != want {
			t.Errorf("fixed %v: force %v, want %v", fixed, f[0], want)
		}
		p := []T{0.0625, 0, 0, 0}
		if fixed {
			p[2] = p[0]
		}
		solve([]T{0}, p)
		if u[0] != p[0] || u[1] != 0 || u[2] != p[0] || u[3] != 0 || f[0] != 0 {
			t.Errorf("rigid shift: u=%v f=%v", u, f)
		}
	}
}

func TestTrussSolveImposedFreeExpansionAndRigidShift(t *testing.T) {
	imposedProperties[float64](t)
	imposedProperties[float32](t)
}

func TestBarForcesImposedOverflowPreservesOutput(t *testing.T) {
	tr := Truss[float64]{Nodes: [][2]float64{{0, 0}, {1, 0}}, Bars: []Bar[float64]{{0, 1, math.MaxFloat64, 1}}}
	out := []float64{7}
	err := BarForcesImposed(&tr, []float64{2}, make([]float64, 4), out)
	if !errors.Is(err, ErrNoValue) || out[0] != 0 {
		t.Fatalf("overflow: out=%v err=%v", out, err)
	}
}
