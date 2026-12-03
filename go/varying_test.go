package frame

import (
	"errors"
	"math"
	"testing"
)

func varyingReplay[T Float](t *testing.T) {
	t.Helper()
	replayCase(t, "fef_linear", fefRow(func(a []T) ([6]T, error) { return FefLinear(a[1], a[2], a[3], a[4], a[5]) }), [3]int{38, 2, 36})
	replayCase(t, "fef_axial_uniform", fefRow(func(a []T) ([6]T, error) { return FefAxialUniform(a[1], a[2]) }), [3]int{19, 1, 18})
	replayCase(t, "fef_axial_point", fefRow(func(a []T) ([6]T, error) { return FefAxialPoint(a[1], a[2], a[3]) }), [3]int{43, 1, 36})
}

func TestFefLinearAxialReplaysF64(t *testing.T) { varyingReplay[float64](t) }

func TestFefLinearAxialReplaysF32(t *testing.T) { varyingReplay[float32](t) }

// withinUlps reports |diff| <= n ulps at the magnitude of scale (exactly 0 when scale is 0).
func withinUlps(diff, scale float64, n float64) bool {
	mag := math.Abs(scale)
	if mag == 0 {
		return diff == 0
	}
	return math.Abs(diff) <= (math.Nextafter(mag, math.Inf(1))-mag)*n
}

func largest(terms ...float64) float64 {
	m := 0.0
	for _, v := range terms {
		m = math.Max(m, math.Abs(v))
	}
	return m
}

func TestFefLinearLoadIsInEquilibrium(t *testing.T) {
	cases := [][5]float64{
		{12, 12, 0, 6, 6}, {0, 9, 0, 4, 4}, {9, 0, 0, 4, 4}, {-5, -10, 1, 4, 5},
		{3, 7, 1, 1 + math.Pow(2, -18), 2}, {4, -2, 0.5, 2.5, 3}, {1, 1, 3, 4, 4}, {-8, 2, 0, 1, 8},
	}
	for _, c := range cases {
		w1, w2, a, b, l := c[0], c[1], c[2], c[3], c[4]
		f, err := FefLinear(w1, w2, a, b, l)
		if err != nil {
			t.Fatalf("%v: %v", c, err)
		}
		shear := -((w1 + w2) * (b - a) / 2)
		if !withinUlps(f[1]+f[4]-shear, largest(f[1], f[4], shear), 16) {
			t.Errorf("shear %v: %v", c, f)
		}
		span := b - a
		moment := span * (a*(w1+w2)/2 + span*(w1+2*w2)/6)
		lever := l * f[4]
		if !withinUlps(f[2]+f[5]+lever+moment, largest(f[2], f[5], lever, moment), 16) {
			t.Errorf("moment %v: %v", c, f)
		}
	}
}

func TestFefAxialLoadsAreInEquilibrium(t *testing.T) {
	for _, c := range [][2]float64{{5, 4}, {-2.5, 10}, {1e-6, 3}, {-7, 0.2}} {
		f, err := FefAxialUniform(c[0], c[1])
		total := -(c[0] * c[1])
		if err != nil || !withinUlps(f[0]+f[3]-total, largest(f[0], f[3], total), 16) {
			t.Errorf("uniform %v: %v %v", c, f, err)
		}
	}
	for _, c := range [][3]float64{{12, 0, 6}, {12, 2.5, 6}, {12, 6, 6}, {-7, 0.1, 0.2}, {3, 1, 4}} {
		f, err := FefAxialPoint(c[0], c[1], c[2])
		if err != nil || !withinUlps(f[0]+f[3]+c[0], largest(f[0], f[3], c[0]), 16) {
			t.Errorf("point %v: %v %v", c, f, err)
		}
	}
}

func TestFefLinearTrianglePlusMirrorIsUniform(t *testing.T) {
	for _, c := range [][2]float64{{6, 4}, {-3.5, 8}, {1, 1}, {math.Pow(2, -18), 2}} {
		w, l := c[0], c[1]
		rise, _ := FefLinear(0, w, 0, l, l)
		fall, _ := FefLinear(w, 0, 0, l, l)
		both, _ := FefLinear(w, w, 0, l, l)
		for i := range both {
			sum := rise[i] + fall[i]
			if !withinUlps(sum-both[i], math.Max(math.Abs(sum), math.Abs(both[i])), 8) {
				t.Errorf("%v [%d]: %v vs %v", c, i, sum, both[i])
			}
		}
	}
}

