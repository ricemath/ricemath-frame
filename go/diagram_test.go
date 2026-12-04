package frame

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-frame-rust/go/internal/fixture"
)

func diagramReplay[T Float](t *testing.T) {
	t.Helper()
	replayCase(t, "section_forces", func(a []T) (T, error) {
		v, err := SectionForces([6]T(a[1:7]), a[7], a[8], a[9], a[10])
		return v[intOf(a[0])%3], err
	}, [3]int{63, 3, 60})
	replayCase(t, "section_deflection", func(a []T) (T, error) {
		v, err := SectionDeflection([6]T(a[1:7]), a[7], a[8], a[9], a[10], a[11])
		return v[intOf(a[0])%2], err
	}, [3]int{38, 2, 36})
}

func TestSectionForcesDeflectionReplaysF64(t *testing.T) { diagramReplay[float64](t) }

func TestSectionForcesDeflectionReplaysF32(t *testing.T) { diagramReplay[float32](t) }

// diagramCall runs the function of a row of diagram_loads.tsv or diagram_deflection.tsv.
func diagramCall[T Float](name string, a []T) ([]T, error) {
	q := [6]T(a[1:7])
	switch name {
	case "section_forces_point":
		v, err := SectionForcesPoint(q, a[7], a[8], a[9], a[10])
		return v[:], err
	case "section_forces_linear":
		v, err := SectionForcesLinear(q, a[7], a[8], a[9], a[10], a[11], a[12])
		return v[:], err
	case "section_forces_couple":
		v, err := SectionForcesCouple(q, a[7], a[8], a[9], a[10])
		return v[:], err
	case "section_deflection_point":
		v, err := SectionDeflectionPoint(q, a[7], a[8], a[9], a[10], a[11], a[12])
		return v[:], err
	case "section_deflection_couple":
		v, err := SectionDeflectionCouple(q, a[7], a[8], a[9], a[10], a[11], a[12])
		return v[:], err
	case "section_deflection_linear":
		v, err := SectionDeflectionLinear(q, a[7], a[8], LinearLoad[T]{W1: a[9], W2: a[10], A: a[11], B: a[12]}, a[13], a[14])
		return v[:], err
	}
	panic("unknown function " + name)
}

