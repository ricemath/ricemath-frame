package frame

import (
	"errors"
	"math"
	"testing"
)

func thermalRow[T Float](a []T) (T, error) {
	v, err := FefThermal(a[1], a[2], a[3], a[4], a[5], a[6], a[7])
	return at(v, a[0]), err
}

func TestFefThermalReplayF64(t *testing.T) {
	replayCase(t, "fef_thermal", thermalRow[float64], [3]int{26, 2, 18})
}

func TestFefThermalReplayF32(t *testing.T) {
	replayCase(t, "fef_thermal", thermalRow[float32], [3]int{26, 2, 18})
}

func within64(t *testing.T, actual, expected float64, ulps uint64) {
	t.Helper()
	a, b := math.Float64bits(actual), math.Float64bits(expected)
	if d := max(a, b) - min(a, b); d > ulps {
		t.Errorf("%v != %v within %d ulps", actual, expected, ulps)
	}
}

func isZero(t *testing.T, v float64) {
	t.Helper()
	if math.Float64bits(math.Abs(v)) != 0 {
		t.Errorf("%v is not zero", v)
	}
}

func TestFefThermalComponentsAndSuperposition(t *testing.T) {
	e, a, i, alpha, depth := 210.0, 0.7, 0.03, 0.000012, 0.4
	for _, dt := range []float64{-23, 0, 37} {
		for _, g := range []float64{-12, 0, 19} {
			uni, _ := FefThermal(e, a, i, alpha, dt, 0, depth)
			bend, _ := FefThermal(e, a, i, alpha, 0, g, depth)
			both, err := FefThermal(e, a, i, alpha, dt, g, depth)
			if err != nil {
				t.Fatal(err)
			}
			for _, k := range []int{1, 2, 4, 5} {
				isZero(t, uni[k])
			}
			for _, k := range []int{0, 1, 3, 4} {
				isZero(t, bend[k])
			}
			within64(t, uni[3], -uni[0], 0)
			within64(t, math.Abs(uni[0]), e*a*alpha*math.Abs(dt), 8)
			within64(t, bend[5], -bend[2], 0)
			within64(t, math.Abs(bend[2]), e*i*alpha*math.Abs(g)/depth, 8)
			for k := range both {
				within64(t, both[k], uni[k]+bend[k], 8)
			}
		}
	}
}

func TestFefThermalHoldsFreeExpansionAndCurvature(t *testing.T) {
	e, a, i, alpha, dt, g, depth, l := 128.0, 0.5, 0.25, 0.125, 2.0, 4.0, 2.0, 4.0
	curv := alpha * g / depth
	free := [6]float64{0, 0, 0, alpha * dt * l, -curv * l * l / 2, -curv * l}
	k, _ := LocalStiffness(e, a, i, l)
	f, _ := FefThermal(e, a, i, alpha, dt, g, depth)
	for r, row := range k {
		res := 0.0
		for c, v := range row {
			res += -v * free[c]
		}
		within64(t, math.Abs(f[r]), math.Abs(res), 8)
		if f[r] != 0 {
			within64(t, f[r], res, 8)
		}
	}
}

func TestFefThermalLocalRotationPreservesLoadLength(t *testing.T) {
	for _, end := range [][2]float64{{3, 4}, {-3, 4}, {0, -5}, {5, 0}, {1e20, 1e20}} {
		for _, q := range [][2]float64{{3, -7}, {0, 0}, {-11, 2}} {
			w, err := LocalLoad(q[0], q[1], [2]float64{}, end)
			if err != nil {
				t.Fatal(err)
			}
			within64(t, math.Hypot(w[0], w[1]), math.Hypot(q[0], q[1]), 4)
		}
	}
}

func TestFefThermalProjectedLoadPreservesVerticalLoad(t *testing.T) {
	for _, end := range [][2]float64{{0, 5}, {0, -5}} {
		w, _ := ProjectedLoad(-10.0, [2]float64{}, end)
		isZero(t, w[0])
		isZero(t, w[1])
	}
	for _, end := range [][2]float64{{3, 4}, {-3, 4}, {3, -4}, {-3, -4}} {
		w, _ := ProjectedLoad(-10.0, [2]float64{}, end)
		c, s := end[0]/5, end[1]/5
		within64(t, (s*w[0]+c*w[1])*5, -10.0*3, 8)
		if math.Abs(c*w[0]-s*w[1]) > 8*0x1p-52*10 {
			t.Errorf("horizontal part %v", c*w[0]-s*w[1])
		}
	}
}

func TestFefThermalErrorNamesAndOrder(t *testing.T) {
	_, err := FefThermal(1.0, 1, 1, 1, 1, 1, 0)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "depth" {
		t.Fatalf("depth: %v", err)
	}
	for index, name := range []string{"e", "a", "i", "alpha", "dt", "dt_grad", "depth"} {
		args := [7]float64{1, 1, 1, 1, 1, 1, 1}
		for k := index; k < 7; k++ {
			args[k] = math.NaN()
		}
		_, err := FefThermal(args[0], args[1], args[2], args[3], args[4], args[5], args[6])
		if !errors.As(err, &in) || in.Name != name {
			t.Errorf("%s: got %v", name, err)
		}
	}
	if _, err := FefThermal(math.MaxFloat64, 2, 1, 1, 1, 0, 1); !errors.Is(err, ErrNoValue) {
		t.Errorf("float64 overflow: %v", err)
	}
	if _, err := FefThermal(float32(math.MaxFloat32), 2, 1, 1, 1, 0, 1); !errors.Is(err, ErrNoValue) {
		t.Errorf("float32 overflow: %v", err)
	}
}

func TestFefThermalDirectionErrors(t *testing.T) {
	nan := math.NaN()
	for _, tc := range []struct {
		err  error
		name string
	}{
		{errorOf(LocalLoad(1.0, 1, [2]float64{2, 3}, [2]float64{2, 3})), "end"},
		{errorOf(ProjectedLoad(1.0, [2]float64{2, 3}, [2]float64{2, 3})), "end"},
		{errorOf(LocalLoad(nan, nan, [2]float64{nan, nan}, [2]float64{nan, nan})), "qx"},
		{errorOf(LocalLoad(1, nan, [2]float64{nan, nan}, [2]float64{nan, nan})), "qy"},
		{errorOf(LocalLoad(1.0, 1, [2]float64{nan, nan}, [2]float64{nan, nan})), "start"},
		{errorOf(LocalLoad(1.0, 1, [2]float64{}, [2]float64{nan, nan})), "end"},
		{errorOf(ProjectedLoad(nan, [2]float64{nan, nan}, [2]float64{nan, nan})), "qy"},
		{errorOf(ProjectedLoad(1.0, [2]float64{nan, nan}, [2]float64{nan, nan})), "start"},
		{errorOf(ProjectedLoad(1.0, [2]float64{}, [2]float64{nan, nan})), "end"},
	} {
		var in *InvalidInputError
		if !errors.As(tc.err, &in) || in.Name != tc.name {
			t.Errorf("want %s: %v", tc.name, tc.err)
		}
	}
	if _, err := LocalLoad(float32(math.MaxFloat32), float32(math.MaxFloat32), [2]float32{}, [2]float32{1, 1}); !errors.Is(err, ErrNoValue) {
		t.Errorf("local overflow: %v", err)
	}
}

func errorOf[V any](_ V, err error) error { return err }
