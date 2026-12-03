package frame

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

func releaseReplay[T Float](t *testing.T) {
	replayCase(t, "released_local_stiffness", func(a []T) (T, error) {
		k, err := ReleasedLocalStiffness(a[1], a[2], a[3], a[4], Release(release(a[5])))
		return at2(k, a[0]), err
	}, [3]int{578, 2, 576})
	replayCase(t, "released_fixed_end", func(a []T) (T, error) {
		v, err := ReleasedFixedEnd(a[1], [6]T(a[3:9]), Release(release(a[2])))
		return at(v, a[0]), err
	}, [3]int{122, 2, 120})
}

func TestReleasedLocalStiffnessAndFixedEndReplays(t *testing.T) {
	releaseReplay[float64](t)
	releaseReplay[float32](t)
}

func tsvRun[T Float](function string, a []T) (T, error) {
	entry, a := intOf(a[0]), a[1:]
	switch function {
	case "spring_local_stiffness":
		k, err := SpringLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		return k[entry/6][entry%6], err
	case "spring_fixed_end":
		f, err := SpringFixedEnd(a[0], a[1], a[2], a[3], a[4], [6]T(a[5:11]))
		return f[entry], err
	case "timoshenko_local_stiffness":
		k, err := TimoshenkoLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		return k[entry/6][entry%6], err
	case "timoshenko_global_stiffness":
		k, err := TimoshenkoGlobalStiffness(a[0], a[1], a[2], a[3], a[4], [2]T{a[5], a[6]}, [2]T{a[7], a[8]})
		return k[entry/6][entry%6], err
	default:
		panic("unknown fixture function: " + function)
	}
}

// replayDataFile replays a file of tests/data against o with the bound k*(eps*scale+tiny)
// and returns the number of rows by function, and of the error rows under "error".
func replayDataFile[T Float](t *testing.T, name string, timo bool) map[string]int {
	text := must(os.ReadFile(filepath.Clean(filepath.Join("..", "tests", "data", name))))
	eps, tiny := float64(epsilon[T]()), 0.0
	if timo {
		tiny = float64(minPositive[T]())
	}
	counts := map[string]int{}
	for _, line := range strings.Split(string(text), "\n") {
		f := strings.Split(line, "\t")
		if line == "" || line[0] == '#' {
			continue
		}
		if len(f) != 7 {
			t.Fatalf("%s: malformed row %q", name, line)
		}
		var a []T
		for _, s := range strings.Fields(f[1]) {
			a = append(a, fromF64[T](num(s)))
		}
		got, err := tsvRun(f[0], a)
		if f[2] != "-" {
			counts["error"]++
			if invalidName(err) != f[2] {
				t.Errorf("%s: expected InvalidInput %s, got %v", line, f[2], err)
			}
			continue
		}
		counts[f[0]]++
		o, scale, k, x := num(f[3]), num(f[4]), num(f[5]), num(f[6])
		y, bound := float64(got), k*(eps*scale+tiny)
		if err != nil || !within(math.Abs(y-o), bound) || !within(math.Abs(y-x), bound+math.Abs(x-o)) || (!timo && !within(math.Abs(x-o), 1e-9*scale)) {
			t.Errorf("%s: got %e, %v", line, y, err)
		}
	}
	want := map[string]int{"spring_local_stiffness": 42, "spring_fixed_end": 12, "error": 6}
	if timo {
		want = map[string]int{"timoshenko_local_stiffness": 210, "timoshenko_global_stiffness": 630, "error": 14}
	}
	if !reflect.DeepEqual(counts, want) {
		t.Errorf("%s counts: %v, want %v", name, counts, want)
	}
	return counts
}

func TestSpringLocalStiffnessSpringFixedEndAndTimoshenkoLocalStiffnessGlobalStiffnessDataFileReplays(t *testing.T) {
	for _, name := range []string{"semi_rigid", "timoshenko"} {
		t.Logf("%s f64: %v", name, replayDataFile[float64](t, name+".tsv", name == "timoshenko"))
		t.Logf("%s f32: %v", name, replayDataFile[float32](t, name+"_f32.tsv", name == "timoshenko"))
	}
}

