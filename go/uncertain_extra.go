package frame

// Uncertain forms of the remaining functions of the C header: FefThermal, LocalGeometricStiffness,
// InclinedRotation, ReleasedLocalStiffness, TimoshenkoLocalStiffness, SpringLocalStiffness,
// LocalStiffness3 and AmplifyPDeltaAF3. Each formula is the formula of the plain function,
// written on dual numbers; the value of each output is the value of the plain call.

// flatMatrix6 gives the plain 6x6 result as a flat list for propagate.
func flatMatrix6(k *[6][6]float64) []float64 {
	var f []float64
	for r := range k {
		f = append(f, k[r][:]...)
	}
	return f
}

func flat6D(m *[6][6]dual) []dual {
	var f []dual
	for r := range m {
		f = append(f, m[r][:]...)
	}
	return f
}

func flat12D(m *[12][12]dual) []dual {
	var f []dual
	for r := range m {
		f = append(f, m[r][:]...)
	}
	return f
}

// run6 runs propagate for a function with a 6x6 result. ok is false when the number of inputs
// is wrong (the error of propagate comes back).
func run6(names []string, lim []limit, values, stdDev []float64, corr [][]float64,
	plain func() ([6][6]float64, error), f func(x []dual) [6][6]dual,
) ([6][6]Uncertain, error) {
	var out [6][6]Uncertain
	var flat []Uncertain
	var err error
	if len(values) != len(names) {
		flat, err = propagate(names, nil, values, stdDev, corr, nil, nil)
	} else {
		flat, err = propagate(names, lim, values, stdDev, corr,
			func() ([]float64, error) {
				k, kerr := plain()
				return flatMatrix6(&k), kerr
			},
			func(x []dual) []dual {
				m := f(x)
				return flat6D(&m)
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

// ptr5 gives the address of a copy of pt.
func ptr5(pt [5]dual) *[5]dual { return &pt }

// localMatrixD is localMatrix on dual numbers.
func localMatrixD(pt *[5]dual) [6][6]dual {
	z := constant(0, len(pt[0].d))
	p, q, g, h, h2 := pt[0], pt[1], pt[2], pt[3], pt[4]
	return [6][6]dual{
		{p, z, z, p.neg(), z, z},
		{z, q, g, z, q.neg(), g},
		{z, g, h, z, g.neg(), h2},
		{p.neg(), z, z, p, z, z},
		{z, q.neg(), g.neg(), z, q, g.neg()},
		{z, g, h2, z, g.neg(), h},
	}
}

func positives(n int) []limit {
	lim := make([]limit, n)
	for i := range lim {
		lim[i] = positive()
	}
	return lim
}

// FefThermalPropagate is the slice form of FefThermalU: [e, a, i, alpha, dt, dt_grad, depth].
func FefThermalPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"e", "a", "i", "alpha", "dt", "dt_grad", "depth"}
	if len(values) != 7 {
		return toArray6(propagate(names, nil, values, stdDev, corr, nil, nil))
	}
	lim := []limit{positive(), positive(), positive(), noLimit, noLimit, noLimit, positive()}
	return toArray6(propagate(names, lim, values, stdDev, corr,
		func() ([]float64, error) {
			o, err := FefThermal(values[0], values[1], values[2], values[3], values[4], values[5], values[6])
			return o[:], err
		},
		func(x []dual) []dual {
			e, a, i, alpha, dt, dg, depth := x[0], x[1], x[2], x[3], x[4], x[5], x[6]
			nn := e.mul(a).mul(alpha.mul(dt))
			mm := e.mul(i).mul(alpha.mul(dg).div(depth))
			z := constant(0, 7)
			return []dual{nn, z, mm.neg(), nn.neg(), z, mm}
		}))
}

// FefThermalU is FefThermal with a Measured for each input.
func FefThermalU(e, a, i, alpha, dt, dtGrad, depth Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(e, a, i, alpha, dt, dtGrad, depth)
	return FefThermalPropagate(v, s, nil)
}

// LocalGeometricStiffnessPropagate is the slice form of LocalGeometricStiffnessU: [n, l].
func LocalGeometricStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	return run6([]string{"n", "l"}, []limit{noLimit, positive()}, values, stdDev, corr,
		func() ([6][6]float64, error) { return LocalGeometricStiffness(values[0], values[1]) },
		func(x []dual) [6][6]dual {
			base := x[0].div(constant(30, 2))
			q := constant(36, 2).mul(base.div(x[1]))
			g := constant(3, 2).mul(base)
			h2 := x[1].mul(base).neg()
			h := h2.scale(-4)
			return localMatrixD(&[5]dual{constant(0, 2), q, g, h, h2})
		})
}

// LocalGeometricStiffnessU is LocalGeometricStiffness with a Measured for n and l.
func LocalGeometricStiffnessU(n, l Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(n, l)
	return LocalGeometricStiffnessPropagate(v, s, nil)
}

// InclinedRotationPropagate is the slice form of InclinedRotationU: [cos, sin].
func InclinedRotationPropagate(values, stdDev []float64, corr [][]float64) ([3][3]Uncertain, error) {
	var out [3][3]Uncertain
	names := []string{"cos", "sin"}
	var flat []Uncertain
	var err error
	if len(values) != 2 {
		flat, err = propagate(names, nil, values, stdDev, corr, nil, nil)
	} else {
		flat, err = propagate(names, []limit{noLimit, noLimit}, values, stdDev, corr,
			func() ([]float64, error) {
				r, rerr := InclinedRotation(values[0], values[1])
				var f []float64
				for i := range r {
					f = append(f, r[i][:]...)
				}
				return f, rerr
			},
			func(x []dual) []dual {
				z, one := constant(0, 2), constant(1, 2)
				return []dual{x[0], x[1], z, x[1].neg(), x[0], z, z, z, one}
			})
	}
	if err != nil {
		return out, err
	}
	for k := range flat {
		out[k/3][k%3] = flat[k]
	}
	return out, nil
}

// InclinedRotationU is InclinedRotation with a Measured for cos and sin.
func InclinedRotationU(cos, sin Measured) ([3][3]Uncertain, error) {
	v, s := splitMeasured(cos, sin)
	return InclinedRotationPropagate(v, s, nil)
}

// condenseD is condense on dual numbers.
func condenseD(k *[6][6]dual, r int) {
	o := *k
	z := constant(0, len(o[0][0].d))
	for x := range k {
		for y := range k[x] {
			if x == r || y == r {
				k[x][y] = z
				continue
			}
			k[x][y] = o[x][y].sub(o[x][r].mul(o[r][y].div(o[r][r])))
		}
	}
}

func partsD(e, a, i, l dual) [5]dual {
	n := len(e.d)
	axial := e.mul(a.div(l))
	flex1 := e.mul(i.div(l))
	flex2 := flex1.div(l)
	flex3 := flex2.div(l)
	return [5]dual{axial, constant(12, n).mul(flex3), constant(6, n).mul(flex2), constant(4, n).mul(flex1), flex1.scale(2)}
}

// ReleasedLocalStiffnessPropagate is the slice form of ReleasedLocalStiffnessU: [e, a, i, l].
func ReleasedLocalStiffnessPropagate(values, stdDev []float64, corr [][]float64, release Release) ([6][6]Uncertain, error) {
	return run6([]string{"e", "a", "i", "l"}, positives(4), values, stdDev, corr,
		func() ([6][6]float64, error) {
			return ReleasedLocalStiffness(values[0], values[1], values[2], values[3], release)
		},
		func(x []dual) [6][6]dual {
			k := localMatrixD(ptr5(partsD(x[0], x[1], x[2], x[3])))
			if release == ReleaseStart || release == ReleaseBoth {
				condenseD(&k, 2)
			}
			if release == ReleaseEnd || release == ReleaseBoth {
				condenseD(&k, 5)
			}
			return k
		})
}

// ReleasedLocalStiffnessU is ReleasedLocalStiffness with a Measured for e, a, i and l.
func ReleasedLocalStiffnessU(e, a, i, l Measured, release Release) ([6][6]Uncertain, error) {
	v, s := splitMeasured(e, a, i, l)
	return ReleasedLocalStiffnessPropagate(v, s, nil, release)
}

// TimoshenkoLocalStiffnessPropagate is the slice form of TimoshenkoLocalStiffnessU:
// [e, g, a, a_shear, i, l].
func TimoshenkoLocalStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	return run6(timoshenkoNames, positives(6), values, stdDev, corr,
		func() ([6][6]float64, error) {
			return TimoshenkoLocalStiffness(values[0], values[1], values[2], values[3], values[4], values[5])
		},
		func(x []dual) [6][6]dual {
			e, g, a, as, i, l := x[0], x[1], x[2], x[3], x[4], x[5]
			phi := constant(12, 6).mul(e).mul(i).div(g).div(as).div(l).div(l)
			d := constant(1, 6).div(constant(1, 6).add(phi))
			ei := e.mul(i.div(l))
			pt := [5]dual{
				e.mul(a.div(l)),
				constant(12, 6).mul(ei).div(l).div(l).mul(d),
				constant(6, 6).mul(ei).div(l).mul(d),
				constant(4, 6).add(phi).mul(ei).mul(d),
				constant(2, 6).sub(phi).mul(ei).mul(d),
			}
			return localMatrixD(&pt)
		})
}

