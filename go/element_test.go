package frame

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func localRow[T Float](a []T) (T, error) {
	k, err := LocalStiffness(a[1], a[2], a[3], a[4])
	return at2(k, a[0]), err
}

func globalRow[T Float](a []T) (T, error) {
	k, err := GlobalStiffness(a[1], a[2], a[3], [2]T{a[4], a[5]}, [2]T{a[6], a[7]})
	return at2(k, a[0]), err
}

func barRow[T Float](a []T) (T, error) {
	k, err := TrussGlobalStiffness(a[1], a[2], [2]T{a[3], a[4]}, [2]T{a[5], a[6]})
	return at2(k, a[0]), err
}

func replayCase[T Float](t *testing.T, function string, f func([]T) (T, error), want [3]int) {
	t.Helper()
	r := replay(t, function, f)
	t.Logf("%s %s: rows %d, error rows %d, x rows %d, worst %.3g", fileOf[T](), function, r.rows, r.errorRows, r.xRows, r.worst)
	if r.counts() != want {
		t.Errorf("%s: counts %v, want %v", function, r.counts(), want)
	}
}

func TestFrameLocalStiffnessReplayF64(t *testing.T) {
	replayCase(t, "frame_local_stiffness", localRow[float64], [3]int{366, 6, 360})
}

func TestFrameLocalStiffnessReplayF32(t *testing.T) {
	replayCase(t, "frame_local_stiffness", localRow[float32], [3]int{331, 7, 324})
}

func TestFrameGlobalStiffnessReplayF64(t *testing.T) {
	replayCase(t, "frame_global_stiffness", globalRow[float64], [3]int{436, 4, 416})
}

func TestFrameGlobalStiffnessReplayF32(t *testing.T) {
	replayCase(t, "frame_global_stiffness", globalRow[float32], [3]int{401, 5, 380})
}

func TestTrussGlobalStiffnessReplayF64(t *testing.T) {
	replayCase(t, "truss_global_stiffness", barRow[float64], [3]int{132, 4, 116})
}

func TestTrussGlobalStiffnessReplayF32(t *testing.T) {
	replayCase(t, "truss_global_stiffness", barRow[float32], [3]int{132, 4, 116})
}

func rel(a, b float64) float64 {
	return math.Abs(a-b) / math.Max(math.Max(math.Abs(a), math.Abs(b)), 0x1p-1022)
}

// Route P: the matrices are symmetric, and a rigid translation gives no end forces.
func TestFrameGlobalStiffnessSymmetricAndFreeOfRigidBodyForces(t *testing.T) {
	k, err := GlobalStiffness(2e8, 4e-3, 8e-5, [2]float64{1, 2}, [2]float64{-2, 6})
	if err != nil {
		t.Fatal(err)
	}
	for r := range 6 {
		for c := range 6 {
			if math.Float64bits(k[r][c]) != math.Float64bits(k[c][r]) {
				t.Errorf("(%d, %d) not symmetric", r, c)
			}
		}
		f := k[r][0] + k[r][1] + k[r][3] + k[r][4]
		if math.Abs(f) > 1e-9*math.Max(math.Abs(k[0][0]), math.Abs(k[1][1])) {
			t.Errorf("row %d: translation force %g", r, f)
		}
	}
	tr, err := TrussGlobalStiffness(float32(70e9), 1.5e-3, [2]float32{0, 0}, [2]float32{3, 4})
	if err != nil {
		t.Fatal(err)
	}
	for r := range 4 {
		if f := tr[r][0] + tr[r][2]; abs(f) > 1e-6*tr[0][0] {
			t.Errorf("truss row %d: %g", r, f)
		}
	}
}

// Route P: a member along +x has the global matrix equal to the local matrix, and a rigid
// rotation about the start node gives no end forces.
func TestFrameGlobalStiffnessRotationProperties(t *testing.T) {
	kl, err := LocalStiffness(3e4, 0.09, 6.75e-4, 3.0)
	if err != nil {
		t.Fatal(err)
	}
	kg, err := GlobalStiffness(3e4, 0.09, 6.75e-4, [2]float64{5, 1}, [2]float64{8, 1})
	if err != nil {
		t.Fatal(err)
	}
	for r := range 6 {
		for c := range 6 {
			if rel(kl[r][c], kg[r][c]) >= 1e-15 {
				t.Errorf("(%d, %d): %g vs %g", r, c, kl[r][c], kg[r][c])
			}
		}
	}
	k, err := GlobalStiffness(2e8, 4e-3, 8e-5, [2]float64{0, 0}, [2]float64{3, 4})
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range k {
		if f := row[2] - 4*row[3] + 3*row[4] + row[5]; math.Abs(f) > 1e-9*1e5 {
			t.Errorf("rotation force %g", f)
		}
	}
}

