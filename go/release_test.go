package frame

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func releaseReplay[T Float](t *testing.T) {
	t.Helper()
	replayCase(t, "released_local_stiffness", func(a []T) (T, error) {
		k, err := ReleasedLocalStiffness(a[1], a[2], a[3], a[4], Release(release(a[5])))
		return at2(k, a[0]), err
	}, [3]int{578, 2, 576})
	replayCase(t, "released_fixed_end", func(a []T) (T, error) {
		v, err := ReleasedFixedEnd(a[1], [6]T(a[3:9]), Release(release(a[2])))
		return at(v, a[0]), err
	}, [3]int{122, 2, 120})
}

func TestReleasedLocalStiffnessAndFixedEndReplaysF64(t *testing.T) { releaseReplay[float64](t) }

func TestReleasedLocalStiffnessAndFixedEndReplaysF32(t *testing.T) { releaseReplay[float32](t) }

func TestReleasedFixedEndNeitherPreservesBits(t *testing.T) {
	f := [6]float64{math.Copysign(0, -1), 2.5, -7, 3, -11, 13}
	out := must(ReleasedFixedEnd(3.0, f, ReleaseNeither))
	k := must(ReleasedLocalStiffness(2e8, 0.004, 8e-5, 4, ReleaseNeither))
	if k != must(LocalStiffness(2e8, 0.004, 8e-5, 4)) {
		t.Error("stiffness differs")
	}
	for n := range f {
		if math.Float64bits(out[n]) != math.Float64bits(f[n]) {
			t.Errorf("fixed end entry %d", n)
		}
	}
}

// tsvRun maps the entry and the arguments of a data row to the entry of the result.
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
	}
	k, err := TimoshenkoGlobalStiffness(a[0], a[1], a[2], a[3], a[4], [2]T{a[5], a[6]}, [2]T{a[7], a[8]})
	return k[entry/6][entry%6], err
}

// replayDataFile replays a file of tests/data (function, entry and arguments, error, o,
// scale, k, x) against o with the bound k*(eps*scale+tiny) (tiny for the Timoshenko file only).
// It returns the number of rows by function, and of the error rows under "error".
func replayDataFile[T Float](t *testing.T, name string, timo bool) map[string]int {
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
		f := strings.Split(line, "\t")
		if line == "" || line[0] == '#' || len(f) != 7 {
			continue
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
		if err != nil || math.Abs(y-o) > bound || (timo && math.Abs(y-x) > bound+math.Abs(x-o)) {
			t.Errorf("%s: got %e, %v", line, y, err)
		}
	}
	return counts
}

func TestSpringAndTimoshenkoDataFileReplays(t *testing.T) {
	for _, c := range []struct {
		name string
		timo bool
		run  func(*testing.T, string, bool) map[string]int
	}{
		{"semi_rigid.tsv", false, replayDataFile[float64]}, {"semi_rigid_f32.tsv", false, replayDataFile[float32]},
		{"timoshenko.tsv", true, replayDataFile[float64]}, {"timoshenko_f32.tsv", true, replayDataFile[float32]},
	} {
		counts := c.run(t, c.name, c.timo)
		t.Logf("%s: %v", c.name, counts)
		if len(counts) < 2 {
			t.Errorf("%s: counts %v", c.name, counts)
		}
	}
}

func TestTimoshenkoAndSpringErrorsNameInputs(t *testing.T) {
	for n, name := range timoshenkoNames {
		a := [6]float64{1, 1, 1, 1, 1, 1}
		a[n] = 0
		_, err := TimoshenkoLocalStiffness(a[0], a[1], a[2], a[3], a[4], a[5])
		_, errGlobal := TimoshenkoGlobalStiffness(a[0], a[1], a[2], a[3], a[4], [2]float64{}, [2]float64{1, 0})
		if invalidName(err) != name || (n < 5 && invalidName(errGlobal) != name) {
			t.Errorf("%s: %v, %v", name, err, errGlobal)
		}
	}
	_, err := SpringLocalStiffness(8.0, 2, 1, 1, 0, -1)
	if invalidName(err) != "k2" {
		t.Errorf("k2: %v", err)
	}
}
