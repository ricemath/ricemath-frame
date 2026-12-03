package frame

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func stiffnessRow[T Float](a []T) (T, error) {
	k, err := ReleasedLocalStiffness(a[1], a[2], a[3], a[4], Release(release(a[5])))
	return at2(k, a[0]), err
}

func fixedEndRow[T Float](a []T) (T, error) {
	v, err := ReleasedFixedEnd(a[1], [6]T{a[3], a[4], a[5], a[6], a[7], a[8]}, Release(release(a[2])))
	return at(v, a[0]), err
}

func releaseReplay[T Float](t *testing.T) {
	t.Helper()
	replayCase(t, "released_local_stiffness", stiffnessRow[T], [3]int{578, 2, 576})
	replayCase(t, "released_fixed_end", fixedEndRow[T], [3]int{122, 2, 120})
}

func TestReleasedLocalStiffnessAndFixedEndReplaysF64(t *testing.T) { releaseReplay[float64](t) }

func TestReleasedLocalStiffnessAndFixedEndReplaysF32(t *testing.T) { releaseReplay[float32](t) }

// nearUlp checks |actual - expected| <= 8 ulp of scale.
func nearUlp(t *testing.T, actual, expected, scale float64) {
	t.Helper()
	if math.Abs(actual-expected) > 8*ulp(scale) {
		t.Errorf("%g != %g", actual, expected)
	}
}

func TestReleasedLocalStiffnessNeitherPreservesBits(t *testing.T) {
	for _, c := range [][4]float64{{2e8, 0.004, 8e-5, 4}, {3e4, 0.09, 6.75e-4, 3}} {
		k := must(ReleasedLocalStiffness(c[0], c[1], c[2], c[3], ReleaseNeither))
		original := must(LocalStiffness(c[0], c[1], c[2], c[3]))
		for r := range k {
			for s := range k[r] {
				if math.Float64bits(k[r][s]) != math.Float64bits(original[r][s]) {
					t.Errorf("entry %d %d", r, s)
				}
			}
		}
	}
	f := [6]float64{math.Copysign(0, -1), 2.5, -7, 3, -11, 13}
	out := must(ReleasedFixedEnd(3.0, f, ReleaseNeither))
	for n := range f {
		if math.Float64bits(out[n]) != math.Float64bits(f[n]) {
			t.Errorf("fixed end entry %d", n)
		}
	}
}

func TestReleasedLocalStiffnessRowsColumnsAndSymmetry(t *testing.T) {
	for _, c := range []struct {
		rel     Release
		indices []int
	}{{ReleaseStart, []int{2}}, {ReleaseEnd, []int{5}}, {ReleaseBoth, []int{2, 5}}} {
		for _, l := range []float64{0.75, 3, 1e13} {
			k := must(ReleasedLocalStiffness(2e8, 0.004, 8e-5, l, c.rel))
			for r := 0; r < 6; r++ {
				for s := 0; s < 6; s++ {
					zeroed := false
					for _, n := range c.indices {
						zeroed = zeroed || n == r || n == s
					}
					if zeroed && math.Float64bits(k[r][s]) != 0 {
						t.Errorf("%v l %g: entry %d %d is %g", c.rel, l, r, s, k[r][s])
					}
					nearUlp(t, k[r][s], k[s][r], math.Max(math.Abs(k[r][s]), math.Abs(k[s][r])))
				}
			}
		}
	}
}

func TestReleasedLocalStiffnessStartBendingMatchesClosedForm(t *testing.T) {
	for _, c := range [][3]float64{{2e8, 8e-5, 4}, {3e4, 6.75e-4, 3}, {7, 0.25, 0.75}} {
		e, i, l := c[0], c[1], c[2]
		k := must(ReleasedLocalStiffness(e, 0.004, i, l, ReleaseStart))
		q := 3 * e * i / l / l / l
		expected := [4][4]float64{{1, 0, -1, l}, {}, {-1, 0, 1, -l}, {l, 0, -l, l * l}}
		for x, r := range []int{1, 2, 4, 5} {
			for y, s := range []int{1, 2, 4, 5} {
				nearUlp(t, k[r][s], q*expected[x][y], math.Abs(q*expected[x][y]))
			}
		}
	}
}