func TestTimoshenkoLocalStiffnessErrorsNameInputs(t *testing.T) {
	for n, name := range timoshenkoNames {
		a := [6]float64{1, 1, 1, 1, 1, 1}
		a[n] = 0
		if _, err := TimoshenkoLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5]); invalidName(err) != name {
			t.Errorf("%s: %v", name, err)
		}
	}
}

// releaseClose uses the same eight-ULP bound as the Rust release property tests.
func releaseClose(t *testing.T, got, want, scale float64) {
	t.Helper()
	bound := 8 * (math.Nextafter(scale, math.Inf(1)) - scale)
	if !within(math.Abs(got-want), bound) {
		t.Errorf("got %g, want %g (bound %g)", got, want, bound)
	}
}

func TestReleasedLocalStiffnessAndReleasedFixedEndNeitherPreservesBits(t *testing.T) {
	for _, a := range [][4]float64{{2e8, .004, 8e-5, 4}, {3e4, .09, 6.75e-4, 3}} {
		k := must(ReleasedLocalStiffness(a[0], a[1], a[2], a[3], ReleaseNeither))
		original := must(LocalStiffness(a[0], a[1], a[2], a[3]))
		for r := range k {
			for c := range k[r] {
				if math.Float64bits(k[r][c]) != math.Float64bits(original[r][c]) {
					t.Fatal("unreleased matrix changed bits")
				}
			}
		}
	}
	f := [6]float64{math.Copysign(0, -1), 2.5, -7, 3, -11, 13}
	out := must(ReleasedFixedEnd(3, f, ReleaseNeither))
	for n := range f {
		if math.Float64bits(out[n]) != math.Float64bits(f[n]) {
			t.Fatal("unreleased vector changed bits")
		}
	}
}

func TestReleasedLocalStiffnessRowsColumnsAndSymmetry(t *testing.T) {
	for _, release := range []Release{ReleaseStart, ReleaseEnd, ReleaseBoth} {
		for _, l := range []float64{.75, 3, 1e13} {
			k := must(ReleasedLocalStiffness(2e8, .004, 8e-5, l, release))
			for r := range k {
				for c := range k[r] {
					hinged := (release != ReleaseEnd && (r == 2 || c == 2)) || (release != ReleaseStart && (r == 5 || c == 5))
					if hinged && math.Float64bits(k[r][c]) != 0 {
						t.Fatal("released entry is not positive zero")
					}
					releaseClose(t, k[r][c], k[c][r], math.Max(math.Abs(k[r][c]), math.Abs(k[c][r])))
				}
			}
		}
	}
}

func TestReleasedLocalStiffnessStartBendingClosedForm(t *testing.T) {
	for _, a := range [][3]float64{{2e8, 8e-5, 4}, {3e4, 6.75e-4, 3}, {7, .25, .75}} {
		e, i, l := a[0], a[1], a[2]
		k := must(ReleasedLocalStiffness(e, .004, i, l, ReleaseStart))
		q := 3 * e * i / l / l / l
		expected := [4][4]float64{{1, 0, -1, l}, {}, {-1, 0, 1, -l}, {l, 0, -l, l * l}}
		for r, x := range [4]int{1, 2, 4, 5} {
			for c, y := range [4]int{1, 2, 4, 5} {
				want := q * expected[r][c]
				releaseClose(t, k[x][y], want, math.Abs(want))
			}
		}
	}
}