// dataReplay replays a file of tests/data (routes O and X, error rows by kind and name) and
// returns the numbers of rows, error rows and route X rows.
func dataReplay[T Float](t *testing.T, file string) [3]int {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "tests", "data", file))
	if err != nil || strings.Join(table.Columns, "\t") != "function\targs\terror\to\tscale\tk\tx" {
		t.Fatalf("%s: %v %v", file, err, table)
	}
	eps, tiny := float64(epsilon[T]()), float64(minPositive[T]())
	var counts [3]int
	var failures []string
	for i, f := range table.Rows {
		counts[0]++
		args := must(fixture.Floats(f[1], ","))
		a := make([]T, len(args))
		for k, v := range args {
			a[k] = fromF64[T](v)
		}
		got, err := diagramCall(f[0], a)
		if f[2] != "-" {
			counts[1]++
			if !errorMatches(f[2], err) {
				failures = append(failures, fmt.Sprintf("row %d: want %s, got %v", i, f[2], err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("row %d: error %v", i, err))
			continue
		}
		y := float64(got[intOf(a[0])])
		o, scale, k := num(f[3]), num(f[4]), num(f[5])
		bound := k * (eps*scale + tiny)
		if !within(math.Abs(y-o), bound) {
			failures = append(failures, fmt.Sprintf("row %d: got %e, oracle %e, bound %e", i, y, o, bound))
		}
		if f[6] != "-" {
			counts[2]++
			if x := num(f[6]); !within(math.Abs(y-x), bound+math.Abs(x-o)) {
				failures = append(failures, fmt.Sprintf("row %d: route X %e, got %e", i, x, y))
			}
		}
	}
	if len(failures) > 0 {
		t.Errorf("failed rows in %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
	t.Logf("%s: rows %d, error rows %d, x rows %d", file, counts[0], counts[1], counts[2])
	return counts
}

func TestDiagramDataReplays(t *testing.T) {
	for _, c := range []struct {
		file string
		rows int
		f32  bool
	}{
		{"diagram_deflection.tsv", 607, false},
		{"diagram_deflection_f32.tsv", 607, true},
		{"diagram_loads.tsv", 62, false},
		{"diagram_loads_f32.tsv", 62, true},
	} {
		var counts [3]int
		if c.f32 {
			counts = dataReplay[float32](t, c.file)
		} else {
			counts = dataReplay[float64](t, c.file)
		}
		if counts[0] != c.rows || counts[1] < 8 || counts[2] == 0 {
			t.Errorf("%s: counts %v", c.file, counts)
		}
	}
}

// bitsWithin reports the same sign and at most bound representable steps of difference.
func bitsWithin(got, want float64, bound uint64) bool {
	a, b := math.Float64bits(got), math.Float64bits(want)
	d := a - b
	if b > a {
		d = b - a
	}
	return math.Signbit(got) == math.Signbit(want) && d <= bound
}

func TestSectionForcesStartUnusedEndAndMidpointShear(t *testing.T) {
	q := [6]float64{3, -7, 11, 13, 17, 19}
	start := must(SectionForces(q, -2, 4, 6, 0))
	if start != [3]float64{-3, -7, -11} {
		t.Errorf("start: %v", start)
	}
	other := [6]float64{3, -7, 11, -99, -99, -99}
	a := must(SectionForces(q, -2, 4, 6, 2.5))
	b := must(SectionForces(other, -2, 4, 6, 2.5))
	if a != b {
		t.Errorf("end forces changed the result: %v %v", a, b)
	}
	l := 7.3
	step := l / 1024
	q = [6]float64{2, 19, -3, 0, 0, 0}
	for _, x := range []float64{l / 8, l / 3, 3 * l / 4} {
		left := must(SectionForces(q, -2.7, 1.5, l, x))
		right := must(SectionForces(q, -2.7, 1.5, l, x+step))
		mid := must(SectionForces(q, -2.7, 1.5, l, x+step/2))
		if d := (right[2] - left[2]) / step; math.Abs(d-mid[1]) > 1e-9*math.Abs(mid[1]) {
			t.Errorf("x %v: dM/dx %v, V %v", x, d, mid[1])
		}
	}
}

func TestSectionMidpointMomentAndDeflectionEnds(t *testing.T) {
	w, l := -3.7, 5.3
	m := must(SectionForces([6]float64{0, -w * l / 2, 0, 0, 0, 0}, w, 0, l, l/2))
	if !bitsWithin(m[2], -w*l*l/8, 8) {
		t.Errorf("midpoint moment %v", m[2])
	}
	d := [6]float64{0.7, -1.3, 0.2, -0.9, 2.1, -0.4}
	e, i, ww := 17.0, 0.3, -2.7
	for _, c := range []struct {
		x    float64
		want [2]float64
	}{{0, [2]float64{d[0], d[1]}}, {l, [2]float64{d[3], d[4]}}} {
		got := must(SectionDeflection(d, e, i, ww, l, c.x))
		if !bitsWithin(got[0], c.want[0], 4) || !bitsWithin(got[1], c.want[1], 4) {
			t.Errorf("x %v: %v want %v", c.x, got, c.want)
		}
	}
	mid := must(SectionDeflection([6]float64{}, e, i, ww, l, l/2))
	if !bitsWithin(mid[1], ww*math.Pow(l, 4)/(384*e*i), 8) {
		t.Errorf("fixed beam midpoint %v", mid[1])
	}
}

func TestSectionInputErrorsFollowSignatureOrder(t *testing.T) {
	var q [6]float64
	nan, inf := math.NaN(), math.Inf(1)
	for _, c := range []struct {
		w, n, l, x float64
		name       string
	}{{nan, nan, 0, -1, "w"}, {0, inf, 0, -1, "n"}, {0, 0, 0, -1, "l"}, {0, 0, 1, 2, "x"}, {0, 0, 1, -0.1, "x"}, {0, 0, 1, nan, "x"}} {
		checkNamed(t, c.name, errOf(SectionForces(q, c.w, c.n, c.l, c.x)))
	}
	bad := q
	bad[5] = nan
	checkNamed(t, "q", errOf(SectionForces(bad, nan, 0, 0, -1)))
	checkNamed(t, "d", errOf(SectionDeflection(bad, 0, 0, nan, 0, -1)))
	for _, c := range []struct {
		e, i, w, l, x float64
		name          string
	}{{0, 0, nan, 0, -1, "e"}, {1, 0, nan, 0, -1, "i"}, {1, 1, nan, 0, -1, "w"}, {1, 1, 0, 0, -1, "l"}, {1, 1, 0, 1, 2, "x"}, {1, 1, 0, 1, inf, "x"}} {
		checkNamed(t, c.name, errOf(SectionDeflection(q, c.e, c.i, c.w, c.l, c.x)))
	}
	if _, err := SectionForces([6]float32{}, math.MaxFloat32, 0, 4, 2); !errors.Is(err, ErrNoValue) {
		t.Errorf("float32 overflow: %v", err)
	}
	if _, err := SectionDeflection([6]float64{}, math.SmallestNonzeroFloat64*(1<<52), 0.1, math.MaxFloat64, 4, 2); !errors.Is(err, ErrNoValue) {
		t.Errorf("float64 overflow: %v", err)
	}
}

func TestSectionExtraInputErrorOrder(t *testing.T) {
	var q [6]float64
	nan := math.NaN()
	load := LinearLoad[float64]{W1: 1, W2: 2, A: 3, B: 1}
	checkNamed(t, "q", errOf(SectionForcesPoint([6]float64{nan}, nan, -1, 0, -1)))
	checkNamed(t, "p", errOf(SectionForcesPoint(q, nan, -1, 0, -1)))
	checkNamed(t, "a", errOf(SectionForcesPoint(q, 1, -1, 0, -1)))
	checkNamed(t, "l", errOf(SectionForcesPoint(q, 1, 2, 1, -1)))
	checkNamed(t, "x", errOf(SectionForcesPoint(q, 1, 1, 2, 3)))
	checkNamed(t, "b", errOf(SectionForcesLinear(q, 1, 1, 1, 1, 0, -1)))
	checkNamed(t, "l", errOf(SectionForcesLinear(q, 1, 1, 1, 2, 1.5, -1)))
	checkNamed(t, "m", errOf(SectionForcesCouple(q, nan, 5, 0, -1)))
	checkNamed(t, "a", errOf(SectionForcesCouple(q, 1, 5, 4, -1)))
	checkNamed(t, "d", errOf(SectionDeflectionPoint([6]float64{nan}, 0, 0, 1, 1, 4, 1)))
	checkNamed(t, "e", errOf(SectionDeflectionCouple(q, 0, 1, 1, 1, 4, 1)))
	checkNamed(t, "b", errOf(SectionDeflectionLinear(q, 1, 1, load, 4, 1)))
}

func TestSectionDeflectionFixedEndsMidpointAndUniformEquivalence(t *testing.T) {
	var d [6]float64
	load := LinearLoad[float64]{W1: -2, W2: 5, A: 0.5, B: 3}
	for _, x := range []float64{0, 4} {
		for _, a := range []float64{0, 1, 2, 4} {
			p := must(SectionDeflectionPoint(d, 8, 2, 3, a, 4, x))
			c := must(SectionDeflectionCouple(d, 8, 2, 3, a, 4, x))
			if p != [2]float64{} || c != [2]float64{} {
				t.Errorf("a %v x %v: %v %v", a, x, p, c)
			}
		}
		if v := must(SectionDeflectionLinear(d, 8, 2, load, 4, x)); v != [2]float64{} {
			t.Errorf("linear x %v: %v", x, v)
		}
	}
	v := must(SectionDeflectionPoint(d, 8, 2, 3, 2, 4, 2))
	if math.Abs(v[1]-3*64.0/(192*16)) > 1e-15 {
		t.Errorf("midpoint %v", v[1])
	}
	d = [6]float64{1, 0.2, -0.1, 2, -0.3, 0.15}
	uniform := LinearLoad[float64]{W1: 3, W2: 3, A: 0, B: 4}
	for _, x := range []float64{0, 0.4, 1, 2, 3.6, 4} {
		got := must(SectionDeflectionLinear(d, 8, 2, uniform, 4, x))
		want := must(SectionDeflection(d, 8, 2, 3, 4, x))
		if math.Abs(got[1]-want[1]) > 1e-13 {
			t.Errorf("x %v: %v vs %v", x, got[1], want[1])
		}
	}
}

var sectionQ = [6]float64{2, 4, 3, 1, -2, 0.5}

func TestSectionForcesCoupleJumpAndMomentDerivative(t *testing.T) {
	at := must(SectionForcesCouple(sectionQ, 3, 2, 4, 2))
	h := 1e-6
	after := must(SectionForcesCouple(sectionQ, 3, 2, 4, 2+h))
	if math.Abs(after[2]-at[2]+3-4*h) > 1e-14 {
		t.Errorf("jump %v %v", at, after)
	}
	m := func(s float64) float64 { v := must(SectionForcesCouple(sectionQ, 3, 2, 4, s)); return v[2] }
	for _, x := range []float64{1, 3} {
		if math.Abs((m(x+h)-m(x-h))/(2*h)-sectionQ[1]) > 1e-8 {
			t.Errorf("x %v", x)
		}
	}
}

func TestSectionForcesLinearAndPointProperties(t *testing.T) {
	q := sectionQ
	for _, w := range []float64{-3, 0, 1.5, 7} {
		for _, x := range []float64{0, 0.25, 1, 2.5, 4} {
			got := must(SectionForcesLinear(q, w, w, 0, 4, 4, x))
			want := must(SectionForces(q, w, 0, 4, x))
			scale := 2 + 16 + 3 + math.Abs(w)*16
			for e := range got {
				if math.Abs(got[e]-want[e]) > 8*0x1p-52*scale {
					t.Errorf("w %v x %v entry %d: %v vs %v", w, x, e, got[e], want[e])
				}
			}
		}
	}
	for _, a := range []float64{0, 0.3, 2, 4} {
		for _, x := range []float64{0, 0.3, 1, 3, 4} {
			got := must(SectionForcesPoint(q, 0, a, 4, x))
			want := must(SectionForces(q, 0, 0, 4, x))
			if got != want {
				t.Errorf("a %v x %v: %v %v", a, x, got, want)
			}
		}
	}
	at := must(SectionForcesPoint(q, 3, 2, 4, 2))
	after := must(SectionForcesPoint(q, 3, 2, 4, 2+0x1p-20))
	if at[1] != q[1] || math.Abs(after[1]-(q[1]+3)) > 1e-12 {
		t.Errorf("station at the load: %v %v", at, after)
	}
}

func TestSectionForcesMomentDerivativeIsShear(t *testing.T) {
	h := 1e-6
	check := func(name string, m func(float64) [3]float64, xs ...float64) {
		for _, x := range xs {
			v := m(x)[1]
			if s := (m(x + h)[2] - m(x - h)[2]) / (2 * h); math.Abs(s-v) >= 1e-7*(1+math.Abs(v)) {
				t.Errorf("%s x %v: slope %v shear %v", name, x, s, v)
			}
		}
	}
	check("linear", func(s float64) [3]float64 { v := must(SectionForcesLinear(sectionQ, -2, 5, 0.5, 3, 4, s)); return v }, 1, 2, 3.5)
	check("point", func(s float64) [3]float64 { v := must(SectionForcesPoint(sectionQ, 3, 2, 4, s)); return v }, 1, 3)
}

var rustFunctionFiles = []string{
	"diagram", "element", "fixed_end", "frame", "linalg", "model", "projection", "release", "thermal", "truss", "varying",
}

// goPorts maps each public Rust function of src/ to its Go function.
var goPorts = map[string]any{
	"frame_local_stiffness":            LocalStiffness[float64],
	"frame_global_stiffness":           GlobalStiffness[float64],
	"truss_global_stiffness":           TrussGlobalStiffness[float64],
	"frame_local_geometric_stiffness":  LocalGeometricStiffness[float64],
	"frame_global_geometric_stiffness": GlobalGeometricStiffness[float64],
	"fef_uniform":                      FefUniform[float64],
	"fef_partial_uniform":              FefPartialUniform[float64],
	"fef_point":                        FefPoint[float64],
	"fef_couple":                       FefCouple[float64],
	"frame_solve":                      Solve[float64],
	"member_end_forces":                MemberEndForces[float64],
	"frame_solve_with_axial":           SolveWithAxial[float64],
	"frame_solve_p_delta":              SolvePDelta[float64],
	"frame_solve_prescribed":           SolvePrescribed[float64],
	"ldlt_solve":                       LdltSolve[float64],
	"check_slices":                     CheckSlices[float64],
	"work_len":                         WorkLen,
	"local_load":                       LocalLoad[float64],
	"projected_load":                   ProjectedLoad[float64],
	"released_local_stiffness":         ReleasedLocalStiffness[float64],
	"timoshenko_local_stiffness":       TimoshenkoLocalStiffness[float64],
	"timoshenko_global_stiffness":      TimoshenkoGlobalStiffness[float64],
	"released_fixed_end":               ReleasedFixedEnd[float64],
	"spring_local_stiffness":           SpringLocalStiffness[float64],
	"spring_fixed_end":                 SpringFixedEnd[float64],
	"fef_thermal":                      FefThermal[float64],
	"truss_solve":                      TrussSolve[float64],
	"bar_forces":                       BarForces[float64],
	"truss_solve_imposed":              TrussSolveImposed[float64],
	"bar_forces_imposed":               BarForcesImposed[float64],
	"fef_linear":                       FefLinear[float64],
	"fef_axial_uniform":                FefAxialUniform[float64],
	"fef_axial_point":                  FefAxialPoint[float64],
	"section_forces":                   SectionForces[float64],
	"section_deflection":               SectionDeflection[float64],
	"section_forces_point":             SectionForcesPoint[float64],
	"section_forces_linear":            SectionForcesLinear[float64],
	"section_forces_couple":            SectionForcesCouple[float64],
	"section_deflection_point":         SectionDeflectionPoint[float64],
	"section_deflection_couple":        SectionDeflectionCouple[float64],
	"section_deflection_linear":        SectionDeflectionLinear[float64],
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	declared := regexp.MustCompile(`(?m)^pub (?:const )?fn (\w+)`)
	found := map[string]bool{}
	for _, name := range rustFunctionFiles {
		text, err := fs.ReadFile(os.DirFS("../src"), name+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(text), "#[cfg(test)]")
		for _, m := range declared.FindAllStringSubmatch(source, -1) {
			found[m[1]] = true
		}
	}
	for name := range found {
		if goPorts[name] == nil {
			t.Errorf("the Rust function %s has no Go function", name)
		}
	}
	for name := range goPorts {
		if !found[name] {
			t.Errorf("the map names %s, which is not a public Rust function", name)
		}
	}
	t.Logf("%d public Rust functions, %d Go functions", len(found), len(goPorts))
}
