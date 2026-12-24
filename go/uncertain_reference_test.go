package frame

import (
	"bytes"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func referenceGradient(t *testing.T, name string, x []float64) [][]float64 {
	t.Helper()
	zero := make([]float64, len(x))
	grads := func(u []Uncertain, err error) [][]float64 {
		if err != nil {
			t.Fatalf("%s %v: %v", name, x, err)
		}
		g := make([][]float64, 0, len(u))
		for _, o := range u {
			g = append(g, o.Gradient)
		}
		return g
	}
	switch name {
	case "fef_uniform":
		u, err := FefUniformPropagate(x, zero, nil)
		return grads(u[:], err)
	case "fef_partial_uniform":
		u, err := FefPartialUniformPropagate(x, zero, nil)
		return grads(u[:], err)
	case "fef_point":
		u, err := FefPointPropagate(x, zero, nil)
		return grads(u[:], err)
	case "fef_couple":
		u, err := FefCouplePropagate(x, zero, nil)
		return grads(u[:], err)
	case "fef_linear":
		u, err := FefLinearPropagate(x, zero, nil)
		return grads(u[:], err)
	case "fef_axial_uniform":
		u, err := FefAxialUniformPropagate(x, zero, nil)
		return grads(u[:], err)
	case "fef_axial_point":
		u, err := FefAxialPointPropagate(x, zero, nil)
		return grads(u[:], err)
	case "frame_local_stiffness":
		k, err := LocalStiffnessPropagate(x, zero, nil)
		var flat []Uncertain
		for r := range k {
			flat = append(flat, k[r][:]...)
		}
		return grads(flat, err)
	}
	t.Fatalf("no function %s", name)
	return nil
}

// Given the reference table, when the Go gradients are replayed, then each derivative has
// relative error at most 1e-9 (an exact zero is zero within 1e-12).
func TestUncertainReferenceReplay(t *testing.T) {
	text, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		var x []float64
		for _, s := range strings.Split(f[1], ",") {
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			x = append(x, v)
		}
		o, err := strconv.Atoi(f[2])
		if err != nil {
			t.Fatal(err)
		}
		i, err := strconv.Atoi(f[3])
		if err != nil {
			t.Fatal(err)
		}
		want, err := strconv.ParseFloat(f[4], 64)
		if err != nil {
			t.Fatal(err)
		}
		got := referenceGradient(t, f[0], x)[o][i]
		ok := math.Abs(got) <= 1e-12
		if want != 0 {
			ok = math.Abs((got-want)/want) <= 1e-9
		}
		if !ok {
			t.Fatalf("%s %v out %d in %d: %v vs %v", f[0], x, o, i, got, want)
		}
		rows++
	}
	if rows <= 500 {
		t.Fatalf("only %d rows", rows)
	}
}

// Given the copy in go/testdata, when compared with tests/data, then the bytes are equal.
func TestUncertainReferenceCopyEqual(t *testing.T) {
	a, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	b, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("repository tests/data not present (module used alone)")
	}
	if !bytes.Equal(a, b) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

// Given exact inputs, when the new U forms run, then the values have the bits of the plain call.
func TestUncertainMoreValueBits(t *testing.T) {
	k, err := LocalStiffnessU(Exact(200), Exact(0.01), Exact(0.0002), Exact(4))
	if err != nil {
		t.Fatal(err)
	}
	p := must(LocalStiffness(200.0, 0.01, 0.0002, 4.0))
	for r := range p {
		for c := range p[r] {
			if math.Float64bits(k[r][c].Value) != math.Float64bits(p[r][c]) || k[r][c].StdDev != 0 {
				t.Fatalf("entry %d %d", r, c)
			}
		}
	}
	lin, err := FefLinearU(Exact(2), Exact(6), Exact(1), Exact(3), Exact(5))
	pl := must(FefLinear(2.0, 6.0, 1.0, 3.0, 5.0))
	au := must(FefAxialUniformU(Exact(-4), Exact(5)))
	pa := must(FefAxialUniform(-4.0, 5.0))
	ap := must(FefAxialPointU(Exact(10), Exact(1.5), Exact(5)))
	pp := must(FefAxialPoint(10.0, 1.5, 5.0))
	if err != nil {
		t.Fatal(err)
	}
	for n := range pl {
		if math.Float64bits(lin[n].Value) != math.Float64bits(pl[n]) ||
			math.Float64bits(au[n].Value) != math.Float64bits(pa[n]) ||
			math.Float64bits(ap[n].Value) != math.Float64bits(pp[n]) {
			t.Fatalf("bits differ at %d", n)
		}
	}
}

// Given a nominal value outside the range, when run, then the plain error comes back.
func TestUncertainMorePlainErrors(t *testing.T) {
	_, err := LocalStiffnessU(Exact(200), Exact(0.01), Exact(0.0002), Exact(-4))
	_, plain := LocalStiffness(200.0, 0.01, 0.0002, -4.0)
	if err == nil || plain == nil || err.Error() != plain.Error() {
		t.Fatalf("%v vs %v", err, plain)
	}
	u, err := LocalStiffnessU(Exact(200), Exact(0.01), Exact(0.0002), Measured{0.1, 0.06})
	if err != nil || u[0][0].Warning != "near_limit: l" {
		t.Fatalf("%v %q", err, u[0][0].Warning)
	}
}
