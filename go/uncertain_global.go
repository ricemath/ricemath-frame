package frame

// Uncertain forms of the global stiffness functions, the load projection functions, the
// released and spring fixed-end functions and the section functions. Each formula is the
// formula of the plain function, written on dual numbers; the value is the value of the plain
// call.

import "math"

func sqrtD(a dual) dual {
	r := math.Sqrt(a.v)
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = a.d[i] / (2 * r)
	}
	return dual{r, d}
}

func absD(a dual) dual {
	if a.v < 0 {
		return a.neg()
	}
	return a
}

// pastD returns x - a when x > a, else 0.
func pastD(x, a dual) dual {
	if x.v > a.v {
		return x.sub(a)
	}
	return constant(0, len(x.d))
}

// directionD gives the direction cosines and the length of the member from (s0, s1) to (t0, t1).
func directionD(s0, s1, t0, t1 dual) (c, s, l dual) {
	dx, dy := t0.sub(s0), t1.sub(s1)
	l = sqrtD(dx.mul(dx).add(dy.mul(dy)))
	return dx.div(l), dy.div(l), l
}

func globalMatrixD(xx, xy, yy, sg, cg, h, h2 dual) *[6][6]dual {
	return &[6][6]dual{
		{xx, xy, sg.neg(), xx.neg(), xy.neg(), sg.neg()},
		{xy, yy, cg, xy.neg(), yy.neg(), cg},
		{sg.neg(), cg, h, sg, cg.neg(), h2},
		{xx.neg(), xy.neg(), sg, xx, xy, sg},
		{xy.neg(), yy.neg(), cg.neg(), xy, yy, cg.neg()},
		{sg.neg(), cg, h2, sg, cg.neg(), h},
	}
}

// runFlat runs propagate; a wrong number of inputs gives the error of propagate.
func runFlat(names []string, lim func() []limit, values, stdDev []float64, corr [][]float64,
	plain func() ([]float64, error), f func(x []dual) []dual,
) ([]Uncertain, error) {
	if len(values) != len(names) {
		return propagate(names, nil, values, stdDev, corr, nil, nil)
	}
	return propagate(names, lim(), values, stdDev, corr, plain, f)
}

func limitsOf(n int, set map[int]limit) func() []limit {
	return func() []limit {
		l := make([]limit, n)
		for i, v := range set {
			l[i] = v
		}
		return l
	}
}

func flatten(rows ...[]float64) []float64 {
	var out []float64
	for _, r := range rows {
		out = append(out, r...)
	}
	return out
}

func flatD(rows ...[]dual) []dual {
	var out []dual
	for _, r := range rows {
		out = append(out, r...)
	}
	return out
}

func rowsD6(k *[6][6]dual) []dual { return flat6D(k) }

func plain6(k *[6][6]float64, err error) ([]float64, error) { return flatMatrix6(k), err }

func plain4(k *[4][4]float64, err error) ([]float64, error) {
	var f []float64
	for r := range k {
		f = append(f, k[r][:]...)
	}
	return f, err
}

func into[A any](dst []A, src []Uncertain, err error, conv func(Uncertain) A) error {
	if err != nil {
		return err
	}
	for k := range dst {
		dst[k] = conv(src[k])
	}
	return nil
}

func ident(u Uncertain) Uncertain { return u }

func intoU(dst, src []Uncertain, err error) error {
	return into(dst, src, err, ident)
}

func matrixOut6(src []Uncertain, err error) ([6][6]Uncertain, error) {
	var out [6][6]Uncertain
	if err != nil {
		return out, err
	}
	for k := range src {
		out[k/6][k%6] = src[k]
	}
	return out, nil
}

func array2(src []Uncertain, err error) ([2]Uncertain, error) {
	var out [2]Uncertain
	return out, intoU(out[:], src, err)
}

func array3(src []Uncertain, err error) ([3]Uncertain, error) {
	var out [3]Uncertain
	return out, intoU(out[:], src, err)
}