// Route P: a scale of the length by s scales EA/l by 1/s and 12EI/l^3 by 1/s^3.
func TestFrameLocalStiffnessLengthScaling(t *testing.T) {
	a, errA := LocalStiffness(2e8, 4e-3, 8e-5, 4.0)
	b, errB := LocalStiffness(2e8, 4e-3, 8e-5, 8.0)
	if errA != nil || errB != nil {
		t.Fatal(errA, errB)
	}
	if rel(a[0][0], 2*b[0][0]) >= 1e-15 || rel(a[1][1], 8*b[1][1]) >= 1e-15 ||
		rel(a[1][2], 4*b[1][2]) >= 1e-15 || rel(a[2][2], 2*b[2][2]) >= 1e-15 {
		t.Error("length scaling")
	}
}

func inputName(err error) string {
	var in *InvalidInputError
	if errors.As(err, &in) {
		return in.Name
	}
	return "none"
}

func TestFrameLocalStiffnessInputErrorsNameTheArgument(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	_, e1 := LocalStiffness(0.0, 1, 1, 1)
	_, e2 := LocalStiffness(1.0, nan, 1, 1)
	_, e3 := LocalStiffness(1.0, 1, -1, 1)
	_, e4 := LocalStiffness(1.0, 1, 1, 0)
	_, e5 := GlobalStiffness(1.0, 1, 1, [2]float64{}, [2]float64{})
	_, e6 := GlobalStiffness(1.0, 1, 1, [2]float64{inf, 0}, [2]float64{})
	for i, c := range []struct {
		err  error
		name string
	}{{e1, "e"}, {e2, "a"}, {e3, "i"}, {e4, "l"}, {e5, "end"}, {e6, "start"}} {
		if got := inputName(c.err); got != c.name {
			t.Errorf("case %d: name %q, want %q", i, got, c.name)
		}
	}
}

func TestFrameLocalStiffnessDirectionChecksThePoints(t *testing.T) {
	c, s, l, err := direction([2]float64{0, 0}, [2]float64{3, 4})
	if err != nil || c != 0.6 || s != 0.8 || l != 5 {
		t.Fatalf("direction: %v %v %v %v", c, s, l, err)
	}
	_, _, _, err = direction([2]float64{math.NaN(), 0}, [2]float64{1, 0})
	if inputName(err) != "start" {
		t.Errorf("start: %v", err)
	}
	_, _, _, err = direction([2]float32{0, 0}, [2]float32{float32(math.Inf(1)), 0})
	if inputName(err) != "end" {
		t.Errorf("end: %v", err)
	}
	_, _, _, err = direction([2]float64{1, 1}, [2]float64{1, 1})
	if inputName(err) != "end" {
		t.Errorf("same point: %v", err)
	}
}

func TestFrameLocalStiffnessOverflowIsNoValue(t *testing.T) {
	_, e1 := LocalStiffness(1e300, 1, 1, 1e-10)
	_, e2 := GlobalStiffness(float32(1e38), 1e10, 1, [2]float32{0, 0}, [2]float32{1e-10, 0})
	_, e3 := TrussGlobalStiffness(1e300, 1e10, [2]float64{0, 0}, [2]float64{1e-10, 0})
	for i, err := range []error{e1, e2, e3} {
		if !errors.Is(err, ErrNoValue) {
			t.Errorf("case %d: %v", i, err)
		}
	}
}