// TimoshenkoLocalStiffnessU is TimoshenkoLocalStiffness with a Measured for each input.
func TimoshenkoLocalStiffnessU(e, g, a, aShear, i, l Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(e, g, a, aShear, i, l)
	return TimoshenkoLocalStiffnessPropagate(v, s, nil)
}

// SpringLocalStiffnessPropagate is the slice form of SpringLocalStiffnessU: [e, a, i, l, k1, k2].
func SpringLocalStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	lim := []limit{positive(), positive(), positive(), positive(), noLimit, noLimit}
	return run6([]string{"e", "a", "i", "l", "k1", "k2"}, lim, values, stdDev, corr,
		func() ([6][6]float64, error) {
			return SpringLocalStiffness(values[0], values[1], values[2], values[3], values[4], values[5])
		},
		func(x []dual) [6][6]dual {
			e, a, i, l, k1, k2 := x[0], x[1], x[2], x[3], x[4], x[5]
			c := e.mul(i.div(l))
			h := c.scale(2)
			da, dd := h.scale(2).add(k1), h.scale(2).add(k2)
			one := constant(1, 6)
			t := one.sub(h.div(da).mul(h.div(dd)))
			inv := [3]dual{one.div(da).div(t), h.div(da).div(dd).neg().div(t), one.div(dd).div(t)}
			orig := localMatrixD(ptr5(partsD(e, a, i, l)))
			out := orig
			for xi := range out {
				for yi := range out[xi] {
					b, d := orig[xi], orig[yi]
					if xi > yi {
						b, d = d, b
					}
					u := b[2].mul(inv[0].mul(d[2]).add(inv[1].mul(d[5])))
					v := b[5].mul(inv[1].mul(d[2]).add(inv[2].mul(d[5])))
					out[xi][yi] = orig[xi][yi].sub(u.add(v))
				}
			}
			return out
		})
}

