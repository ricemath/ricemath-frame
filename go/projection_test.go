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
	replayCase(t, "local_load", loadRow(func(a []T) ([2]T, error) {
		return LocalLoad(a[1], a[2], [2]T{a[3], a[4]}, [2]T{a[5], a[6]})
	}), [3]int{9, 1, 7})
	replayCase(t, "projected_load", loadRow(func(a []T) ([2]T, error) {
		return ProjectedLoad(a[1], [2]T{a[2], a[3]}, [2]T{a[4], a[5]})
	}), [3]int{11, 1, 10})
}

func TestLocalLoadAndProjectedLoadReplay(t *testing.T) {
	loadReplay[float64](t)
	loadReplay[float32](t)
}

// invalidName returns the input name of an InvalidInputError in err, or "" for another error.
func invalidName(err error) string {
	var in *InvalidInputError
	if errors.As(err, &in) {
		return in.Name
	}
	return ""
}

func TestLocalLoadErrorsNameInputs(t *testing.T) {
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
}

func projectionErrors[T Float](t *testing.T) {
	nan, inf := T(math.NaN()), T(math.Inf(1))
	o, p := [2]T{}, [2]T{3, 4}
	for _, c := range []struct {
		name       string
		qx, qy     T
		start, end [2]T
	}{
		{"qx", nan, nan, [2]T{nan, 0}, [2]T{nan, 0}},
		{"qy", 1, inf, [2]T{nan, 0}, [2]T{nan, 0}},
		{"start", 1, 1, [2]T{0, nan}, [2]T{nan, 0}},
		{"end", 1, 1, o, [2]T{inf, 0}},
		{"end", 1, 1, p, p},
	} {
		_, err := LocalLoad(c.qx, c.qy, c.start, c.end)
		if invalidName(err) != c.name {
			t.Errorf("LocalLoad want %s, got %v", c.name, err)
		}
		if c.name != "qx" {
			_, err = ProjectedLoad(c.qy, c.start, c.end)
			if invalidName(err) != c.name {
				t.Errorf("ProjectedLoad want %s, got %v", c.name, err)
			}
		}
	}
	largest := math.MaxFloat64
	if is32[T]() {
		largest = math.MaxFloat32
	}
	_, err := LocalLoad(T(largest), T(largest), o, [2]T{1, 1})
	var no *NoValueError
	if !errors.As(err, &no) {
		t.Errorf("LocalLoad overflow: %v", err)
	}
	_, err = ProjectedLoad(T(1), [2]T{-T(largest), 0}, [2]T{T(largest), 0})
	if !errors.As(err, &no) {
		t.Errorf("ProjectedLoad unrepresentable direction: %v", err)
	}
}

func TestLocalLoadAndProjectedLoadErrorOrderAndOverflow(t *testing.T) {
	projectionErrors[float64](t)
	projectionErrors[float32](t)
}