// GlobalStiffnessPropagate is the slice form of GlobalStiffnessU: [e, a, i, s0, s1, t0, t1].
func GlobalStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	names := []string{"e", "a", "i", "s0", "s1", "t0", "t1"}
	return matrixOut6(runFlat(names, limitsOf(7, map[int]limit{0: positive(), 1: positive(), 2: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			k, err := GlobalStiffness(values[0], values[1], values[2],
				[2]float64{values[3], values[4]}, [2]float64{values[5], values[6]})
			return plain6(&k, err)
		},
		func(x []dual) []dual {
			c, s, l := directionD(x[3], x[4], x[5], x[6])
			pt := partsD(x[0], x[1], x[2], l)
			p, q, g, h, h2 := pt[0], pt[1], pt[2], pt[3], pt[4]
			cc, ss, cs := c.mul(c), s.mul(s), c.mul(s)
			xx := cc.mul(p).add(ss.mul(q))
			yy := ss.mul(p).add(cc.mul(q))
			return rowsD6(globalMatrixD(xx, cs.mul(p.sub(q)), yy, s.mul(g), c.mul(g), h, h2))
		}))
}

// GlobalStiffnessU is GlobalStiffness with a Measured for e, a, i and each coordinate.
func GlobalStiffnessU(e, a, i, s0, s1, t0, t1 Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(e, a, i, s0, s1, t0, t1)
	return GlobalStiffnessPropagate(v, s, nil)
}

// TrussGlobalStiffnessPropagate is the slice form of TrussGlobalStiffnessU: [e, a, s0, s1, t0, t1].
func TrussGlobalStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([4][4]Uncertain, error) {
	var out [4][4]Uncertain
	names := []string{"e", "a", "s0", "s1", "t0", "t1"}
	flat, err := runFlat(names, limitsOf(6, map[int]limit{0: positive(), 1: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			k, err := TrussGlobalStiffness(values[0], values[1],
				[2]float64{values[2], values[3]}, [2]float64{values[4], values[5]})
			return plain4(&k, err)
		},
		func(x []dual) []dual {
			c, s, l := directionD(x[2], x[3], x[4], x[5])
			p := x[0].mul(x[1].div(l))
			xx, xy, yy := p.mul(c.mul(c)), p.mul(c.mul(s)), p.mul(s.mul(s))
			return flatD(
				[]dual{xx, xy, xx.neg(), xy.neg()}, []dual{xy, yy, xy.neg(), yy.neg()},
				[]dual{xx.neg(), xy.neg(), xx, xy}, []dual{xy.neg(), yy.neg(), xy, yy})
		})
	if err != nil {
		return out, err
	}
	for k := range flat {
		out[k/4][k%4] = flat[k]
	}
	return out, nil
}

// TrussGlobalStiffnessU is TrussGlobalStiffness with a Measured for e, a and each coordinate.
func TrussGlobalStiffnessU(e, a, s0, s1, t0, t1 Measured) ([4][4]Uncertain, error) {
	v, s := splitMeasured(e, a, s0, s1, t0, t1)
	return TrussGlobalStiffnessPropagate(v, s, nil)
}

// GlobalGeometricStiffnessPropagate is the slice form of GlobalGeometricStiffnessU:
// [n, s0, s1, t0, t1].
func GlobalGeometricStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	names := []string{"n", "s0", "s1", "t0", "t1"}
	return matrixOut6(runFlat(names, limitsOf(5, nil), values, stdDev, corr,
		func() ([]float64, error) {
			k, err := GlobalGeometricStiffness(values[0],
				[2]float64{values[1], values[2]}, [2]float64{values[3], values[4]})
			return plain6(&k, err)
		},
		func(x []dual) []dual {
			c, s, l := directionD(x[1], x[2], x[3], x[4])
			base := x[0].scale(1.0 / 30)
			q := base.div(l).scale(36)
			g := base.scale(3)
			h2 := l.mul(base).neg()
			h := h2.scale(-4)
			return rowsD6(globalMatrixD(s.mul(s).mul(q), c.mul(s).mul(q).neg(), c.mul(c).mul(q),
				s.mul(g), c.mul(g), h, h2))
		}))
}

// GlobalGeometricStiffnessU is GlobalGeometricStiffness with a Measured for n and each coordinate.
func GlobalGeometricStiffnessU(n, s0, s1, t0, t1 Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(n, s0, s1, t0, t1)
	return GlobalGeometricStiffnessPropagate(v, s, nil)
}

