package frame

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given exact inputs, when the U form runs, then the value has the bits of the plain result
// and std_dev is 0.
func TestUncertainValueBitsAndExact(t *testing.T) {
	u, err := FefPartialUniformU(Exact(-10), Exact(0.5), Exact(2), Exact(4))
	if err != nil {
		t.Fatal(err)
	}
	plain := must(FefPartialUniform(-10.0, 0.5, 2.0, 4.0))
	for k := range plain {
		if math.Float64bits(u[k].Value) != math.Float64bits(plain[k]) || u[k].StdDev != 0 {
			t.Fatalf("output %d: %v vs %v", k, u[k], plain[k])
		}
	}
	p := must(FefPoint(10.0, 1.5, 5.0))
	up := must(FefPointU(Exact(10), Exact(1.5), Exact(5)))
	c := must(FefCouple(7.0, 1.5, 5.0))
	uc := must(FefCoupleU(Exact(7), Exact(1.5), Exact(5)))
	for k := range p {
		if math.Float64bits(up[k].Value) != math.Float64bits(p[k]) || math.Float64bits(uc[k].Value) != math.Float64bits(c[k]) {
			t.Fatalf("bits differ at %d", k)
		}
	}
}

// Given FefUniform, when w and l have std_dev, then the gradient is the exact derivative.
func TestUncertainGradientIsExact(t *testing.T) {
	p, err := FefUniformPropagate([]float64{-10, 4}, []float64{0.5, 0.1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if p[1].Gradient[0] != -2 || p[1].Gradient[1] != 5 {
		t.Fatalf("gradient %v", p[1].Gradient)
	}
	if math.Abs(p[2].Gradient[0]-(-16.0/12)) > 1e-14 || math.Abs(p[2].Gradient[1]-80.0/12) > 1e-14 {
		t.Fatalf("gradient %v", p[2].Gradient)
	}
	want := math.Hypot(2*0.5, 5*0.1)
	if math.Abs(p[1].StdDev-want) > 1e-12 {
		t.Fatalf("std_dev %v want %v", p[1].StdDev, want)
	}
}

// Given a gradient from the dual numbers, when compared with a central difference of the
// plain function, then they agree.
func TestUncertainGradientMatchesDifference(t *testing.T) {
	x := []float64{-10, 1.5, 3.5, 5}
	g, err := FefPartialUniformPropagate(x, []float64{1, 1, 1, 1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	for i := range x {
		h := 1e-6
		hi, lo := append([]float64{}, x...), append([]float64{}, x...)
		hi[i] += h
		lo[i] -= h
		a := must(FefPartialUniform(hi[0], hi[1], hi[2], hi[3]))
		b := must(FefPartialUniform(lo[0], lo[1], lo[2], lo[3]))
		for k := 1; k < 6; k++ {
			want := (a[k] - b[k]) / (2 * h)
			if math.Abs(g[k].Gradient[i]-want) > 1e-6*(1+math.Abs(want)) {
				t.Fatalf("out %d in %d: %v vs %v", k, i, g[k].Gradient[i], want)
			}
		}
	}
}

// Given correlated inputs, when propagated, then the variance has the cross term.
func TestUncertainCorrelation(t *testing.T) {
	r := [][]float64{{1, 0.8}, {0.8, 1}}
	p, err := FefUniformPropagate([]float64{-10, 4}, []float64{0.5, 0.1}, r)
	if err != nil {
		t.Fatal(err)
	}
	g := p[2].Gradient
	want := math.Sqrt((g[0]*0.5)*(g[0]*0.5) + (g[1]*0.1)*(g[1]*0.1) + 2*g[0]*g[1]*0.5*0.1*0.8)
	if math.Abs(p[2].StdDev-want) > 1e-12 {
		t.Fatalf("%v vs %v", p[2].StdDev, want)
	}
}

// Given a nominal point within 2 std_dev of a limit, when run, then the warning names the input.
func TestUncertainNearLimit(t *testing.T) {
	u, err := FefPartialUniformU(Measured{-10, 0}, Measured{0.5, 0.3}, Measured{2, 0}, Measured{4, 0})
	if err != nil || u[1].Warning != "near_limit: a" {
		t.Fatalf("%v %v", err, u[1].Warning)
	}
	if !strings.HasSuffix(u[1].String(), "(warning: near_limit: a)") {
		t.Fatalf("string %q", u[1].String())
	}
	far := must(FefPartialUniformU(Measured{-10, 0}, Measured{1, 0.1}, Measured{2, 0}, Measured{4, 0}))
	if far[1].Warning != "" {
		t.Fatal("unexpected warning")
	}
	k := must(FefUniformU(Measured{1, 0}, Measured{1, 0.6}))
	if k[1].Warning != "near_limit: l" {
		t.Fatalf("warning %q", k[1].Warning)
	}
}

// Given a nominal value outside the range, when run, then the plain error comes back.
func TestUncertainNominalOutsideIsPlainError(t *testing.T) {
	_, err := FefUniformU(Measured{1, 0}, Measured{-1, 0.1})
	_, plain := FefUniform(1.0, -1.0)
	var in *InvalidInputError
	if !errors.As(err, &in) || err.Error() != plain.Error() {
		t.Fatalf("%v vs %v", err, plain)
	}
}

func asBadStd(err error) bool {
	var e *BadStdDevError
	return errors.As(err, &e)
}

// Given a bad std_dev or correlation matrix, when run, then an error names it.
func TestUncertainBadInputs(t *testing.T) {
	if _, err := NewMeasured(1, math.NaN()); !asBadStd(err) {
		t.Fatal("NaN")
	}
	if _, err := NewMeasured(1, -1); !asBadStd(err) {
		t.Fatal("negative")
	}
	_, err := FefUniformPropagate([]float64{1, 1}, []float64{0.1, math.Inf(1)}, nil)
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "l" {
		t.Fatalf("%v", err)
	}
	if (&BadStdDevError{}).Error() != "std_dev is negative, infinite or NaN" {
		t.Fatal("text")
	}
	for _, r := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}} {
		_, err = FefUniformPropagate([]float64{1, 1}, []float64{0.1, 0.1}, r)
		var bc *BadCorrelationError
		if !errors.As(err, &bc) {
			t.Fatalf("%v", err)
		}
	}
	r3 := [][]float64{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}}
	_, err = FefPointPropagate([]float64{1, 0.5, 2}, []float64{0.1, 0.1, 0.1}, r3)
	var bc *BadCorrelationError
	if !errors.As(err, &bc) {
		t.Fatalf("%v", err)
	}
}
