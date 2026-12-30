package frame

import (
	"math"
	"strings"
	"testing"
)

type extraCase struct {
	name   string
	names  []string
	x      []float64
	plain  func(x []float64) ([]float64, error)
	run    func(x, s []float64, c [][]float64) ([]Uncertain, error)
	limits []int // inputs that have a lower bound at 0 (near_limit applies)
	noFD   bool  // the plain call rejects a changed input (inclined_rotation)
}

func flat6(f func() ([6][6]float64, error)) ([]float64, error) {
	k, err := f()
	return flatMatrix6(&k), err
}

func flatU6(g func() ([6][6]Uncertain, error)) ([]Uncertain, error) {
	k, err := g()
	var f []Uncertain
	for r := range k {
		f = append(f, k[r][:]...)
	}
	return f, err
}

func extraCasesA() []extraCase {
	return []extraCase{
		{
			name: "fef_thermal", names: []string{"e", "a", "i", "alpha", "dt", "dt_grad", "depth"},
			x: []float64{200, 0.01, 0.0002, 1.2e-5, 30, 10, 0.3}, limits: []int{0},
			plain: func(x []float64) ([]float64, error) {
				o, err := FefThermal(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
				return o[:], err
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				o, err := FefThermalPropagate(x, s, c)
				return o[:], err
			},
		},
		{
			name: "frame_local_geometric_stiffness", names: []string{"n", "l"}, x: []float64{-50, 4}, limits: []int{1},
			plain: func(x []float64) ([]float64, error) {
				return flat6(func() ([6][6]float64, error) { return LocalGeometricStiffness(x[0], x[1]) })
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				return flatU6(func() ([6][6]Uncertain, error) { return LocalGeometricStiffnessPropagate(x, s, c) })
			},
		},
		{
			name: "inclined_rotation", names: []string{"cos", "sin"}, x: []float64{0.6, 0.8}, noFD: true,
			plain: func(x []float64) ([]float64, error) {
				r, err := InclinedRotation(x[0], x[1])
				var f []float64
				for i := range r {
					f = append(f, r[i][:]...)
				}
				return f, err
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				r, err := InclinedRotationPropagate(x, s, c)
				var f []Uncertain
				for i := range r {
					f = append(f, r[i][:]...)
				}
				return f, err
			},
		},
	}
}

func extraCases() []extraCase {
	cs := make([]extraCase, 0, 11)
	cs = append(cs, extraCasesA()...)
	cs = append(cs, []extraCase{
		{
			name: "timoshenko_local_stiffness", names: timoshenkoNames, x: []float64{200, 80, 0.01, 0.005, 0.0002, 4},
			limits: []int{0, 1, 2, 3, 4, 5},
			plain: func(x []float64) ([]float64, error) {
				return flat6(func() ([6][6]float64, error) { return TimoshenkoLocalStiffness(x[0], x[1], x[2], x[3], x[4], x[5]) })
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				return flatU6(func() ([6][6]Uncertain, error) { return TimoshenkoLocalStiffnessPropagate(x, s, c) })
			},
		},
		{
			name: "spring_local_stiffness", names: []string{"e", "a", "i", "l", "k1", "k2"},
			x: []float64{200, 0.01, 0.0002, 4, 1000, 2000}, limits: []int{0, 1, 2, 3},
			plain: func(x []float64) ([]float64, error) {
				return flat6(func() ([6][6]float64, error) { return SpringLocalStiffness(x[0], x[1], x[2], x[3], x[4], x[5]) })
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				return flatU6(func() ([6][6]Uncertain, error) { return SpringLocalStiffnessPropagate(x, s, c) })
			},
		},
		{
			name: "frame3d_local_stiffness", names: []string{"e", "g", "area", "iy", "iz", "j", "l"},
			x: []float64{200, 80, 0.01, 0.0002, 0.0003, 0.0001, 4}, limits: []int{0, 1, 2, 3, 4, 5, 6},
			plain: func(x []float64) ([]float64, error) {
				k, err := LocalStiffness3(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
				var f []float64
				for r := range k {
					f = append(f, k[r][:]...)
				}
				return f, err
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				k, err := LocalStiffness3Propagate(x, s, c)
				var f []Uncertain
				for r := range k {
					f = append(f, k[r][:]...)
				}
				return f, err
			},
		},
		{
			name: "frame3d_amplify_p_delta_af", names: []string{"first_order", "p", "p_cr"}, x: []float64{2, 10, 100},
			plain: func(x []float64) ([]float64, error) {
				v, err := AmplifyPDeltaAF3(x[0], x[1], x[2])
				return []float64{v}, err
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				v, err := AmplifyPDeltaAF3Propagate(x, s, c)
				return []Uncertain{v}, err
			},
		},
	}...)
	for _, rel := range []Release{ReleaseNeither, ReleaseStart, ReleaseEnd, ReleaseBoth} {
		cs = append(cs, extraCase{
			name: "released_local_stiffness/" + rel.String(), names: []string{"e", "a", "i", "l"},
			x: []float64{200, 0.01, 0.0002, 4}, limits: []int{0, 1, 2, 3},
			plain: func(x []float64) ([]float64, error) {
				return flat6(func() ([6][6]float64, error) { return ReleasedLocalStiffness(x[0], x[1], x[2], x[3], rel) })
			},
			run: func(x, s []float64, c [][]float64) ([]Uncertain, error) {
				return flatU6(func() ([6][6]Uncertain, error) { return ReleasedLocalStiffnessPropagate(x, s, c, rel) })
			},
		})
	}
	return cs
}

func scaled(x []float64, f float64) []float64 {
	s := make([]float64, len(x))
	for i, v := range x {
		s[i] = math.Abs(v) * f
	}
	return s
}

// Given exact inputs, when each new U form runs, then each value has the bits of the plain call
// and each std_dev is 0.
func TestUncertainExtraValueBits(t *testing.T) {
	for _, c := range extraCases() {
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		got, err := c.run(c.x, make([]float64, len(c.x)), nil)
		if err != nil || len(got) != len(want) {
			t.Fatal(c.name, err, len(got))
		}
		for k := range want {
			if math.Float64bits(got[k].Value) != math.Float64bits(want[k]) || got[k].StdDev != 0 {
				t.Fatalf("%s output %d: %v vs %v", c.name, k, got[k].Value, want[k])
			}
		}
	}
}

// Given the plain function, when its derivatives are taken by central differences, then the
// gradient of each new form agrees.
func TestUncertainExtraGradientMatchesDifference(t *testing.T) {
	for _, c := range extraCases() {
		if c.noFD {
			continue
		}
		got, err := c.run(c.x, make([]float64, len(c.x)), nil)
		if err != nil {
			t.Fatal(c.name, err)
		}
		top := 0.0
		for _, g := range got {
			top = math.Max(top, math.Abs(g.Value))
		}
		for i := range c.x {
			h := 1e-6 * math.Abs(c.x[i])
			up, lo := append([]float64(nil), c.x...), append([]float64(nil), c.x...)
			up[i] += h
			lo[i] -= h
			a, errA := c.plain(up)
			b, errB := c.plain(lo)
			if errA != nil || errB != nil {
				t.Fatal(c.name, errA, errB)
			}
			for k := range got {
				fd := (a[k] - b[k]) / (2 * h)
				g := got[k].Gradient[i]
				tol := 1e-5*(math.Abs(g)+math.Abs(fd)) + 1e-9*top/math.Abs(c.x[i])
				if math.Abs(g-fd) > tol {
					t.Fatalf("%s output %d input %s: %v vs %v", c.name, k, c.names[i], g, fd)
				}
			}
		}
	}
}

// Given correlated inputs, when each new form runs, then the variance is g^T C g of its
// full gradient, and a correlation of 1 between two inputs differs from no correlation.
func TestUncertainExtraCorrelation(t *testing.T) {
	for _, c := range extraCases() {
		n := len(c.x)
		s := scaled(c.x, 0.01)
		free, err := c.run(c.x, s, nil)
		if err != nil {
			t.Fatal(c.name, err)
		}
		differs := false
		for j := 1; j < n; j++ {
			corr := make([][]float64, n)
			for i := range corr {
				corr[i] = make([]float64, n)
				corr[i][i] = 1
			}
			corr[0][j], corr[j][0] = 0.5, 0.5
			got, err := c.run(c.x, s, corr)
			if err != nil {
				t.Fatal(c.name, err)
			}
			for k, o := range got {
				v := 0.0
				for i := 0; i < n; i++ {
					for l := 0; l < n; l++ {
						v += o.Gradient[i] * o.Gradient[l] * s[i] * s[l] * corr[i][l]
					}
				}
				want := math.Sqrt(math.Max(v, 0))
				if math.Abs(o.StdDev-want) > 1e-12*(1+want) {
					t.Fatalf("%s output %d: %v vs %v", c.name, k, o.StdDev, want)
				}
				if math.Abs(o.StdDev-free[k].StdDev) > 1e-9*(1+want) {
					differs = true
				}
			}
		}
		if !differs && c.name != "inclined_rotation" { // each entry depends on one input only
			t.Fatalf("%s: correlation had no effect", c.name)
		}
	}
}

// Given an input whose two-sigma range leaves its limit, when run, then the warning is
// near_limit with its name; the amplify form does the same for p near p_cr.
func TestUncertainExtraNearLimit(t *testing.T) {
	for _, c := range extraCases() {
		for _, i := range c.limits {
			s := make([]float64, len(c.x))
			s[i] = 0.6 * math.Abs(c.x[i])
			got, err := c.run(c.x, s, nil)
			if err != nil {
				t.Fatal(c.name, err)
			}
			want := "near_limit: " + c.names[i]
			if got[0].Warning != want {
				t.Fatalf("%s: %q vs %q", c.name, got[0].Warning, want)
			}
		}
	}
	u, err := AmplifyPDeltaAF3U(Exact(2), Measured{90, 6}, Exact(100))
	if err != nil || u.Warning != "near_limit: p" {
		t.Fatalf("%v %q", err, u.Warning)
	}
	u, err = AmplifyPDeltaAF3U(Exact(2), Exact(90), Measured{100, 8})
	if err != nil || u.Warning != "near_limit: p_cr" {
		t.Fatalf("%v %q", err, u.Warning)
	}
}

// Given a nominal value outside the range, when run, then the plain error comes back; a bad
// std_dev and a wrong input count are errors too. The seam rule: no new function has a
// seam (docs/uncertainty-scope.md), so the four releases of the released form are the cases.
func TestUncertainExtraErrors(t *testing.T) {
	_, err := TimoshenkoLocalStiffnessU(Exact(200), Exact(80), Exact(0.01), Exact(0), Exact(0.0002), Exact(4))
	_, plain := TimoshenkoLocalStiffness(200.0, 80, 0.01, 0, 0.0002, 4)
	if err == nil || plain == nil || err.Error() != plain.Error() {
		t.Fatalf("%v vs %v", err, plain)
	}
	_, err = AmplifyPDeltaAF3U(Exact(2), Exact(100), Exact(100))
	_, plain = AmplifyPDeltaAF3(2.0, 100, 100)
	if err == nil || plain == nil || err.Error() != plain.Error() {
		t.Fatalf("%v vs %v", err, plain)
	}
	_, err = InclinedRotationU(Exact(0.6), Exact(0.7))
	if err == nil {
		t.Fatal("inclined rotation accepted cos^2+sin^2 != 1")
	}
	_, err = FefThermalU(Exact(200), Exact(0.01), Exact(0.0002), Exact(1e-5), Exact(1), Exact(1), Measured{0.3, math.NaN()})
	if !asBadStd(err) {
		t.Fatalf("%v", err)
	}
	_, err = SpringLocalStiffnessPropagate([]float64{1}, []float64{0}, nil)
	if err == nil || !strings.Contains(err.Error(), "one value") {
		t.Fatalf("%v", err)
	}
	if _, err = LocalStiffness3U(Exact(1), Exact(1), Exact(1), Exact(1), Exact(1), Exact(1), Exact(-1)); err == nil {
		t.Fatal("negative length accepted")
	}
}