// TimoshenkoGlobalStiffnessPropagate is the slice form of TimoshenkoGlobalStiffnessU:
// [e, g, a, a_shear, i, s0, s1, t0, t1].
func TimoshenkoGlobalStiffnessPropagate(values, stdDev []float64, corr [][]float64) ([6][6]Uncertain, error) {
	names := []string{"e", "g", "a", "a_shear", "i", "s0", "s1", "t0", "t1"}
	return matrixOut6(runFlat(names, limitsOf(9, map[int]limit{0: positive(), 1: positive(), 2: positive(), 3: positive(), 4: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			k, err := TimoshenkoGlobalStiffness(values[0], values[1], values[2], values[3], values[4],
				[2]float64{values[5], values[6]}, [2]float64{values[7], values[8]})
			return plain6(&k, err)
		},
		func(x []dual) []dual {
			n := len(x)
			e, g, a, as, i := x[0], x[1], x[2], x[3], x[4]
			c, s, l := directionD(x[5], x[6], x[7], x[8])
			one := constant(1, n)
			phi := e.mul(i).scale(12).div(g).div(as).div(l).div(l)
			d := one.div(one.add(phi))
			ei := e.mul(i.div(l))
			axial := e.mul(a.div(l))
			q := ei.scale(12).div(l).div(l).mul(d)
			sg := ei.scale(6).div(l).mul(d)
			h := phi.add(constant(4, n)).mul(ei).mul(d)
			h2 := constant(2, n).sub(phi).mul(ei).mul(d)
			xx := c.mul(c).mul(axial).add(s.mul(s).mul(q))
			yy := s.mul(s).mul(axial).add(c.mul(c).mul(q))
			return rowsD6(globalMatrixD(xx, c.mul(s).mul(axial.sub(q)), yy, s.mul(sg), c.mul(sg), h, h2))
		}))
}

// TimoshenkoGlobalStiffnessU is TimoshenkoGlobalStiffness with a Measured for each input.
func TimoshenkoGlobalStiffnessU(e, g, a, aShear, i, s0, s1, t0, t1 Measured) ([6][6]Uncertain, error) {
	v, s := splitMeasured(e, g, a, aShear, i, s0, s1, t0, t1)
	return TimoshenkoGlobalStiffnessPropagate(v, s, nil)
}

// GlobalStiffness3Propagate is the slice form of GlobalStiffness3U:
// [e, g, area, iy, iz, j, s0, s1, s2, t0, t1, t2, u0, u1, u2] (up is u). The result is row by row.
func GlobalStiffness3Propagate(values, stdDev []float64, corr [][]float64) ([12][12]Uncertain, error) {
	var out [12][12]Uncertain
	names := []string{"e", "g", "area", "iy", "iz", "j", "s0", "s1", "s2", "t0", "t1", "t2", "u0", "u1", "u2"}
	lim := map[int]limit{}
	for k := 0; k < 6; k++ {
		lim[k] = positive()
	}
	flat, err := runFlat(names, limitsOf(15, lim), values, stdDev, corr,
		func() ([]float64, error) {
			k, kerr := GlobalStiffness3(values[0], values[1], values[2], values[3], values[4], values[5],
				[3]float64{values[6], values[7], values[8]}, [3]float64{values[9], values[10], values[11]},
				[3]float64{values[12], values[13], values[14]})
			var f []float64
			for r := range k {
				f = append(f, k[r][:]...)
			}
			return f, kerr
		},
		func(x []dual) []dual {
			m := global3D(x)
			return flat12D(&m)
		})
	if err != nil {
		return out, err
	}
	for k := range flat {
		out[k/12][k%12] = flat[k]
	}
	return out, nil
}

// global3D is T^T k T on dual numbers, with k the local matrix and T the block rotation.
func global3D(x []dual) [12][12]dual {
	n := len(x)
	d := [3]dual{x[9].sub(x[6]), x[10].sub(x[7]), x[11].sub(x[8])}
	l := sqrtD(d[0].mul(d[0]).add(d[1].mul(d[1])).add(d[2].mul(d[2])))
	ax := [3]dual{d[0].div(l), d[1].div(l), d[2].div(l)}
	up := [3]dual{x[12], x[13], x[14]}
	along := up[0].mul(ax[0]).add(up[1].mul(ax[1])).add(up[2].mul(ax[2]))
	var p [3]dual
	for k := range p {
		p[k] = up[k].sub(along.mul(ax[k]))
	}
	height := sqrtD(p[0].mul(p[0]).add(p[1].mul(p[1])).add(p[2].mul(p[2])))
	ay := [3]dual{p[0].div(height), p[1].div(height), p[2].div(height)}
	az := [3]dual{
		ax[1].mul(ay[2]).sub(ax[2].mul(ay[1])),
		ax[2].mul(ay[0]).sub(ax[0].mul(ay[2])),
		ax[0].mul(ay[1]).sub(ax[1].mul(ay[0])),
	}
	r := [3][3]dual{ax, ay, az}
	k := elastic3D(x[0], x[1], x[2], x[3], x[4], x[5], l)
	var half, out [12][12]dual
	for i := range half {
		for q := 0; q < 4; q++ {
			for b := 0; b < 3; b++ {
				s := constant(0, n)
				for a := 0; a < 3; a++ {
					s = s.add(k[i][3*q+a].mul(r[a][b]))
				}
				half[i][3*q+b] = s
			}
		}
	}
	for j := 0; j < 12; j++ {
		for q := 0; q < 4; q++ {
			for b := 0; b < 3; b++ {
				s := constant(0, n)
				for a := 0; a < 3; a++ {
					s = s.add(r[a][b].mul(half[3*q+a][j]))
				}
				out[3*q+b][j] = s
			}
		}
	}
	return out
}

// GlobalStiffness3U is GlobalStiffness3 with a Measured for each input.
func GlobalStiffness3U(e, g, area, iy, iz, j Measured, start, end, up [3]Measured) ([12][12]Uncertain, error) {
	v, s := splitMeasured(e, g, area, iy, iz, j)
	for _, p := range [][3]Measured{start, end, up} {
		pv, ps := splitMeasured(p[0], p[1], p[2])
		v, s = append(v, pv...), append(s, ps...)
	}
	return GlobalStiffness3Propagate(v, s, nil)
}

// LocalLoadPropagate is the slice form of LocalLoadU: [qx, qy, s0, s1, t0, t1].
func LocalLoadPropagate(values, stdDev []float64, corr [][]float64) ([2]Uncertain, error) {
	names := []string{"qx", "qy", "s0", "s1", "t0", "t1"}
	return array2(runFlat(names, limitsOf(6, nil), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := LocalLoad(values[0], values[1], [2]float64{values[2], values[3]}, [2]float64{values[4], values[5]})
			return o[:], err
		},
		func(x []dual) []dual {
			c, s, _ := directionD(x[2], x[3], x[4], x[5])
			return []dual{c.mul(x[0]).add(s.mul(x[1])), c.mul(x[1]).sub(s.mul(x[0]))}
		}))
}