func TestReleasedFixedEndPreservesEquilibrium(t *testing.T) {
	m, a := math.Max, math.Abs
	for _, rel := range []Release{ReleaseNeither, ReleaseStart, ReleaseEnd, ReleaseBoth} {
		for _, l := range []float64{0.75, 3, 1e13} {
			for _, f := range [][6]float64{{7, -11, 13, -17, 19, -23}, {}, {1e-12, 2e-12, -3e-12, 4e-12, -5e-12, 6e-12}} {
				out := must(ReleasedFixedEnd(l, f, rel))
				if (rel == ReleaseStart || rel == ReleaseBoth) && math.Float64bits(out[2]) != 0 {
					t.Errorf("%v: out[2] %g", rel, out[2])
				}
				if (rel == ReleaseEnd || rel == ReleaseBoth) && math.Float64bits(out[5]) != 0 {
					t.Errorf("%v: out[5] %g", rel, out[5])
				}
				nearUlp(t, out[1]+out[4], f[1]+f[4], m(m(a(f[1]), a(f[4])), m(a(out[1]), a(out[4]))))
				nearUlp(t, out[2]+out[5]+l*out[4], f[2]+f[5]+l*f[4], m(m(a(f[2]), a(f[5])), a(l*f[4])))
				if out[0] != f[0] || out[3] != f[3] {
					t.Errorf("%v: axial entries %v", rel, out)
				}
			}
		}
	}
}

func TestReleasedLocalStiffnessInvalidInputsAndOverflow(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		args [4]float64
		name string
	}{{[4]float64{0, 1, 1, 1}, "e"}, {[4]float64{1, nan, 1, 1}, "a"}, {[4]float64{1, 1, -1, 1}, "i"}, {[4]float64{1, 1, 1, 0}, "l"}} {
		_, err := ReleasedLocalStiffness(c.args[0], c.args[1], c.args[2], c.args[3], ReleaseBoth)
		if invalidName(err) != c.name {
			t.Errorf("%v: %v", c.args, err)
		}
	}
	_, err := ReleasedFixedEnd(0.0, [6]float64{nan, nan, nan, nan, nan, nan}, ReleaseNeither)
	if invalidName(err) != "l" {
		t.Errorf("l before fef: %v", err)
	}
	for j := 0; j < 6; j++ {
		var f [6]float64
		f[j] = nan
		if _, err := ReleasedFixedEnd(1.0, f, ReleaseBoth); invalidName(err) != "fef" {
			t.Errorf("fef %d: %v", j, err)
		}
	}
	_, e1 := ReleasedLocalStiffness(1e300, 1e10, 1, 1, ReleaseNeither)
	big := math.MaxFloat64
	_, e2 := ReleasedFixedEnd(0.25, [6]float64{big, big, big, big, big, big}, ReleaseStart)
	if !errors.Is(e1, ErrNoValue) || !errors.Is(e2, ErrNoValue) {
		t.Errorf("overflow: %v, %v", e1, e2)
	}
}

// replayDataFile replays a data file of tests/data (columns: function, entry then arguments
// separated by spaces, error, o, scale, k, x). The semi-rigid rows (timo false) are checked
// against o with the bound k*eps*scale and against x within 1e-9*scale; the Timoshenko rows
// against o with k*(eps*scale+tiny) and against the float route x. It returns the number of
// rows of each function, and of the error rows under "error".
func replayDataFile[T Float](t *testing.T, name string, timo bool, run func(string, []T) (T, error)) map[string]int {
	t.Helper()
	text, err := os.ReadFile(filepath.Join("..", "tests", "data", name))
	if err != nil {
		t.Fatal(err)
	}
	eps, tiny := float64(epsilon[T]()), 0.0
	if timo {
		tiny = float64(minPositive[T]())
	}
	counts := map[string]int{}
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 7 {
			t.Fatalf("%s: %d columns in %q", name, len(f), line)
		}
		var a []T
		for _, s := range strings.Fields(f[1]) {
			a = append(a, fromF64[T](num(s)))
		}
		got, err := run(f[0], a)
		if f[2] != "-" {
			if invalidName(err) != f[2] {
				t.Errorf("%s: expected InvalidInput %s, got %v, %v", line, f[2], got, err)
			}
			counts["error"]++
			continue
		}
		counts[f[0]]++
		o, scale, k, x := num(f[3]), num(f[4]), num(f[5]), num(f[6])
		y, bound := float64(got), k*(eps*scale+tiny)
		switch {
		case err != nil:
			t.Errorf("%s: got the error %v", line, err)
		case !within(math.Abs(y-o), bound):
			t.Errorf("%s: got %e", line, y)
		case timo && !within(math.Abs(y-x), bound+math.Abs(x-o)):
			t.Errorf("%s: X route differs, got %e, expected %e", line, y, x)
		case !timo && !within(math.Abs(x-o), 1e-9*scale):
			t.Errorf("%s: x column differs from o", line)
		}
	}
	return counts
}