func TestReleasedFixedEndPreservesEquilibrium(t *testing.T) {
	for _, release := range []Release{ReleaseNeither, ReleaseStart, ReleaseEnd, ReleaseBoth} {
		for _, l := range []float64{.75, 3, 1e13} {
			for _, f := range [][6]float64{{7, -11, 13, -17, 19, -23}, {}, {1e-12, 2e-12, -3e-12, 4e-12, -5e-12, 6e-12}} {
				out := must(ReleasedFixedEnd(l, f, release))
				if (release == ReleaseStart || release == ReleaseBoth) && math.Float64bits(out[2]) != 0 {
					t.Fatal("start moment")
				}
				if (release == ReleaseEnd || release == ReleaseBoth) && math.Float64bits(out[5]) != 0 {
					t.Fatal("end moment")
				}
				scale := math.Max(math.Max(math.Abs(f[1]), math.Abs(f[4])), math.Max(math.Abs(out[1]), math.Abs(out[4])))
				releaseClose(t, out[1]+out[4], f[1]+f[4], scale)
				releaseClose(t, out[2]+out[5]+l*out[4], f[2]+f[5]+l*f[4], math.Max(math.Max(math.Abs(f[2]), math.Abs(f[5])), math.Abs(l*f[4])))
				for _, n := range []int{0, 3} {
					if math.Float64bits(out[n]) != math.Float64bits(f[n]) {
						t.Fatal("axial force changed")
					}
				}
			}
		}
	}
}