// geometricReplay replays a geometric fixture file (no column line; fields: function,
// args with the entry first, error, o, scale, k, x).
func geometricReplay[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/geometric.tsv"
	text, err := os.ReadFile("../tests/data/geometric.tsv")
	if is32[T]() {
		path = "../tests/data/geometric_f32.tsv"
		text, err = os.ReadFile("../tests/data/geometric_f32.tsv")
	}
	if err != nil {
		t.Fatal(err)
	}
	var counts [3]int
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		args := strings.Split(f[1], ",")
		entry, err := strconv.Atoi(args[0])
		if err != nil {
			t.Fatal(err)
		}
		a := make([]T, 0, len(args)-1)
		for _, s := range args[1:] {
			a = append(a, fromF64[T](num(s)))
		}
		var k [6][6]T
		if f[0] == "frame_local_geometric_stiffness" {
			k, err = LocalGeometricStiffness(a[0], a[1])
		} else {
			k, err = GlobalGeometricStiffness(a[0], [2]T{a[1], a[2]}, [2]T{a[3], a[4]})
		}
		if f[2] != "-" {
			want := strings.TrimPrefix(f[2], "InvalidInput:")
			if got := geometricErrorName(err); got != want {
				t.Errorf("%s: error %q, want %q", line, got, want)
			}
			counts[2]++
			continue
		}
		o, scale, kk, x := num(f[3]), num(f[4]), num(f[5]), num(f[6])
		y := float64(k[entry/6][entry%6])
		if !(math.Abs(y-o) <= kk*float64(epsilon[T]())*scale) || !(math.Abs(x-o) <= 1e-9*scale) {
			t.Errorf("%s: %g", line, y)
		}
		if strings.Contains(f[0], "global") {
			counts[1]++
		} else {
			counts[0]++
		}
	}
	if counts != [3]int{20, 21, 4} {
		t.Errorf("counts %v", counts)
	}
	t.Logf("%s: local %d, global %d, error rows %d", path, counts[0], counts[1], counts[2])
}

func geometricErrorName(err error) string {
	var in *InvalidInputError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.Is(err, ErrNoValue):
		return "NoValue"
	}
	return "unexpected error"
}

func bits[T Float](v T) uint64 { return math.Float64bits(float64(v)) }

func geometricProperties[T Float](t *testing.T) {
	t.Helper()
	for _, rotated := range []bool{false, true} {
		matrix := func(n T) [6][6]T {
			end := [2]T{-2, 6}
			var k [6][6]T
			var err error
			if rotated {
				k, err = GlobalGeometricStiffness(n, [2]T{1, 2}, end)
			} else {
				k, err = LocalGeometricStiffness(n, 5)
			}
			if err != nil {
				t.Fatal(err)
			}
			return k
		}
		for _, n := range []T{-1000, 25000} {
			k, doubled, zero := matrix(n), matrix(2*n), matrix(0)
			for r := range 6 {
				for c := range 6 {
					if bits(k[r][c]) != bits(k[c][r]) || bits(doubled[r][c]) != bits(2*k[r][c]) || bits(abs(zero[r][c])) != 0 {
						t.Errorf("rotated %v n %v (%d, %d)", rotated, n, r, c)
					}
				}
				for _, c := range []int{0, 1} {
					force := abs(k[r][c] + k[r][c+3])
					scale := abs(k[r][c]) + abs(k[r][c+3])
					if force > fromF64[T](4)*epsilon[T]()*scale {
						t.Errorf("rotated %v n %v: force balance row %d", rotated, n, r)
					}
				}
			}
		}
	}
}

func TestFrameLocalGeometricStiffnessFixtureBoundsAndErrors(t *testing.T) {
	geometricReplay[float64](t)
	geometricReplay[float32](t)
	geometricProperties[float64](t)
	geometricProperties[float32](t)
}

func TestFrameGlobalGeometricStiffnessExtremeLengthsAndOverflow(t *testing.T) {
	for _, l := range []float32{1e-20, 1e20} {
		k, err := LocalGeometricStiffness(float32(1e-10), l)
		if err != nil || !isFinite(k[1][1]) || !isFinite(k[2][2]) {
			t.Fatalf("local l=%g: %v", l, err)
		}
		g, err := GlobalGeometricStiffness(float32(1e-10), [2]float32{0, 0}, [2]float32{l, 0})
		if err != nil || k != g {
			t.Errorf("l=%g: global differs from local: %v", l, err)
		}
	}
	_, err := LocalGeometricStiffness(float32(math.MaxFloat32), 0.01)
	if !errors.Is(err, ErrNoValue) {
		t.Errorf("overflow: %v", err)
	}
}
