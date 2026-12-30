package frame

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type globalCase struct {
	name  string
	x     []float64
	plain func(x []float64) ([]float64, error)
	prop  func(x, s []float64) ([]Uncertain, error)
}

func p2(x []float64, i int) [2]float64 { return [2]float64{x[i], x[i+1]} }
func p3(x []float64, i int) [3]float64 { return [3]float64{x[i], x[i+1], x[i+2]} }

func sl6(k *[6][6]float64, err error) ([]float64, error) { return plain6(k, err) }

func flatU[A any](n int, get func(i int) Uncertain, err error) ([]Uncertain, error) {
	out := make([]Uncertain, n)
	for i := range out {
		if err == nil {
			out[i] = get(i)
		}
	}
	return out, err
}

func m6(k *[6][6]Uncertain, err error) ([]Uncertain, error) {
	return flatU[int](36, func(i int) Uncertain { return k[i/6][i%6] }, err)
}

func globalCases() []globalCase {
	var all []globalCase
	for _, part := range [][]globalCase{stiffnessCases(), loadCases(), diagramCases(), deflectionCases()} {
		all = append(all, part...)
	}
	return all
}

func stiffnessCases() []globalCase {
	return []globalCase{
		{
			"frame_global_stiffness",
			[]float64{200, 0.01, 0.0002, 0, 0, 3, 4},
			func(x []float64) ([]float64, error) {
				k, err := GlobalStiffness(x[0], x[1], x[2], p2(x, 3), p2(x, 5))
				return sl6(&k, err)
			},
			func(x, s []float64) ([]Uncertain, error) {
				k, err := GlobalStiffnessPropagate(x, s, nil)
				return m6(&k, err)
			},
		},
		{
			"truss_global_stiffness",
			[]float64{200, 0.01, 0, 0, 3, 4},
			func(x []float64) ([]float64, error) {
				k, err := TrussGlobalStiffness(x[0], x[1], p2(x, 2), p2(x, 4))
				return plain4(&k, err)
			},
			func(x, s []float64) ([]Uncertain, error) {
				k, err := TrussGlobalStiffnessPropagate(x, s, nil)
				return flatU[int](16, func(i int) Uncertain { return k[i/4][i%4] }, err)
			},
		},
		{
			"frame_global_geometric_stiffness",
			[]float64{12, 0, 0, 3, 4},
			func(x []float64) ([]float64, error) {
				k, err := GlobalGeometricStiffness(x[0], p2(x, 1), p2(x, 3))
				return sl6(&k, err)
			},
			func(x, s []float64) ([]Uncertain, error) {
				k, err := GlobalGeometricStiffnessPropagate(x, s, nil)
				return m6(&k, err)
			},
		},
		{
			"timoshenko_global_stiffness",
			[]float64{200, 80, 0.01, 0.004, 0.0002, 0, 0, 3, 4},
			func(x []float64) ([]float64, error) {
				k, err := TimoshenkoGlobalStiffness(x[0], x[1], x[2], x[3], x[4], p2(x, 5), p2(x, 7))
				return sl6(&k, err)
			},
			func(x, s []float64) ([]Uncertain, error) {
				k, err := TimoshenkoGlobalStiffnessPropagate(x, s, nil)
				return m6(&k, err)
			},
		},
		{
			"frame3d_global_stiffness",
			[]float64{200, 80, 0.01, 0.0002, 0.0003, 0.0001, 0, 0, 0, 3, 4, 2, 0, 0, 1},
			func(x []float64) ([]float64, error) {
				k, err := GlobalStiffness3(x[0], x[1], x[2], x[3], x[4], x[5], p3(x, 6), p3(x, 9), p3(x, 12))
				var f []float64
				for r := range k {
					f = append(f, k[r][:]...)
				}
				return f, err
			},
			func(x, s []float64) ([]Uncertain, error) {
				k, err := GlobalStiffness3Propagate(x, s, nil)
				return flatU[int](144, func(i int) Uncertain { return k[i/12][i%12] }, err)
			},
		},
	}
}

