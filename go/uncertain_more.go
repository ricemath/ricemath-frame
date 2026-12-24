package frame

// Uncertain forms of FefLinear, FefAxialUniform, FefAxialPoint and LocalStiffness. Each formula
// is the formula of the plain function, written on dual numbers.

import "math"

// FefLinearPropagate is the slice form of FefLinearU: [w1, w2, a, b, l].
func FefLinearPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"w1", "w2", "a", "b", "l"}
	if len(values) != 5 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	a, b, l := values[2], values[3], values[4]
	lim := []limit{noLimit, noLimit, between(0, false, b, true), between(a, true, l, false), {lo: b, hasLo: true}}
	return toArray6(propagate(names, lim, values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefLinear(values[0], values[1], a, b, l)
			return o[:], err
		},
		func(x []dual) []dual {
			n := 5
			w1, w2, da, db, dl := x[0], x[1], x[2], x[3], x[4]
			half := db.sub(da).scale(0.5)
			mid := da.add(half)
			r0 := math.Sqrt(0.6)
			radius := half.scale(r0)
			xs := [3]dual{mid.sub(radius), mid, mid.add(radius)}
			ts := [3]float64{-r0, 0, r0}
			ws := [3]float64{5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0}
			avg := w1.add(w2).scale(0.5)
			slope := w2.sub(w1).scale(0.5)
			var acc [4]dual
			for k := range acc {
				acc[k] = constant(0, n)
			}
			for p, xp := range xs {
				load := avg.add(slope.scale(ts[p]))
				sh := shapeD(xp.div(dl), dl.sub(xp).div(dl), dl)
				for k := range acc {
					acc[k] = acc[k].add(load.mul(sh[k]).scale(ws[p]))
				}
			}
			for k := range acc {
				acc[k] = half.mul(acc[k])
			}
			return fef6d(n, acc[0].neg(), acc[1].neg(), acc[2].neg(), acc[3].neg())
		}))
}

// FefLinearU is FefLinear with a Measured for w1, w2, a, b and l.
func FefLinearU(w1, w2, a, b, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(w1, w2, a, b, l)
	return FefLinearPropagate(v, s, nil)
}

// FefAxialUniformPropagate is the slice form of FefAxialUniformU: [n, l].
func FefAxialUniformPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"n", "l"}
	if len(values) != 2 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	return toArray6(propagate(names, []limit{noLimit, positive()}, values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefAxialUniform(values[0], values[1])
			return o[:], err
		},
		func(x []dual) []dual {
			z := constant(0, 2)
			v := x[0].mul(x[1]).scale(0.5).neg()
			return []dual{v, z, z, v, z, z}
		}))
}

// FefAxialUniformU is FefAxialUniform with a Measured for n and l.
func FefAxialUniformU(n, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(n, l)
	return FefAxialUniformPropagate(v, s, nil)
}

// FefAxialPointPropagate is the slice form of FefAxialPointU: [p, a, l].
func FefAxialPointPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"p", "a", "l"}
	if len(values) != 3 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	return toArray6(propagate(names, pointLimits(values), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefAxialPoint(values[0], values[1], values[2])
			return o[:], err
		},
		func(x []dual) []dual {
			p, a, l := x[0], x[1], x[2]
			z := constant(0, 3)
			return []dual{p.mul(l.sub(a).div(l)).neg(), z, z, p.mul(a.div(l)).neg(), z, z}
		}))
}

// FefAxialPointU is FefAxialPoint with a Measured for p, a and l.
func FefAxialPointU(p, a, l Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(p, a, l)
	return FefAxialPointPropagate(v, s, nil)
}

// LocalStiffnessPropagate is the slice form of LocalStiffnessU: [e, a, i, l]. The result is
// row by row, like the plain matrix.
func LocalStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	var out [6][6]Uncertain
	names := []string{"e", "a", "i", "l"}
	lim := []limit{positive(), positive(), positive(), positive()}
	var flat []Uncertain
	var err error
	if len(values) != 4 {
		flat, err = propagate(names, nil, values, stdDev, corr, nil, nil)
	} else {
		flat, err = propagate(names, lim, values, stdDev, corr,
			func() ([]float64, error) {
				k, err := LocalStiffness(values[0], values[1], values[2], values[3])
				var f []float64
				for _, row := range k {
					f = append(f, row[:]...)
				}
				return f, err
			},
			func(x []dual) []dual {
				n := 4
				e, a, i, l := x[0], x[1], x[2], x[3]
				flex1 := e.mul(i.div(l))
				flex2 := flex1.div(l)
				flex3 := flex2.div(l)
				p := e.mul(a.div(l))
				q := constant(12, n).mul(flex3)
				g := constant(6, n).mul(flex2)
				h := constant(4, n).mul(flex1)
				h2 := flex1.scale(2)
				z := constant(0, n)
				m := [6][6]dual{
					{p, z, z, p.neg(), z, z},
					{z, q, g, z, q.neg(), g},
					{z, g, h, z, g.neg(), h2},
					{p.neg(), z, z, p, z, z},
					{z, q.neg(), g.neg(), z, q, g.neg()},
					{z, g, h2, z, g.neg(), h},
				}
				var f []dual
				for _, row := range m {
					f = append(f, row[:]...)
				}
				return f
			})
	}
	if err != nil {
		return out, err
	}
	for k := range flat {
		out[k/6][k%6] = flat[k]
	}
	return out, nil
}

// LocalStiffnessU is LocalStiffness with a Measured for e, a, i and l.
func LocalStiffnessU(e, a, i, l Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(e, a, i, l)
	return LocalStiffnessPropagate(v, s, nil)
}