func TestReleasedLocalStiffnessAndReleasedFixedEndInvalidInputsAndOverflow(t *testing.T) {
	for n, name := range []string{"e", "a", "i", "l"} {
		a := [4]float64{1, 1, 1, 1}
		a[n] = []float64{0, math.NaN(), -1, 0}[n]
		_, err := ReleasedLocalStiffness(a[0], a[1], a[2], a[3], ReleaseBoth)
		if invalidName(err) != name {
			t.Errorf("want %s, got %v", name, err)
		}
	}
	f := [6]float64{math.NaN()}
	if _, err := ReleasedFixedEnd(0, f, ReleaseNeither); invalidName(err) != "l" {
		t.Fatal(err)
	}
	for n := range f {
		f = [6]float64{}
		f[n] = math.NaN()
		if _, err := ReleasedFixedEnd(1, f, ReleaseBoth); invalidName(err) != "fef" {
			t.Fatal(err)
		}
	}
	_, err := ReleasedLocalStiffness(1e300, 1e10, 1, 1, ReleaseNeither)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	f = [6]float64{math.MaxFloat64, math.MaxFloat64, math.MaxFloat64, math.MaxFloat64, math.MaxFloat64, math.MaxFloat64}
	if _, err = ReleasedFixedEnd(.25, f, ReleaseStart); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func TestSpringLocalStiffnessAndSpringFixedEndReferencesAndLimits(t *testing.T) {
	f := [6]float64{0, -6, -1, 0, -6, 1}
	if _, err := SpringFixedEnd(1, 1, 1, 0, 0, [6]float64{math.NaN()}); invalidName(err) != "fef" {
		t.Fatal(err)
	}
	for _, l := range []float64{.75, 1, 4} {
		c := 8 / l
		for _, a := range []struct {
			k1, k2  float64
			release Release
		}{{0, 0, ReleaseBoth}, {1e15 * c, 0, ReleaseEnd}, {math.MaxFloat64 / 2, 0, ReleaseEnd}, {1e15 * c, 1e15 * c, ReleaseNeither}} {
			k := must(SpringLocalStiffness(8, 2, 1, l, a.k1, a.k2))
			expected := must(ReleasedLocalStiffness(8, 2, 1, l, a.release))
			out := must(SpringFixedEnd(8, 1, l, a.k1, a.k2, f))
			target := must(ReleasedFixedEnd(l, f, a.release))
			rigid := must(LocalStiffness(8, 2, 1, l))
			scale := 0.0
			for _, row := range rigid {
				for _, v := range row {
					scale = math.Max(scale, math.Abs(v))
				}
			}
			tol := 1e-12
			if a.k1 == 0 {
				tol = 8 * float64(epsilon[float64]())
			}
			for r := range k {
				if !within(math.Abs(out[r]-target[r]), tol*12) {
					t.Errorf("spring fixed end: got %g, want %g", out[r], target[r])
				}
				for s := range k[r] {
					if !within(math.Abs(k[r][s]-expected[r][s]), tol*scale) {
						t.Errorf("spring stiffness [%d,%d]", r, s)
					}
					if math.Float64bits(k[r][s]) != math.Float64bits(k[s][r]) {
						t.Fatal("spring matrix not symmetric")
					}
				}
			}
		}
	}
}

func timoshenkoProperties[T Float](t *testing.T) {
	k := must(TimoshenkoLocalStiffness(T(200), T(80), T(2), T(1.5), T(3), T(4)))
	for r := range k {
		for s := range k[r] {
			if !within(float64(abs(k[r][s]-k[s][r])), 1e-4) {
				t.Fatal("Timoshenko symmetry")
			}
		}
	}
	rigid := must(TimoshenkoLocalStiffness(T(200), T(1e30), T(2), T(1.5), T(3), T(4)))
	eb := must(LocalStiffness(T(200), T(2), T(3), T(4)))
	for r := range rigid {
		for s := range rigid[r] {
			if !within(float64(abs(rigid[r][s]-eb[r][s])), 1e-10) {
				t.Fatal("Euler-Bernoulli limit")
			}
		}
	}
}

func TestTimoshenkoLocalStiffnessAndTimoshenkoGlobalStiffnessProperties(t *testing.T) {
	timoshenkoProperties[float64](t)
	timoshenkoProperties[float32](t)
	g := must(TimoshenkoGlobalStiffness(200, 80, 2, 1.5, 3, [2]float64{}, [2]float64{0, 4}))
	if !(g[0][0] > 0) {
		t.Fatal("global stiffness")
	}
}

func releaseErrorOrder[T Float](t *testing.T) {
	nan := T(math.NaN())
	for _, bad := range []T{0, -1, nan, T(math.Inf(1))} {
		for n, name := range []string{"e", "g", "a", "a_shear", "i", "l"} {
			a := [6]T{1, 1, 1, 1, 1, 1}
			a[n] = bad
			for j := n + 1; j < len(a); j++ {
				a[j] = nan
			}
			_, err := TimoshenkoLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
			if invalidName(err) != name {
				t.Errorf("local want %s, got %v", name, err)
			}
			if n < 5 {
				_, err = TimoshenkoGlobalStiffness(a[0], a[1], a[2], a[3], a[4], [2]T{nan, 0}, [2]T{})
				if invalidName(err) != name {
					t.Errorf("global want %s, got %v", name, err)
				}
			}
		}
	}
	for _, c := range []struct {
		name       string
		start, end [2]T
	}{
		{"start", [2]T{nan, 0}, [2]T{nan, 0}}, {"end", [2]T{}, [2]T{0, nan}}, {"end", [2]T{}, [2]T{}},
	} {
		_, err := TimoshenkoGlobalStiffness(T(1), T(1), T(1), T(1), T(1), c.start, c.end)
		if invalidName(err) != c.name {
			t.Errorf("want %s, got %v", c.name, err)
		}
	}
	for n, name := range []string{"e", "a", "i", "l", "k1", "k2"} {
		a := [6]T{1, 1, 1, 1, 1, 1}
		for j := n; j < len(a); j++ {
			a[j] = nan
		}
		_, err := SpringLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		if invalidName(err) != name {
			t.Errorf("spring stiffness want %s, got %v", name, err)
		}
	}
	for n, name := range []string{"e", "i", "l", "k1", "k2", "fef"} {
		a := [5]T{1, 1, 1, 1, 1}
		for j := n; j < len(a); j++ {
			a[j] = nan
		}
		_, err := SpringFixedEnd(a[0], a[1], a[2], a[3], a[4], [6]T{nan})
		if invalidName(err) != name {
			t.Errorf("spring forces want %s, got %v", name, err)
		}
	}
}

func TestSpringLocalStiffnessSpringFixedEndAndTimoshenkoLocalStiffnessErrorOrder(t *testing.T) {
	releaseErrorOrder[float64](t)
	releaseErrorOrder[float32](t)
}