// LocalLoadU is LocalLoad with a Measured for each input.
func LocalLoadU(qx, qy, s0, s1, t0, t1 Measured) ([2]Uncertain, error) {
	v, s := splitMeasured(qx, qy, s0, s1, t0, t1)
	return LocalLoadPropagate(v, s, nil)
}

// ProjectedLoadPropagate is the slice form of ProjectedLoadU: [qy, s0, s1, t0, t1].
func ProjectedLoadPropagate(values, stdDev []float64, corr [][]float64) ([2]Uncertain, error) {
	names := []string{"qy", "s0", "s1", "t0", "t1"}
	return array2(runFlat(names, limitsOf(5, nil), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := ProjectedLoad(values[0], [2]float64{values[1], values[2]}, [2]float64{values[3], values[4]})
			return o[:], err
		},
		func(x []dual) []dual {
			c, s, _ := directionD(x[1], x[2], x[3], x[4])
			w := x[0].mul(absD(c))
			return []dual{s.mul(w), c.mul(w)}
		}))
}

// ProjectedLoadU is ProjectedLoad with a Measured for each input.
func ProjectedLoadU(qy, s0, s1, t0, t1 Measured) ([2]Uncertain, error) {
	v, s := splitMeasured(qy, s0, s1, t0, t1)
	return ProjectedLoadPropagate(v, s, nil)
}

func vec6D(x []dual) [6]dual { return [6]dual{x[0], x[1], x[2], x[3], x[4], x[5]} }

// vec6P is vec6D as a pointer, for callers that avoid a copy of the array.
func vec6P(x []dual) *[6]dual { v := vec6D(x); return &v }

