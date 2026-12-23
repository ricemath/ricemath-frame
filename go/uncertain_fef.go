package frame

// Uncertain forms of the fixed-end force functions. Each formula is the formula of the plain
// function, written on dual numbers; the value is the value of the plain call.

import "math"

func toArray6(r []Uncertain, err error) ([6]Uncertain, error) {
	var out [6]Uncertain
	if err != nil {
		return out, err
	}
	copy(out[:], r)
	return out, nil
}

// fef6d returns [0, v1, m1, 0, v2, m2] on dual numbers.
func fef6d(n int, v1, m1, v2, m2 dual) []dual {
	z := constant(0, n)
	return []dual{z, v1, m1, z, v2, m2}
}

func shapeD(xi, eta, l dual) [4]dual {
	n := len(l.d)
	one, two, three := constant(1, n), constant(2, n), constant(3, n)
	return [4]dual{
		eta.mul(eta).mul(one.add(two.mul(xi))),
		l.mul(xi.mul(eta.mul(eta))),
		xi.mul(xi).mul(three.sub(two.mul(xi))),
		l.mul(xi.mul(xi).mul(eta)).neg(),
	}
}

// FefUniformPropagate is the slice form of FefUniformU: values and stdDev are [w, l];
// corr is nil for independent inputs.
func FefUniformPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	return toArray6(propagate([]string{"w", "l"}, []limit{noLimit, positive()}, values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefUniform(values[0], values[1])
			return o[:], err
		},
		func(x []dual) []dual {
			n := 2
			wl := x[0].mul(x[1])
			v := wl.scale(0.5).neg()
			m := wl.mul(x[1]).div(constant(12, n))
			return fef6d(n, v, m.neg(), v, m)
		}))
}

// FefUniformU is FefUniform with a Measured for w and for l.
func FefUniformU(w, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(w, l)
	return FefUniformPropagate(v, s, nil)
}

// FefPartialUniformPropagate is the slice form of FefPartialUniformU: [w, a, b, l].
func FefPartialUniformPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"w", "a", "b", "l"}
	if len(values) != 4 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	lim := []limit{
		noLimit, between(0, false, values[2], true), between(values[1], true, values[3], false),
		{lo: values[2], hasLo: true},
	}
	return toArray6(propagate(names, lim, values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefPartialUniform(values[0], values[1], values[2], values[3])
			return o[:], err
		},
		func(x []dual) []dual {
			n := 4
			w, a, b, l := x[0], x[1], x[2], x[3]
			half := b.sub(a).scale(0.5)
			mid := a.add(half)
			r := half.scale(math.Sqrt(0.6))
			xs := [3]dual{mid.sub(r), mid, mid.add(r)}
			ws := [3]float64{5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0}
			var acc [4]dual
			for k := range acc {
				acc[k] = constant(0, n)
			}
			for p, xp := range xs {
				sh := shapeD(xp.div(l), l.sub(xp).div(l), l)
				for k := range acc {
					acc[k] = acc[k].add(w.mul(sh[k]).scale(ws[p]))
				}
			}
			for k := range acc {
				acc[k] = half.mul(acc[k])
			}
			return fef6d(n, acc[0].neg(), acc[1].neg(), acc[2].neg(), acc[3].neg())
		}))
}

// FefPartialUniformU is FefPartialUniform with a Measured for w, a, b and l.
func FefPartialUniformU(w, a, b, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(w, a, b, l)
	return FefPartialUniformPropagate(v, s, nil)
}

func pointLimits(v []float64) []limit {
	return []limit{noLimit, between(0, false, v[2], false), {lo: v[1], hasLo: true, loOpen: v[1] <= 0}}
}

// FefPointPropagate is the slice form of FefPointU: [p, a, l].
func FefPointPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"p", "a", "l"}
	if len(values) != 3 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	return toArray6(propagate(names, pointLimits(values), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefPoint(values[0], values[1], values[2])
			return o[:], err
		},
		func(x []dual) []dual {
			p, a, l := x[0], x[1], x[2]
			nn := shapeD(a.div(l), l.sub(a).div(l), l)
			return fef6d(3, p.mul(nn[0]).neg(), p.mul(nn[1]).neg(), p.mul(nn[2]).neg(), p.mul(nn[3]).neg())
		}))
}

// FefPointU is FefPoint with a Measured for p, a and l.
func FefPointU(p, a, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(p, a, l)
	return FefPointPropagate(v, s, nil)
}

// FefCouplePropagate is the slice form of FefCoupleU: [m, a, l].
func FefCouplePropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"m", "a", "l"}
	if len(values) != 3 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	return toArray6(propagate(names, pointLimits(values), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefCouple(values[0], values[1], values[2])
			return o[:], err
		},
		func(x []dual) []dual {
			m, a, l := x[0], x[1], x[2]
			n := 3
			xi := a.div(l)
			eta := l.sub(a).div(l)
			c1, c2, c3, c6 := constant(1, n), constant(2, n), constant(3, n), constant(6, n)
			d1 := c6.mul(xi.mul(eta)).neg().div(l)
			d2 := eta.mul(c1.sub(c3.mul(xi)))
			d3 := c6.mul(xi.mul(eta)).div(l)
			d4 := xi.mul(c3.mul(xi).sub(c2))
			return fef6d(n, m.mul(d1).neg(), m.mul(d2).neg(), m.mul(d3).neg(), m.mul(d4).neg())
		}))
}

// FefCoupleU is FefCouple with a Measured for m, a and l.
func FefCoupleU(m, a, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(m, a, l)
	return FefCouplePropagate(v, s, nil)
}
