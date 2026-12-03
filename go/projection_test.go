package frame

import (
	"errors"
	"math"
	"testing"
)

func loadRow[T Float](f func(a []T) ([2]T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) {
		v, err := f(a)
		return v[intOf(a[0])], err
	}
}

func loadReplay[T Float](t *testing.T) {
	t.Helper()
	replayCase(t, "local_load", loadRow(func(a []T) ([2]T, error) {
		return LocalLoad(a[1], a[2], [2]T{a[3], a[4]}, [2]T{a[5], a[6]})
	}), [3]int{9, 1, 7})
	replayCase(t, "projected_load", loadRow(func(a []T) ([2]T, error) {
		return ProjectedLoad(a[1], [2]T{a[2], a[3]}, [2]T{a[4], a[5]})
	}), [3]int{11, 1, 10})
}

func TestLocalLoadAndProjectedLoadReplayF64(t *testing.T) { loadReplay[float64](t) }

func TestLocalLoadAndProjectedLoadReplayF32(t *testing.T) { loadReplay[float32](t) }

// invalidName returns the input name of an InvalidInputError in err, or "" for another error.
func invalidName(err error) string {
	var in *InvalidInputError
	if errors.As(err, &in) {
		return in.Name
	}
	return ""
}

func TestLocalLoadAndProjectedLoadErrorsNameInputs(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	o, p := [2]float64{0, 0}, [2]float64{3, 4}
	local := []struct {
		name       string
		qx, qy     float64
		start, end [2]float64
	}{
		{"qx", nan, 1, o, p}, {"qy", 1, inf, o, p}, {"start", 1, 1, [2]float64{nan, 0}, p},
		{"end", 1, 1, o, [2]float64{0, inf}}, {"end", 1, 1, p, p},
		{"qx", nan, nan, p, p}, {"qy", 1, nan, [2]float64{inf, 0}, p},
	}
	for _, c := range local {
		_, err := LocalLoad(c.qx, c.qy, c.start, c.end)
		if got := invalidName(err); got != c.name || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("LocalLoad %v: name %q, want %q (%v)", c, got, c.name, err)
		}
		_, err = ProjectedLoad(c.qy, c.start, c.end)
		want := c.name
		if want == "qx" {
			want = ""
			if !isFinite(c.qy) {
				want = "qy"
			}
		}
		if want != "" && invalidName(err) != want {
			t.Errorf("ProjectedLoad %v: name %q, want %q (%v)", c, invalidName(err), want, err)
		}
	}
}

func TestLocalLoadAndProjectedLoadOverflowIsNoValue(t *testing.T) {
	end := [2]float64{1, 1}
	_, e1 := LocalLoad(1.7e308, 1.7e308, [2]float64{}, end)
	_, e2 := LocalLoad(float32(3e38), 3e38, [2]float32{}, [2]float32{1, 1})
	if !errors.Is(e1, ErrNoValue) || !errors.Is(e2, ErrNoValue) {
		t.Errorf("overflow: %v, %v", e1, e2)
	}
}

func TestLocalLoadVerticalMemberAndHypotPreserved(t *testing.T) {
	w, err := LocalLoad(2.0, -3.0, [2]float64{0, 0}, [2]float64{0, 4})
	if err != nil || math.Float64bits(w[0]) != math.Float64bits(-3) || math.Float64bits(w[1]) != math.Float64bits(-2) {
		t.Errorf("vertical member: %v, %v", w, err)
	}
	for _, end := range [][2]float64{{3, 4}, {-3, 4}, {3, -4}, {-3, -4}, {0, -5}, {5, 0}, {1e20, 1e20}} {
		for _, q := range [][2]float64{{3, -7}, {0, 0}, {-11, 2}} {
			w := must(LocalLoad(q[0], q[1], [2]float64{}, end))
			if math.Abs(math.Hypot(w[0], w[1])-math.Hypot(q[0], q[1])) > 16*ulp(math.Hypot(q[0], q[1]))+1e-300 {
				t.Errorf("hypot %v %v: %v", end, q, w)
			}
		}
	}
}

func TestProjectedLoadHorizontalVerticalAndTotalLoad(t *testing.T) {
	if w := must(ProjectedLoad(-10.0, [2]float64{0, 0}, [2]float64{4, 0})); w[1] != -10 {
		t.Errorf("horizontal member: %v", w)
	}
	for _, end := range [][2]float64{{0, 5}, {0, -5}} {
		for _, v := range must(ProjectedLoad(-10.0, [2]float64{}, end)) {
			if v != 0 {
				t.Errorf("vertical member %v: %v", end, v)
			}
		}
	}
	for _, end := range [][2]float64{{3, 4}, {-3, 4}, {3, -4}, {-3, -4}} {
		w := must(ProjectedLoad(-10.0, [2]float64{}, end))
		c, s := end[0]/5, end[1]/5
		if math.Abs((s*w[0]+c*w[1])*5+30) > 8*ulp(30) || math.Abs(c*w[0]-s*w[1]) > 8*ulp(10) {
			t.Errorf("total load %v: %v", end, w)
		}
	}
}