// ReleasedFixedEndPropagate is the slice form of ReleasedFixedEndU: [l, f0, f1, f2, f3, f4, f5].
func ReleasedFixedEndPropagate(values, stdDev []float64, corr [][]float64, release Release) ([6]Uncertain, error) {
	names := []string{"l", "f0", "f1", "f2", "f3", "f4", "f5"}
	return toArray6(runFlat(names, limitsOf(7, map[int]limit{0: positive()}), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := ReleasedFixedEnd(values[0], [6]float64{values[1], values[2], values[3], values[4], values[5], values[6]}, release)
			return o[:], err
		},
		func(x []dual) []dual {
			n := len(x)
			l := x[0]
			f := vec6D(x[1:])
			k := func(v float64) dual { return constant(v, n) }
			th := k(3).div(l.scale(2))
			sub := func(ratio [6]dual, fr dual) {
				for i := range f {
					f[i] = f[i].sub(ratio[i].mul(fr))
				}
			}
			if release == ReleaseStart || release == ReleaseBoth {
				sub([6]dual{k(0), th, k(1), k(0), th.neg(), k(0.5)}, f[2])
				f[2] = k(0)
			}
			if release == ReleaseEnd || release == ReleaseBoth {
				ratio := [6]dual{k(0), th, k(0.5), k(0), th.neg(), k(1)}
				if release == ReleaseBoth {
					inv := k(1).div(l)
					ratio = [6]dual{k(0), inv, k(0), k(0), inv.neg(), k(1)}
				}
				sub(ratio, f[5])
				f[5] = k(0)
			}
			return f[:]
		}))
}

// ReleasedFixedEndU is ReleasedFixedEnd with a Measured for l and each entry of fef.
func ReleasedFixedEndU(l Measured, fef [6]Measured, release Release) ([6]Uncertain, error) {
	v, s := splitMeasured(l)
	fv, fs := splitMeasured(fef[:]...)
	return ReleasedFixedEndPropagate(append(v, fv...), append(s, fs...), nil, release)
}

