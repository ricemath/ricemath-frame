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