func springRun[T Float](function string, a []T) (T, error) {
	entry, a := intOf(a[0]), a[1:]
	switch function {
	case "spring_local_stiffness":
		k, err := SpringLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		return k[entry/6][entry%6], err
	case "spring_fixed_end":
		f, err := SpringFixedEnd(a[0], a[1], a[2], a[3], a[4], [6]T(a[5:11]))
		return f[entry], err
	}
	panic("unknown function " + function)
}

func timoshenkoRun[T Float](function string, a []T) (T, error) {
	entry, a := intOf(a[0]), a[1:]
	switch function {
	case "timoshenko_local_stiffness":
		k, err := TimoshenkoLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		return k[entry/6][entry%6], err
	case "timoshenko_global_stiffness":
		k, err := TimoshenkoGlobalStiffness(a[0], a[1], a[2], a[3], a[4], [2]T{a[5], a[6]}, [2]T{a[7], a[8]})
		return k[entry/6][entry%6], err
	}
	panic("unknown function " + function)
}

func TestSpringLocalStiffnessAndFixedEndReferencesReplay(t *testing.T) {
	for _, name := range []string{"semi_rigid.tsv", "semi_rigid_f32.tsv"} {
		var counts map[string]int
		if strings.Contains(name, "f32") {
			counts = replayDataFile(t, name, false, springRun[float32])
		} else {
			counts = replayDataFile(t, name, false, springRun[float64])
		}
		t.Logf("%s: %v", name, counts)
		if counts["spring_local_stiffness"] != 42 || counts["spring_fixed_end"] != 12 || counts["error"] != 6 {
			t.Errorf("%s: counts %v", name, counts)
		}
	}
}

func TestTimoshenkoLocalStiffnessAndGlobalStiffnessGeneratedRows(t *testing.T) {
	for _, name := range []string{"timoshenko.tsv", "timoshenko_f32.tsv"} {
		var counts map[string]int
		if strings.Contains(name, "f32") {
			counts = replayDataFile(t, name, true, timoshenkoRun[float32])
		} else {
			counts = replayDataFile(t, name, true, timoshenkoRun[float64])
		}
		t.Logf("%s: %v", name, counts)
		total := counts["error"] + counts["timoshenko_local_stiffness"] + counts["timoshenko_global_stiffness"]
		if counts["timoshenko_local_stiffness"] == 0 || counts["timoshenko_global_stiffness"] == 0 || total != 854 {
			t.Errorf("%s: counts %v", name, counts)
		}
	}
}

func timoshenkoChecks[T Float](t *testing.T) {
	t.Helper()
	k := must(TimoshenkoLocalStiffness[T](200, 80, 2, 1.5, 3, 4))
	for r := range k {
		for s := range k[r] {
			if math.Abs(float64(k[r][s]-k[s][r])) >= 1e-4 {
				t.Errorf("asymmetric entry %d %d", r, s)
			}
		}
	}
}