// SpringFixedEndPropagate is the slice form of SpringFixedEndU: [e, i, l, k1, k2, f0, f1, f2, f3, f4, f5].
func SpringFixedEndPropagate(values, stdDev []float64, corr [][]float64) ([6]Uncertain, error) {
	names := []string{"e", "i", "l", "k1", "k2", "f0", "f1", "f2", "f3", "f4", "f5"}
	return toArray6(runFlat(names, limitsOf(11, map[int]limit{0: positive(), 1: positive(), 2: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SpringFixedEnd(values[0], values[1], values[2], values[3], values[4],
				[6]float64{values[5], values[6], values[7], values[8], values[9], values[10]})
			return o[:], err
		},
		func(x []dual) []dual {
			e, i, l, k1, k2 := x[0], x[1], x[2], x[3], x[4]
			f := vec6D(x[5:])
			one := constant(1, len(x))
			h := e.mul(i.div(l)).scale(2)
			da, dd := h.scale(2).add(k1), h.scale(2).add(k2)
			t := one.sub(h.div(da).mul(h.div(dd)))
			inv := [3]dual{one.div(da).div(t), h.div(da).div(dd).neg().div(t), one.div(dd).div(t)}
			u := inv[0].mul(f[2]).add(inv[1].mul(f[5]))
			v := inv[1].mul(f[2]).add(inv[2].mul(f[5]))
			pt5 := partsD(e, one, i, l)
			k := localMatrixD(&pt5)
			out := make([]dual, 6)
			for n := range out {
				out[n] = f[n].sub(k[n][2].mul(u).add(k[n][5].mul(v)))
			}
			return out
		}))
}

// SpringFixedEndU is SpringFixedEnd with a Measured for each input.
func SpringFixedEndU(e, i, l, k1, k2 Measured, fef [6]Measured) ([6]Uncertain, error) {
	v, s := splitMeasured(e, i, l, k1, k2)
	fv, fs := splitMeasured(fef[:]...)
	return SpringFixedEndPropagate(append(v, fv...), append(s, fs...), nil)
}

func measuredAll(groups ...[]Measured) (v, s []float64) {
	for _, g := range groups {
		gv, gs := splitMeasured(g...)
		v, s = append(v, gv...), append(s, gs...)
	}
	return v, s
}

func nameList(first []string, rest ...string) []string {
	return append(append([]string{}, first...), rest...)
}

var (
	qNames = []string{"q0", "q1", "q2", "q3", "q4", "q5"}
	dNames = []string{"d0", "d1", "d2", "d3", "d4", "d5"}
)

// SectionForcesPropagate is the slice form of SectionForcesU: [q0..q5, w, n, l, x].
func SectionForcesPropagate(values, stdDev []float64, corr [][]float64) ([3]Uncertain, error) {
	return array3(runFlat(nameList(qNames, "w", "n", "l", "x"), limitsOf(10, map[int]limit{8: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionForces(vec6F(values), values[6], values[7], values[8], values[9])
			return o[:], err
		},
		func(x []dual) []dual {
			q, w, n, xs := vec6D(x), x[6], x[7], x[9]
			return []dual{
				q[0].add(n.mul(xs)).neg(), q[1].add(w.mul(xs)),
				xs.mul(q[1].add(w.mul(xs).scale(0.5))).sub(q[2]),
			}
		}))
}

func vec6F(v []float64) [6]float64 { return [6]float64{v[0], v[1], v[2], v[3], v[4], v[5]} }

// SectionForcesU is SectionForces with a Measured for each input.
func SectionForcesU(q [6]Measured, w, n, l, x Measured) ([3]Uncertain, error) {
	v, s := measuredAll(q[:], []Measured{w, n, l, x})
	return SectionForcesPropagate(v, s, nil)
}

// sectionDeflectionD gives [u, v] without a load term for [d0..d5, e, i, w, l, x] as duals.
func sectionDeflectionD(d *[6]dual, e, i, w, l, x dual) []dual {
	xi, eta := x.div(l), l.sub(x).div(l)
	u := d[0].mul(eta).add(d[3].mul(xi))
	sh := shapeD(xi, eta, l)
	t := x.mul(l.sub(x))
	part := w.div(e.scale(24)).div(i).mul(t.mul(t))
	v := sh[0].mul(d[1]).add(sh[1].mul(d[2])).add(sh[2].mul(d[4])).add(sh[3].mul(d[5])).add(part)
	return []dual{u, v}
}

// SectionDeflectionPropagate is the slice form of SectionDeflectionU: [d0..d5, e, i, w, l, x].
func SectionDeflectionPropagate(values, stdDev []float64, corr [][]float64) ([2]Uncertain, error) {
	return array2(runFlat(nameList(dNames, "e", "i", "w", "l", "x"),
		limitsOf(11, map[int]limit{6: positive(), 7: positive(), 9: positive()}), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionDeflection(vec6F(values), values[6], values[7], values[8], values[9], values[10])
			return o[:], err
		},
		func(x []dual) []dual {
			return sectionDeflectionD(vec6P(x), x[6], x[7], x[8], x[9], x[10])
		}))
}

// SectionDeflectionU is SectionDeflection with a Measured for each input.
func SectionDeflectionU(d [6]Measured, e, i, w, l, x Measured) ([2]Uncertain, error) {
	v, s := measuredAll(d[:], []Measured{e, i, w, l, x})
	return SectionDeflectionPropagate(v, s, nil)
}

// SectionForcesPointPropagate is the slice form of SectionForcesPointU: [q0..q5, p, a, l, x].
func SectionForcesPointPropagate(values, stdDev []float64, corr [][]float64) ([3]Uncertain, error) {
	return array3(runFlat(nameList(qNames, "p", "a", "l", "x"), limitsOf(10, map[int]limit{8: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionForcesPoint(vec6F(values), values[6], values[7], values[8], values[9])
			return o[:], err
		},
		func(x []dual) []dual {
			q, p, a, xs := vec6D(x), x[6], x[7], x[9]
			r, mw := constant(0, len(x)), constant(0, len(x))
			if xs.v > a.v {
				r, mw = p, p.mul(xs.sub(a))
			}
			return []dual{q[0].neg(), q[1].add(r), xs.mul(q[1]).sub(q[2]).add(mw)}
		}))
}

// SectionForcesPointU is SectionForcesPoint with a Measured for each input.
func SectionForcesPointU(q [6]Measured, p, a, l, x Measured) ([3]Uncertain, error) {
	v, s := measuredAll(q[:], []Measured{p, a, l, x})
	return SectionForcesPointPropagate(v, s, nil)
}

// SectionForcesLinearPropagate is the slice form of SectionForcesLinearU: [q0..q5, w1, w2, a, b, l, x].
func SectionForcesLinearPropagate(values, stdDev []float64, corr [][]float64) ([3]Uncertain, error) {
	return array3(runFlat(nameList(qNames, "w1", "w2", "a", "b", "l", "x"), limitsOf(12, map[int]limit{10: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionForcesLinear(vec6F(values), values[6], values[7], values[8], values[9], values[10], values[11])
			return o[:], err
		},
		func(x []dual) []dual {
			q, w1, w2, a, b, xs := vec6D(x), x[6], x[7], x[8], x[9], x[11]
			t := constant(0, len(x))
			if xs.v > a.v && xs.v < b.v {
				t = xs.sub(a)
			} else if xs.v >= b.v {
				t = b.sub(a)
			}
			wx := w1.add(w2.sub(w1).mul(t).div(b.sub(a)))
			r := t.mul(w1.add(wx)).scale(0.5)
			mw := t.mul(t).mul(w1.scale(2).add(wx)).scale(1.0 / 6).add(xs.sub(a).sub(t).mul(r))
			return []dual{q[0].neg(), q[1].add(r), xs.mul(q[1]).sub(q[2]).add(mw)}
		}))
}

// SectionForcesLinearU is SectionForcesLinear with a Measured for each input.
func SectionForcesLinearU(q [6]Measured, w1, w2, a, b, l, x Measured) ([3]Uncertain, error) {
	v, s := measuredAll(q[:], []Measured{w1, w2, a, b, l, x})
	return SectionForcesLinearPropagate(v, s, nil)
}

// SectionForcesCouplePropagate is the slice form of SectionForcesCoupleU: [q0..q5, m, a, l, x].
func SectionForcesCouplePropagate(values, stdDev []float64, corr [][]float64) ([3]Uncertain, error) {
	return array3(runFlat(nameList(qNames, "m", "a", "l", "x"), limitsOf(10, map[int]limit{8: positive()}),
		values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionForcesCouple(vec6F(values), values[6], values[7], values[8], values[9])
			return o[:], err
		},
		func(x []dual) []dual {
			q, m, a, xs := vec6D(x), x[6], x[7], x[9]
			mom := xs.mul(q[1]).sub(q[2])
			if xs.v > a.v {
				mom = mom.sub(m)
			}
			return []dual{q[0].neg(), q[1], mom}
		}))
}

// SectionForcesCoupleU is SectionForcesCouple with a Measured for each input.
func SectionForcesCoupleU(q [6]Measured, m, a, l, x Measured) ([3]Uncertain, error) {
	v, s := measuredAll(q[:], []Measured{m, a, l, x})
	return SectionForcesCouplePropagate(v, s, nil)
}

// fefD gives the six fixed-end forces of a Fef*Propagate function as duals of the inputs in
// (chain rule: the gradient of each force is combined with the gradients of the inputs).
func fefD(prop func(v, s []float64, c [][]float64) ([6]Uncertain, error), in ...dual) [6]dual {
	n := len(in[0].d)
	v := make([]float64, len(in))
	for k := range in {
		v[k] = in[k].v
	}
	r, err := prop(v, make([]float64, len(in)), nil)
	if err != nil {
		r = [6]Uncertain{} // toArray6 already returns zeros on error; keep that explicit
	}
	var out [6]dual
	for k := range out {
		out[k] = constant(r[k].Value, n)
		for p := range in {
			if p < len(r[k].Gradient) {
				out[k] = out[k].add(constantGradient(in[p], r[k].Gradient[p]))
			}
		}
		out[k].v = r[k].Value
	}
	return out
}

// constantGradient returns g times the derivatives of a (value 0).
func constantGradient(a dual, g float64) dual {
	d := make([]float64, len(a.d))
	for i := range d {
		d[i] = g * a.d[i]
	}
	return dual{0, d}
}

// deflectionLoadD adds the load term (momentIntegral + extra)/e/i to v at an interior station.
func deflectionLoadD(base []dual, q *[6]dual, e, i, l, x, extra dual) []dual {
	if x.v > 0 && x.v < l.v {
		mi := x.mul(x).mul(q[2].scale(-0.5).add(q[1].mul(x).scale(1.0 / 6)))
		base[1] = base[1].add(mi.add(extra).div(e).div(i))
	}
	return base
}

// SectionDeflectionPointPropagate is the slice form of SectionDeflectionPointU: [d0..d5, e, i, p, a, l, x].
func SectionDeflectionPointPropagate(values, stdDev []float64, corr [][]float64) ([2]Uncertain, error) {
	return array2(runFlat(nameList(dNames, "e", "i", "p", "a", "l", "x"),
		limitsOf(12, map[int]limit{6: positive(), 7: positive(), 10: positive()}), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionDeflectionPoint(vec6F(values), values[6], values[7], values[8], values[9], values[10], values[11])
			return o[:], err
		},
		func(x []dual) []dual {
			e, i, p, a, l, xs := x[6], x[7], x[8], x[9], x[10], x[11]
			base := sectionDeflectionD(vec6P(x), e, i, constant(0, len(x)), l, xs)
			q := fefD(FefPointPropagate, p, a, l)
			z := pastD(xs, a)
			return deflectionLoadD(base, &q, e, i, l, xs, p.mul(z).mul(z).mul(z).scale(1.0/6))
		}))
}

// SectionDeflectionPointU is SectionDeflectionPoint with a Measured for each input.
func SectionDeflectionPointU(d [6]Measured, e, i, p, a, l, x Measured) ([2]Uncertain, error) {
	v, s := measuredAll(d[:], []Measured{e, i, p, a, l, x})
	return SectionDeflectionPointPropagate(v, s, nil)
}

// SectionDeflectionCouplePropagate is the slice form of SectionDeflectionCoupleU: [d0..d5, e, i, m, a, l, x].
func SectionDeflectionCouplePropagate(values, stdDev []float64, corr [][]float64) ([2]Uncertain, error) {
	return array2(runFlat(nameList(dNames, "e", "i", "m", "a", "l", "x"),
		limitsOf(12, map[int]limit{6: positive(), 7: positive(), 10: positive()}), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionDeflectionCouple(vec6F(values), values[6], values[7], values[8], values[9], values[10], values[11])
			return o[:], err
		},
		func(x []dual) []dual {
			e, i, m, a, l, xs := x[6], x[7], x[8], x[9], x[10], x[11]
			base := sectionDeflectionD(vec6P(x), e, i, constant(0, len(x)), l, xs)
			q := fefD(FefCouplePropagate, m, a, l)
			z := pastD(xs, a)
			return deflectionLoadD(base, &q, e, i, l, xs, m.mul(z).mul(z).scale(0.5).neg())
		}))
}

