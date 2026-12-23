package frame

// Numbers with an uncertainty. A plain call does not change. A function with the suffix U takes
// one Measured for each real input, in the order of the plain function. The Propagate form takes
// slices and a correlation matrix. The derivatives are exact: the formula runs on a dual number
// that carries its partial derivatives. The value of a result is the value of the plain call.

import (
	"fmt"
	"math"
)

// Measured is a value with its standard deviation (a difference for a temperature).
// StdDev 0 is an exact input.
type Measured struct{ Value, StdDev float64 }

// Exact returns an input without uncertainty.
func Exact(v float64) Measured { return Measured{Value: v} }

// Uncertain is one output with its standard deviation and the gradient (the partial
// derivatives with respect to the inputs, in the order of the plain function). Warning is empty
// or "near_limit: <input>". An output that is unavailable has NaN and Err.
type Uncertain struct {
	Value, StdDev float64
	Gradient      []float64
	Warning       string
	Err           error
}

// String shows the value, the standard deviation and the warning.
func (u Uncertain) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != "" {
		s += " (warning: " + u.Warning + ")"
	}
	return s
}

// BadStdDevError reports a std_dev that is negative, infinite or NaN. Input is empty when the
// input is not known.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError is the reason that an output has no value with a std_dev.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// NewMeasured makes a Measured and checks std_dev.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if !(stdDev >= 0) || math.IsInf(stdDev, 0) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{Value: value, StdDev: stdDev}, nil
}

// limit is the range of an input; open is true when the bound itself is not allowed.
type limit struct {
	lo, hi         float64
	hasLo, hasHi   bool
	loOpen, hiOpen bool
}

var noLimit = limit{}

func positive() limit { return limit{hasLo: true, loOpen: true} }

func between(lo float64, loOpen bool, hi float64, hiOpen bool) limit {
	return limit{lo: lo, hi: hi, hasLo: true, hasHi: true, loOpen: loOpen, hiOpen: hiOpen}
}

func (l limit) leaves(v, u float64) bool {
	low, high := v-2*u, v+2*u
	return (l.hasLo && (low < l.lo || (l.loOpen && low <= l.lo))) ||
		(l.hasHi && (high > l.hi || (l.hiOpen && high >= l.hi)))
}

// dual is a number with its partial derivatives.
type dual struct {
	v float64
	d []float64
}

func constant(v float64, n int) dual { return dual{v: v, d: make([]float64, n)} }

func (a dual) add(b dual) dual {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i] + b.d[i]
	}
	return dual{a.v + b.v, d}
}

func (a dual) sub(b dual) dual {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i] - b.d[i]
	}
	return dual{a.v - b.v, d}
}

func (a dual) mul(b dual) dual {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i]*b.v + a.v*b.d[i]
	}
	return dual{a.v * b.v, d}
}

func (a dual) div(b dual) dual {
	q := a.v / b.v
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = (a.d[i] - q*b.d[i]) / b.v
	}
	return dual{q, d}
}

func (a dual) neg() dual { return a.scale(-1) }

func (a dual) scale(k float64) dual {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i] * k
	}
	return dual{a.v * k, d}
}

func checkCorrelation(r [][]float64, n int) error {
	if err := checkCorrelationShape(r, n); err != nil {
		return err
	}
	if err := checkCorrelationEntries(r, n); err != nil {
		return err
	}
	return checkPositiveSemidefinite(r, n)
}

func badCorrelation(s string) error { return &BadCorrelationError{Reason: s} }

func checkCorrelationShape(r [][]float64, n int) error {
	if len(r) != n {
		return badCorrelation("must be square with one row for each input")
	}
	for _, row := range r {
		if len(row) != n {
			return badCorrelation("must be square with one row for each input")
		}
		for _, x := range row {
			if math.IsNaN(x) || math.IsInf(x, 0) {
				return badCorrelation("must hold finite values")
			}
		}
	}
	return nil
}