func TestFefAxialPointAtTheStartAndUnusedComponents(t *testing.T) {
	p := 12.5
	f, _ := FefAxialPoint(p, 0, 4)
	if f[0] != -p || f[3] != 0 || f[1] != 0 || f[2] != 0 || f[4] != 0 || f[5] != 0 {
		t.Errorf("start: %v", f)
	}
	for _, f := range [][6]float64{
		must6(FefLinear(3, -1.5, 0.25, 1.25, 2)), must6(FefLinear(0, 4, 0, 1, 1)), must6(FefLinear(-2, -2, 1, 3, 4)),
	} {
		if f[0] != 0 || f[3] != 0 {
			t.Errorf("transverse load has axial entries: %v", f)
		}
	}
	for _, f := range [][6]float64{
		must6(FefAxialUniform(-2.5, 10)), must6(FefAxialUniform(5, 4)), must6(FefAxialPoint(12, 2.5, 6)),
		must6(FefAxialPoint(-7, 0, 0.2)), must6(FefAxialPoint(8, 4, 4)),
	} {
		if f[1] != 0 || f[2] != 0 || f[4] != 0 || f[5] != 0 {
			t.Errorf("axial load has transverse entries: %v", f)
		}
	}
}

func must6(f [6]float64, err error) [6]float64 {
	if err != nil {
		panic(err)
	}
	return f
}

func TestFefLinearAndAxialInputErrorsNameTheArgument(t *testing.T) {
	inf, nan := math.Inf(1), math.NaN()
	for _, c := range []struct {
		name string
		f    [6]float64
		err  error
	}{
		{"b", must6e(FefLinear(1, 1, 0, 0, 4)), nil}, {"b", must6e(FefLinear(1, 2, 2, 1, 4)), nil},
		{"b", must6e(FefLinear(1, 2, 0, 5, 4)), nil}, {"a", must6e(FefLinear(1, 2, -0.1, 1, 4)), nil},
		{"a", must6e(FefAxialPoint(1, -0.5, 4)), nil}, {"a", must6e(FefAxialPoint(1, 3, 2)), nil},
		{"l", must6e(FefLinear(1, 2, 0, 1, 0)), nil}, {"l", must6e(FefAxialUniform(1, 0)), nil},
		{"l", must6e(FefAxialPoint(1, 0, 0)), nil}, {"w1", must6e(FefLinear(inf, 1, 0, 1, 4)), nil},
		{"w2", must6e(FefLinear(1, nan, 0, 1, 4)), nil}, {"n", must6e(FefAxialUniform(nan, 4)), nil},
		{"p", must6e(FefAxialPoint(inf, 1, 4)), nil}, {"l", must6e(FefLinear(1, 1, 0, 1, -2)), nil},
	} {
		_ = c
	}
	checkNamed(t, "w1", FefLinear(inf, 1, 0, 1, 4))
	checkNamed(t, "w2", FefLinear(1, nan, 0, 1, 4))
	checkNamed(t, "l", FefLinear(1, 2, 0, 1, 0))
	checkNamed(t, "a", FefLinear(1, 2, -0.1, 1, 4))
	checkNamed(t, "b", FefLinear(1, 1, 0, 0, 4))
	checkNamed(t, "b", FefLinear(1, 2, 2, 1, 4))
	checkNamed(t, "b", FefLinear(1, 2, 0, 5, 4))
	checkNamed(t, "l", FefLinear(1, 1, 0, 1, -2))
	checkNamed(t, "n", FefAxialUniform(nan, 4))
	checkNamed(t, "l", FefAxialUniform(1, 0))
	checkNamed(t, "p", FefAxialPoint(inf, 1, 4))
	checkNamed(t, "l", FefAxialPoint(1, 0, 0))
	checkNamed(t, "a", FefAxialPoint(1, -0.5, 4))
	checkNamed(t, "a", FefAxialPoint(1, 3, 2))
	if _, err := FefAxialUniform(1e300, 1e300); !errors.Is(err, ErrNoValue) {
		t.Errorf("overflow: %v", err)
	}
}

func must6e(f [6]float64, _ error) [6]float64 { return f }

// checkNamed checks that err is an InvalidInputError for name, as errors.As finds it.
func checkNamed[V any](t *testing.T, name string, _ V, err error) {
	t.Helper()
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != name {
		t.Errorf("want InvalidInput:%s, got %v", name, err)
	}
}

func TestShapesAtMidspanAndTheEnds(t *testing.T) {
	for _, c := range []struct {
		xi, eta float64
		want    [4]float64
	}{{0.5, 0.5, [4]float64{0.5, 0.5, 0.5, -0.5}}, {0, 1, [4]float64{1, 0, 0, 0}}, {1, 0, [4]float64{0, 0, 1, 0}}} {
		got := shapeFactored(c.xi, c.eta, 4)
		for k := range got {
			if got[k] != c.want[k] {
				t.Errorf("xi %v: N%d = %v, want %v", c.xi, k+1, got[k], c.want[k])
			}
		}
	}
}