func TestTimoshenkoLocalStiffnessF64AndF32Properties(t *testing.T) {
	timoshenkoChecks[float64](t)
	timoshenkoChecks[float32](t)
	rigid := must(TimoshenkoLocalStiffness(200.0, 1e30, 2, 1.5, 3, 4))
	eb := must(LocalStiffness(200.0, 2, 3, 4))
	for r := range rigid {
		for s := range rigid[r] {
			if math.Abs(rigid[r][s]-eb[r][s]) >= 1e-10 {
				t.Errorf("rigid shear entry %d %d: %g vs %g", r, s, rigid[r][s], eb[r][s])
			}
		}
	}
	g := must(TimoshenkoGlobalStiffness(200.0, 80, 2, 1.5, 3, [2]float64{0, 0}, [2]float64{0, 4}))
	if !(g[0][0] > 0) {
		t.Errorf("g[0][0] = %g", g[0][0])
	}
}

func TestTimoshenkoLocalStiffnessErrorsNameInputs(t *testing.T) {
	names := [6]string{"e", "g", "a", "a_shear", "i", "l"}
	for n, name := range names {
		a := [6]float64{1, 1, 1, 1, 1, 1}
		a[n] = 0
		_, err := TimoshenkoLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		if invalidName(err) != name {
			t.Errorf("local %s: %v", name, err)
		}
		if n < 5 {
			_, err = TimoshenkoGlobalStiffness(a[0], a[1], a[2], a[3], a[4], [2]float64{0, 0}, [2]float64{1, 0})
			if invalidName(err) != name {
				t.Errorf("global %s: %v", name, err)
			}
		}
	}
	_, err := TimoshenkoGlobalStiffness(1.0, 1, 1, 1, 1, [2]float64{2, 3}, [2]float64{2, 3})
	if invalidName(err) != "end" {
		t.Errorf("global end: %v", err)
	}
}

func TestSpringLocalStiffnessAndFixedEndLimits(t *testing.T) {
	_, err := SpringFixedEnd(1.0, 1, 1, 0, 0, [6]float64{math.NaN(), math.NaN(), math.NaN(), math.NaN(), math.NaN(), math.NaN()})
	if invalidName(err) != "fef" {
		t.Errorf("fef: %v", err)
	}
	for k, name := range map[float64]string{-1: "k1", math.NaN(): "k1", math.Inf(1): "k1"} {
		if _, err := SpringLocalStiffness(8.0, 2, 1, 1, k, 0); invalidName(err) != name {
			t.Errorf("k1 %g: %v", k, err)
		}
	}
	if _, err := SpringLocalStiffness(8.0, 2, 1, 1, 0, -1); invalidName(err) != "k2" {
		t.Errorf("k2: %v", err)
	}
	f := [6]float64{0, -6, -1, 0, -6, 1}
	for _, l := range []float64{0.75, 1, 4} {
		c := 8 / l
		for _, tc := range []struct {
			k1, k2 float64
			rel    Release
		}{{0, 0, ReleaseBoth}, {1e15 * c, 0, ReleaseEnd}, {math.MaxFloat64 / 2, 0, ReleaseEnd}, {1e15 * c, 1e15 * c, ReleaseNeither}} {
			k := must(SpringLocalStiffness(8.0, 2, 1, l, tc.k1, tc.k2))
			expected := must(ReleasedLocalStiffness(8.0, 2, 1, l, tc.rel))
			out := must(SpringFixedEnd(8.0, 1, l, tc.k1, tc.k2, f))
			target := must(ReleasedFixedEnd(l, f, tc.rel))
			rigid := must(LocalStiffness(8.0, 2, 1, l))
			scale, tol := 0.0, 1e-12
			for _, row := range rigid {
				for _, v := range row {
					scale = math.Max(scale, math.Abs(v))
				}
			}
			if tc.k1 == 0 {
				tol = 8 * epsilon[float64]()
			}
			for r := 0; r < 6; r++ {
				if math.Abs(out[r]-target[r]) > tol*12 {
					t.Errorf("l %g k1 %g: fixed end %d: %g vs %g", l, tc.k1, r, out[r], target[r])
				}
				for s := 0; s < 6; s++ {
					if math.Abs(k[r][s]-expected[r][s]) > tol*scale {
						t.Errorf("l %g k1 %g: entry %d %d: %g vs %g", l, tc.k1, r, s, k[r][s], expected[r][s])
					}
					if math.Float64bits(k[r][s]) != math.Float64bits(k[s][r]) {
						t.Errorf("l %g k1 %g: asymmetric %d %d", l, tc.k1, r, s)
					}
				}
			}
		}
	}
}