// SectionDeflectionCoupleU is SectionDeflectionCouple with a Measured for each input.
func SectionDeflectionCoupleU(d [6]Measured, e, i, m, a, l, x Measured) ([2]Uncertain, error) {
	v, s := measuredAll(d[:], []Measured{e, i, m, a, l, x})
	return SectionDeflectionCouplePropagate(v, s, nil)
}

// SectionDeflectionLinearPropagate is the slice form of SectionDeflectionLinearU:
// [d0..d5, e, i, w1, w2, a, b, l, x].
func SectionDeflectionLinearPropagate(values, stdDev []float64, corr [][]float64) ([2]Uncertain, error) {
	return array2(runFlat(nameList(dNames, "e", "i", "w1", "w2", "a", "b", "l", "x"),
		limitsOf(14, map[int]limit{6: positive(), 7: positive(), 12: positive()}), values, stdDev, corr,
		func() ([]float64, error) {
			o, err := SectionDeflectionLinear(vec6F(values), values[6], values[7],
				LinearLoad[float64]{W1: values[8], W2: values[9], A: values[10], B: values[11]}, values[12], values[13])
			return o[:], err
		},
		func(x []dual) []dual {
			e, i, w1, w2, a, b, l, xs := x[6], x[7], x[8], x[9], x[10], x[11], x[12], x[13]
			base := sectionDeflectionD(vec6P(x), e, i, constant(0, len(x)), l, xs)
			q := fefD(FefLinearPropagate, w1, w2, a, b, l)
			za, zb := pastD(xs, a), pastD(xs, b)
			slope := w2.sub(w1).div(b.sub(a))
			quartic := func(z, w dual) dual {
				z4 := z.mul(z).mul(z).mul(z)
				return z4.mul(w.scale(1.0 / 24).add(slope.mul(z).scale(1.0 / 120)))
			}
			return deflectionLoadD(base, &q, e, i, l, xs, quartic(za, w1).sub(quartic(zb, w2)))
		}))
}

// SectionDeflectionLinearU is SectionDeflectionLinear with a Measured for each input.
func SectionDeflectionLinearU(d [6]Measured, e, i Measured, w1, w2, a, b, l, x Measured) ([2]Uncertain, error) {
	v, s := measuredAll(d[:], []Measured{e, i, w1, w2, a, b, l, x})
	return SectionDeflectionLinearPropagate(v, s, nil)
}
