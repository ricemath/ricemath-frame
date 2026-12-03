package frame

import (
	"math"
	"testing"
)

func fefRow[T Float](f func(a []T) ([6]T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) {
		v, err := f(a)
		return at(v, a[0]), err
	}
}

func fefReplay[T Float](t *testing.T, uniform [3]int) {
	t.Helper()
	replayCase(t, "fef_uniform", fefRow(func(a []T) ([6]T, error) { return FefUniform(a[1], a[2]) }), uniform)
	replayCase(t, "fef_partial_uniform", fefRow(func(a []T) ([6]T, error) {
		return FefPartialUniform(a[1], a[2], a[3], a[4])
	}), [3]int{39, 3, 36})
	replayCase(t, "fef_point", fefRow(func(a []T) ([6]T, error) { return FefPoint(a[1], a[2], a[3]) }), [3]int{44, 2, 40})
	replayCase(t, "fef_couple", fefRow(func(a []T) ([6]T, error) { return FefCouple(a[1], a[2], a[3]) }), [3]int{31, 1, 30})
}

func TestFefUniformReplaysF64(t *testing.T) { fefReplay[float64](t, [3]int{32, 2, 30}) }

func TestFefUniformReplaysF32(t *testing.T) { fefReplay[float32](t, [3]int{27, 3, 24}) }

func ulp(scale float64) float64 {
	scale = math.Abs(scale)
	return math.Float64frombits(math.Float64bits(scale)+1) - scale
}

func balance(t *testing.T, v [6]float64, l, load, moment float64) {
	t.Helper()
	m := math.Max
	if v[0] != 0 || v[3] != 0 {
		t.Errorf("axial forces %g %g", v[0], v[3])
	}
	forceScale := m(m(math.Abs(v[1]), math.Abs(v[4])), math.Abs(load))
	if math.Abs(v[1]+v[4]+load) > 16*ulp(forceScale) {
		t.Errorf("force balance %v", v)
	}
	momentScale := m(m(math.Abs(v[2]), math.Abs(v[5])), m(math.Abs(l*v[4]), math.Abs(moment)))
	if math.Abs(v[2]+v[5]+l*v[4]+moment) > 16*ulp(momentScale) {
		t.Errorf("moment balance %v", v)
	}
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func TestFefUniformEquilibriumForEachLoad(t *testing.T) {
	for _, c := range [][4]float64{{3, 0.2, 1.7, 2}, {-7, 2, 5, 8}, {0.25, 0, 0.5, 0.5}} {
		q, a, b, l := c[0], c[1], c[2], c[3]
		balance(t, must(FefUniform(q, l)), l, q*l, q*l*l/2)
		total := q * (b - a)
		balance(t, must(FefPartialUniform(q, a, b, l)), l, total, total*(a+b)/2)
		balance(t, must(FefPoint(q, a, l)), l, q, q*a)
		balance(t, must(FefCouple(q, a, l)), l, 0, q)
	}
}

func TestFefPartialUniformCoversAndSplitsWhole(t *testing.T) {
	for _, c := range [][2]float64{{3, 2}, {-7, 8}, {0.25, 0.5}} {
		w, l := c[0], c[1]
		whole := must(FefUniform(w, l))
		partial := must(FefPartialUniform(w, 0, l, l))
		first := must(FefPartialUniform(w, 0, l/2, l))
		second := must(FefPartialUniform(w, l/2, l, l))
		for i, expected := range whole {
			if math.Abs(partial[i]-expected) > 8*ulp(expected) || math.Abs(first[i]+second[i]-expected) > 8*ulp(expected) {
				t.Errorf("entry %d: whole %g partial %g halves %g", i, expected, partial[i], first[i]+second[i])
			}
		}
	}
}

func TestFefPointAtEitherEndIsExact(t *testing.T) {
	for _, c := range [][2]float64{{3, 2}, {-7, 8}, {0.25, 0.5}} {
		p, l := c[0], c[1]
		cases := []struct {
			a        float64
			expected [6]float64
		}{{0, [6]float64{0, -p, 0, 0, 0, 0}}, {l, [6]float64{0, 0, 0, 0, -p, 0}}}
		for _, k := range cases {
			for i, v := range must(FefPoint(p, k.a, l)) {
				// Signed zero represents the same exact zero force.
				if math.Float64bits(v+0) != math.Float64bits(k.expected[i]+0) {
					t.Errorf("a=%g entry %d: %g, want %g", k.a, i, v, k.expected[i])
				}
			}
		}
	}
}

func TestFefPointInputErrorsAndCheckOrder(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	check := func(err error, want string) {
		t.Helper()
		if got := inputName(err); got != want {
			t.Errorf("name %q, want %q", got, want)
		}
	}
	_, e := FefPoint(1.0, 3, 2)
	check(e, "a")
	_, e = FefCouple(1.0, 3, 2)
	check(e, "a")
	_, e = FefPartialUniform(1.0, 3, 4, 2)
	check(e, "a")
	for _, b := range []float64{0, 1, 3, nan} {
		_, e = FefPartialUniform(1.0, 1, b, 2)
		check(e, "b")
	}
	_, e = FefUniform(1.0, 0)
	check(e, "l")
	_, e = FefPoint(1.0, nan, 0)
	check(e, "l")
	_, e = FefCouple(1.0, -1, 0)
	check(e, "l")
	_, e = FefPartialUniform(1.0, -1, 0, 0)
	check(e, "l")
	_, e = FefUniform(nan, 0)
	check(e, "w")
	_, e = FefPartialUniform(inf, -1, 0, 0)
	check(e, "w")
	_, e = FefPoint(inf, -1, 0)
	check(e, "p")
	_, e = FefCouple(nan, -1, 0)
	check(e, "m")
	for _, a := range []float64{-1, nan, inf} {
		_, e = FefPoint(1.0, a, 2)
		check(e, "a")
		_, e = FefCouple(1.0, a, 2)
		check(e, "a")
		_, e = FefPartialUniform(1.0, a, 1, 2)
		check(e, "a")
	}
}