// SpringLocalStiffnessU is SpringLocalStiffness with a Measured for each input.
func SpringLocalStiffnessU(e, a, i, l, k1, k2 Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(e, a, i, l, k1, k2)
	return SpringLocalStiffnessPropagate(v, s, nil)
}

// LocalStiffness3Propagate is the slice form of LocalStiffness3U: [e, g, area, iy, iz, j, l].
// The result is row by row, like the plain matrix.
func LocalStiffness3Propagate(values, stdDev []float64, corr [][]float64) ([12][12]Uncertain, error) {
	var out [12][12]Uncertain
	names := []string{"e", "g", "area", "iy", "iz", "j", "l"}
	var flat []Uncertain
	var err error
	if len(values) != 7 {
		flat, err = propagate(names, nil, values, stdDev, corr, nil, nil)
	} else {
		flat, err = propagate(names, positives(7), values, stdDev, corr,
			func() ([]float64, error) {
				k, kerr := LocalStiffness3(values[0], values[1], values[2], values[3], values[4], values[5], values[6])
				var f []float64
				for r := range k {
					f = append(f, k[r][:]...)
				}
				return f, kerr
			},
			func(x []dual) []dual {
				m := elastic3D(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
				return flat12D(&m)
			})
	}
	if err != nil {
		return out, err
	}
	for k := range flat {
		out[k/12][k%12] = flat[k]
	}
	return out, nil
}

// elastic3D is elastic on dual numbers.
func elastic3D(e, g, area, iy, iz, j, l dual) [12][12]dual {
	var k [12][12]dual
	for r := range k {
		for c := range k[r] {
			k[r][c] = constant(0, len(l.d))
		}
	}
	for _, c := range []struct {
		a, b int
		s    dual
	}{{0, 6, e.mul(area).div(l)}, {3, 9, g.mul(j).div(l)}} {
		k[c.a][c.a], k[c.b][c.b] = c.s, c.s
		k[c.a][c.b], k[c.b][c.a] = c.s.neg(), c.s.neg()
	}
	for _, p := range []struct {
		at      [4]int
		inertia dual
		sign    float64
	}{{[4]int{1, 5, 7, 11}, iz, 1}, {[4]int{2, 4, 8, 10}, iy, -1}} {
		ei := e.mul(p.inertia)
		a := constant(12, len(l.d)).mul(ei).div(l).div(l).div(l)
		b := constant(6, len(l.d)).mul(ei).div(l).div(l)
		c := constant(4, len(l.d)).mul(ei).div(l)
		d := constant(2, len(l.d)).mul(ei).div(l)
		block := [4][4]dual{
			{a, b, a.neg(), b}, {b, c, b.neg(), d}, {a.neg(), b.neg(), a, b.neg()}, {b, d, b.neg(), c},
		}
		flip := [4]float64{1, p.sign, 1, p.sign}
		for ai, i := range p.at {
			for bi, jj := range p.at {
				k[i][jj] = k[i][jj].add(block[ai][bi].scale(flip[ai] * flip[bi]))
			}
		}
	}
	return k
}

// LocalStiffness3U is LocalStiffness3 with a Measured for each input.
func LocalStiffness3U(e, g, area, iy, iz, j, l Measured) ([12][12]Uncertain, error) {
	v, s := splitMeasured(e, g, area, iy, iz, j, l)
	return LocalStiffness3Propagate(v, s, nil)
}

// AmplifyPDeltaAF3Propagate is the slice form of AmplifyPDeltaAF3U: [first_order, p, p_cr].
func AmplifyPDeltaAF3Propagate(values, stdDev []float64, corr [][]float64) (Uncertain, error) {
	names := []string{"first_order", "p", "p_cr"}
	if len(values) != 3 {
		_, err := propagate(names, nil, values, stdDev, corr, nil, nil)
		return Uncertain{}, err
	}
	p, pCr := values[1], values[2]
	lim := []limit{noLimit, between(0, false, pCr, true), {lo: p, hasLo: true, loOpen: true}}
	r, err := propagate(names, lim, values, stdDev, corr,
		func() ([]float64, error) {
			v, verr := AmplifyPDeltaAF3(values[0], p, pCr)
			return []float64{v}, verr
		},
		func(x []dual) []dual {
			one := constant(1, 3)
			return []dual{x[0].div(one.sub(x[1].div(x[2])))}
		})
	if err != nil {
		return Uncertain{}, err
	}
	return r[0], nil
}

// AmplifyPDeltaAF3U is AmplifyPDeltaAF3 with a Measured for first_order, p and p_cr.
func AmplifyPDeltaAF3U(firstOrder, p, pCr Measured) (Uncertain, error) {
	v, s := splitMeasured(firstOrder, p, pCr)
	return AmplifyPDeltaAF3Propagate(v, s, nil)
}
