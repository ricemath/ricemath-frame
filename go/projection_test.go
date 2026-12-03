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

func TestLocalLoadErrorsNameInputsAndOverflowIsNoValue(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	o, p := [2]float64{}, [2]float64{3, 4}
	for _, c := range []struct {
		name       string
		qx, qy     float64
		start, end [2]float64
	}{{"qx", nan, 1, o, p}, {"qy", 1, inf, o, p}, {"start", 1, 1, [2]float64{nan, 0}, p}, {"end", 1, 1, o, [2]float64{0, inf}}, {"end", 1, 1, p, p}} {
		if _, err := LocalLoad(c.qx, c.qy, c.start, c.end); invalidName(err) != c.name || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("LocalLoad %v: %v", c, err)
		}
	}
	if _, err := LocalLoad(1.7e308, 1.7e308, o, [2]float64{1, 1}); !errors.Is(err, ErrNoValue) {
		t.Errorf("overflow: %v", err)
	}
}
