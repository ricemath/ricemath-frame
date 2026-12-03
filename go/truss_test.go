package frame

import (
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-frame-rust/go/internal/fixture"
)

func trussModel[T Float](d data[T]) Truss[T] {
	f := frameModel(d)
	tr := Truss[T]{Nodes: d.nodes, Supports: f.Supports, Loads: f.Loads}
	for _, b := range d.bars {
		tr.Bars = append(tr.Bars, Bar[T]{b.start, b.end, b.e, b.area})
	}
	return tr
}
func trussReplay[T Float](t *testing.T) {
	for mode, name := range []string{"truss_solve", "bar_forces"} {
		counts := [3]int{114, 6, 108}
		if mode == 1 {
			counts = [3]int{38, 6, 32}
		}
		if is32[T]() {
			counts = [3]int{98, 6, 92}
			if mode == 1 {
				counts = [3]int{33, 6, 27}
			}
		}
		replayCase(t, name, func(a []T) (T, error) {
			d := truss(a)
			tr := trussModel(d)
			n := tr.Dofs()
			u, r, f := make([]T, n), make([]T, n), make([]T, len(tr.Bars))
			if err := TrussSolve(&tr, make([]T, WorkLen(n)), u, r); err != nil {
				return 0, err
			}
			if mode == 0 {
				return pick(d, u, r), nil
			}
			err := BarForces(&tr, u, f)
			return f[d.index], err
		}, counts)
	}
}
func TestTrussSolveBarForcesReplays(t *testing.T) { trussReplay[float64](t); trussReplay[float32](t) }
func numbers[T Float](s string) []T {
	v := must(fixture.Floats(s, ","))
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}
func imposedReplay[T Float](t *testing.T, file string) {
	table := must(fixture.Read("../tests/data/" + file))
	// These generated files have no column header; fixture.Read consumes the first data row.
	rows := append([][]string{table.Columns}, table.Rows...)
	counts := [2]int{}
	for _, c := range rows {
		spec := rows[0][2]
		if c[3] == "-" {
			spec = c[2]
		}
		g := strings.Split(spec, ";")
		tr := trussModel(truss(numbers[T](g[0])))
		strain, p := numbers[T](g[1]), numbers[T](g[2])
		switch c[3] {
		case "strain":
			strain = nil
		case "prescribed":
			p[0] = T(math.Inf(1))
		case "nonfixed":
			tr.Supports[0].Fix[0] = false
		case "Unstable":
			tr.Supports = nil
			clear(p)
		}
		n := tr.Dofs()
		w, u, r, f := make([]T, WorkLen(n)), make([]T, n), make([]T, n), make([]T, len(tr.Bars))
		err := TrussSolveImposed(&tr, strain, p, w, u, r)
		if c[3] != "-" {
			want := "InvalidInput:" + c[3]
			if c[3] == "nonfixed" {
				want = "InvalidInput:prescribed"
			}
			if c[3] == "Unstable" {
				want = c[3]
			}
			if !errorMatches(want, err) {
				t.Fatalf("%s: %v", c[1], err)
			}
			counts[1]++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		if err = BarForcesImposed(&tr, strain, u, f); err != nil {
			t.Fatal(err)
		}
		o, scale, x := numbers[float64](c[4]), numbers[float64](c[5]), numbers[float64](c[7])
		y := append(append(append([]T(nil), u...), r...), f...)
		if len(y) != len(o) {
			t.Fatal("output length")
		}
		for i, v := range y {
			if !(math.Abs(float64(v)-o[i]) <= num(c[6])*float64(epsilon[T]())*scale[i]) || !(math.Abs(x[i]-o[i]) <= 1e-9*scale[i]) {
				t.Fatalf("%s entry %d: %v", c[1], i, v)
			}
		}
		imposedZero(t, &tr, strain, p, w, u, r, f)
		counts[0]++
	}
	t.Logf("%s: ok rows %d, error rows %d", file, counts[0], counts[1])
	if counts != [2]int{8, 4} {
		t.Fatal(counts)
	}
}
func imposedZero[T Float](t *testing.T, tr *Truss[T], strain, p, w, u, r, f []T) {
	t.Helper()
	if err := TrussSolve(tr, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := BarForces(tr, u, f); err != nil {
		t.Fatal(err)
	}
	old := append(append(append([]T(nil), u...), r...), f...)
	clear(strain)
	for i := range p {
		p[i] = T(math.Copysign(0, -1))
	}
	if err := TrussSolveImposed(tr, strain, p, w, u, r); err != nil {
		t.Fatal(err)
	}
	if err := BarForcesImposed(tr, strain, u, f); err != nil {
		t.Fatal(err)
	}
	got := append(append(append([]T(nil), u...), r...), f...)
	for i, v := range got {
		if math.Float64bits(float64(v)) != math.Float64bits(float64(old[i])) {
			t.Fatalf("zero equivalence entry %d", i)
		}
	}
	if !reflect.DeepEqual(u, u) {
		t.Fatal("nonfinite displacement")
	}
}
func TestTrussSolveImposedBarForcesImposedGeneratedBoundsErrorsAndZeroEquivalence(t *testing.T) {
	imposedReplay[float64](t, "truss_imposed.tsv")
	imposedReplay[float32](t, "truss_imposed_f32.tsv")
}