func loadCases() []globalCase {
	cat := flatten
	return []globalCase{
		{
			"local_load",
			[]float64{1, -2, 0, 0, 3, 4},
			func(x []float64) ([]float64, error) {
				o, err := LocalLoad(x[0], x[1], p2(x, 2), p2(x, 4))
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) { o, err := LocalLoadPropagate(x, s, nil); return o[:], err },
		},
		{
			"projected_load",
			[]float64{-2, 0, 0, -3, 4},
			func(x []float64) ([]float64, error) {
				o, err := ProjectedLoad(x[0], p2(x, 1), p2(x, 3))
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := ProjectedLoadPropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"released_fixed_end",
			[]float64{4, 0, -10, -13.3, 0, -10, 13.3},
			func(x []float64) ([]float64, error) {
				o, err := ReleasedFixedEnd(x[0], vec6F(x[1:]), ReleaseStart)
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := ReleasedFixedEndPropagate(x, s, nil, ReleaseStart)
				return o[:], err
			},
		},
		{
			"spring_fixed_end", cat([]float64{200, 0.0002, 4, 50, 80}, []float64{0, -10, -13.3, 0, -10, 13.3}),
			func(x []float64) ([]float64, error) {
				o, err := SpringFixedEnd(x[0], x[1], x[2], x[3], x[4], vec6F(x[5:]))
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SpringFixedEndPropagate(x, s, nil)
				return o[:], err
			},
		},
	}
}

func diagramCases() []globalCase {
	cat := flatten
	q := []float64{1, 2, -3, -1, 4, 5}
	return []globalCase{
		{
			"section_forces", cat(q, []float64{2, 1, 5, 1.5}),
			func(x []float64) ([]float64, error) {
				o, err := SectionForces(vec6F(x), x[6], x[7], x[8], x[9])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionForcesPropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"section_forces_point", cat(q, []float64{3, 1, 5, 2.5}),
			func(x []float64) ([]float64, error) {
				o, err := SectionForcesPoint(vec6F(x), x[6], x[7], x[8], x[9])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionForcesPointPropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"section_forces_couple", cat(q, []float64{3, 1, 5, 2.5}),
			func(x []float64) ([]float64, error) {
				o, err := SectionForcesCouple(vec6F(x), x[6], x[7], x[8], x[9])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionForcesCouplePropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"section_forces_linear", cat(q, []float64{3, 5, 1, 3, 6, 2}),
			func(x []float64) ([]float64, error) {
				o, err := SectionForcesLinear(vec6F(x), x[6], x[7], x[8], x[9], x[10], x[11])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionForcesLinearPropagate(x, s, nil)
				return o[:], err
			},
		},
	}
}

func deflectionCases() []globalCase {
	cat := flatten
	d := []float64{0, 0.001, 0.002, 0, 0.003, -0.002}
	return []globalCase{
		{
			"section_deflection", cat(d, []float64{200, 0.0002, 2, 5, 1.5}),
			func(x []float64) ([]float64, error) {
				o, err := SectionDeflection(vec6F(x), x[6], x[7], x[8], x[9], x[10])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionDeflectionPropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"section_deflection_point", cat(d, []float64{200, 0.0002, 3, 1, 5, 2.5}),
			func(x []float64) ([]float64, error) {
				o, err := SectionDeflectionPoint(vec6F(x), x[6], x[7], x[8], x[9], x[10], x[11])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionDeflectionPointPropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"section_deflection_couple", cat(d, []float64{200, 0.0002, 3, 1, 5, 2.5}),
			func(x []float64) ([]float64, error) {
				o, err := SectionDeflectionCouple(vec6F(x), x[6], x[7], x[8], x[9], x[10], x[11])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionDeflectionCouplePropagate(x, s, nil)
				return o[:], err
			},
		},
		{
			"section_deflection_linear", cat(d, []float64{200, 0.0002, 3, 5, 1, 3, 6, 2}),
			func(x []float64) ([]float64, error) {
				o, err := SectionDeflectionLinear(vec6F(x), x[6], x[7],
					LinearLoad[float64]{W1: x[8], W2: x[9], A: x[10], B: x[11]}, x[12], x[13])
				return o[:], err
			},
			func(x, s []float64) ([]Uncertain, error) {
				o, err := SectionDeflectionLinearPropagate(x, s, nil)
				return o[:], err
			},
		},
	}
}

// Given valid inputs, when a new Propagate form runs, then each value has the bits of the
// plain call and each slope matches a central difference of the plain call.
func TestUncertainGlobalGradientMatchesDifference(t *testing.T) {
	for _, c := range globalCases() {
		got, err := c.prop(c.x, make([]float64, len(c.x)))
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		for k := range want {
			if math.Float64bits(got[k].Value) != math.Float64bits(want[k]) {
				t.Fatalf("%s out %d: value %v vs %v", c.name, k, got[k].Value, want[k])
			}
		}
		for i := range c.x {
			h := 1e-6 * math.Max(math.Abs(c.x[i]), 1e-3)
			hi, lo := append([]float64{}, c.x...), append([]float64{}, c.x...)
			hi[i] += h
			lo[i] -= h
			a, errA := c.plain(hi)
			b, errB := c.plain(lo)
			if errA != nil || errB != nil {
				t.Fatalf("%s: %v %v", c.name, errA, errB)
			}
			for k := range want {
				fd := (a[k] - b[k]) / (2 * h)
				g := got[k].Gradient[i]
				scale := math.Max(math.Abs(fd), math.Abs(g))
				if math.Abs(g-fd) > 1e-5*scale+1e-6 {
					t.Fatalf("%s out %d in %d: slope %v, difference %v", c.name, k, i, g, fd)
				}
			}
		}
	}
}

// Given an invalid first input, when a new form runs, then the error is the plain InvalidInputError;
// given a wrong number of inputs, then the caller gets an error and no value.
func TestUncertainGlobalErrors(t *testing.T) {
	for _, c := range globalCases() {
		x := append([]float64{}, c.x...)
		x[0] = math.NaN()
		_, err := c.prop(x, make([]float64, len(x)))
		var bad *InvalidInputError
		if !errors.As(err, &bad) {
			t.Errorf("%s: want InvalidInputError, got %v", c.name, err)
		}
		if _, err := c.prop(c.x[1:], make([]float64, len(c.x)-1)); err == nil {
			t.Errorf("%s: a short input list gave no error", c.name)
		}
	}
}

// Given the reference table of the scope, when the gradients are replayed, then each
// derivative has relative error at most 1e-9 (an exact zero is zero within 1e-12).
func TestUncertainGlobalReferenceReplay(t *testing.T) {
	text, err := os.ReadFile("../tests/data/uncertain_reference_scope.tsv")
	if err != nil {
		t.Skip("repository tests/data not present (module used alone)")
	}
	byName := map[string]globalCase{}
	for _, c := range globalCases() {
		byName[c.name] = c
	}
	rows := 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		c, ok := byName[f[0]]
		if !ok {
			t.Fatalf("no case for %s", f[0])
		}
		var x []float64
		for _, s := range strings.Split(f[1], ",") {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			x = append(x, v)
		}
		o, errO := strconv.Atoi(f[2])
		i, errI := strconv.Atoi(f[3])
		want, errW := strconv.ParseFloat(f[4], 64)
		if errO != nil || errI != nil || errW != nil {
			t.Fatalf("%s: bad fields %v %v %v", f[0], errO, errI, errW)
		}
		u, err := c.prop(x, make([]float64, len(x)))
		if err != nil {
			t.Fatalf("%s %v: %v", f[0], x, err)
		}
		got := u[o].Gradient[i]
		good := math.Abs(got) <= 1e-12
		if want != 0 {
			good = math.Abs((got-want)/want) <= 1e-9
		}
		if !good {
			t.Fatalf("%s %v out %d in %d: %v vs %v", f[0], x, o, i, got, want)
		}
		rows++
	}
	if rows < 900 {
		t.Fatalf("only %d rows", rows)
	}
}