func checkCorrelationEntries(r [][]float64, n int) error {
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			switch {
			case r[i][j] != r[j][i]:
				return badCorrelation("is not symmetric")
			case i == j && r[i][j] != 1:
				return badCorrelation("must have 1 on the diagonal")
			case math.Abs(r[i][j]) > 1:
				return badCorrelation("must have values in [-1, 1]")
			}
		}
	}
	return nil
}

// checkPositiveSemidefinite is a Cholesky that allows a pivot of 0.
func checkPositiveSemidefinite(r [][]float64, n int) error {
	const tol = 1e-9
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		s := r[j][j]
		for k := 0; k < j; k++ {
			s -= l[j][k] * l[j][k]
		}
		if s < -tol {
			return badCorrelation("is not positive semidefinite")
		}
		piv := 0.0
		if s > tol {
			piv = math.Sqrt(s)
		}
		for i := j; i < n; i++ {
			t := r[i][j]
			for k := 0; k < j; k++ {
				t -= l[i][k] * l[j][k]
			}
			if piv > 0 {
				l[i][j] = t / piv
			} else if math.Abs(t) > tol {
				return badCorrelation("is not positive semidefinite")
			}
		}
	}
	return nil
}

// propagate runs the dual formula f and builds one Uncertain for each output. plain gives the
// value of each output (the bits of the plain call) or the plain error.
func propagate(names []string, limits []limit, values, stdDev []float64, corr [][]float64,
	plain func() ([]float64, error), f func(x []dual) []dual,
) ([]Uncertain, error) {
	n := len(names)
	if len(values) != n || len(stdDev) != n {
		return nil, &BadCorrelationError{Reason: "needs one value and one std_dev for each input"}
	}
	for i, u := range stdDev {
		if !(u >= 0) || math.IsInf(u, 0) {
			return nil, &BadStdDevError{Input: names[i]}
		}
	}
	if corr != nil {
		if err := checkCorrelation(corr, n); err != nil {
			return nil, err
		}
	}
	vals, err := plain()
	if err != nil {
		return nil, err
	}
	x := make([]dual, n)
	for i := range x {
		x[i] = constant(values[i], n)
		x[i].d[i] = 1
	}
	out := f(x)
	warning := ""
	for i := range x {
		if warning == "" && stdDev[i] > 0 && limits[i].leaves(values[i], stdDev[i]) {
			warning = "near_limit: " + names[i]
		}
	}
	res := make([]Uncertain, len(out))
	for k, o := range out {
		res[k] = buildOutput(o, vals[k], stdDev, corr, warning)
	}
	if len(res) == 1 && res[0].Err != nil {
		return nil, res[0].Err
	}
	return res, nil
}

// buildOutput gives the Uncertain of one output from its dual number.
func buildOutput(o dual, value float64, stdDev []float64, corr [][]float64, warning string) Uncertain {
	n := len(stdDev)
	variance := 0.0
	for i := 0; i < n; i++ {
		if stdDev[i] > 0 && (math.IsNaN(o.d[i]) || math.IsInf(o.d[i], 0)) {
			return Uncertain{
				Value: math.NaN(), StdDev: math.NaN(), Gradient: o.d,
				Err: &UnavailableError{Reason: "a slope is not finite"},
			}
		}
		for j := 0; j < n; j++ {
			variance += o.d[i] * o.d[j] * stdDev[i] * stdDev[j] * correlationAt(corr, i, j)
		}
	}
	return Uncertain{Value: value, StdDev: math.Sqrt(math.Max(variance, 0)), Gradient: o.d, Warning: warning}
}

func correlationAt(corr [][]float64, i, j int) float64 {
	switch {
	case i == j:
		return 1
	case corr != nil:
		return corr[i][j]
	}
	return 0
}

// splitMeasured returns the values and the standard deviations of the inputs.
func splitMeasured(m ...Measured) (values, stdDev []float64) {
	for _, x := range m {
		values = append(values, x.Value)
		stdDev = append(stdDev, x.StdDev)
	}
	return values, stdDev
}
