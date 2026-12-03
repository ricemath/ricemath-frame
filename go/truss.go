package frame

import "errors"

// Plane truss analysis. A node has the degrees of freedom ux, uy at the global index
// 2*node+j. Lengths, forces and strains are in consistent units; forces are tension positive.

func trussFixed[T Float](t *Truss[T], d int) bool {
	for _, s := range t.Supports {
		if s.Node == d/2 && s.Fix[d%2] {
			return true
		}
	}
	return false
}

func trussSpring[T Float](t *Truss[T], d int) (sum T) {
	for _, s := range t.Supports {
		if s.Node == d/2 {
			sum += s.Spring[d%2]
		}
	}
	return sum
}

// trussFree returns the number of a free dof among the free dofs, or -1 for a fixed dof.
func trussFree[T Float](t *Truss[T], d int) int {
	if trussFixed(t, d) {
		return -1
	}
	n := 0
	for i := 0; i < d; i++ {
		if !trussFixed(t, i) {
			n++
		}
	}
	return n
}

func trussAdd[T Float](a []T, i int, v T) {
	if i < len(a) {
		a[i] += v
	}
}

func trussDofs(b int, e int) [4]int { return [4]int{2 * b, 2*b + 1, 2 * e, 2*e + 1} }

// trussAxial returns c, s and the axial force of bar b, less e*area*strain when strain != 0.
func trussAxial[T Float](t *Truss[T], b Bar[T], u []T, strain T) (c, s, force T, err error) {
	c, s, l, err := direction(t.Nodes[b.Start], t.Nodes[b.End])
	if err != nil {
		return 0, 0, 0, err
	}
	p := T(b.E * T(b.Area/l))
	dx := T(frameGet(u, 2*b.End) - frameGet(u, 2*b.Start))
	dy := T(frameGet(u, 2*b.End+1) - frameGet(u, 2*b.Start+1))
	force = T(p * (T(c*dx) + T(s*dy)))
	if strain != 0 {
		force = T(force - T(T(b.E*b.Area)*strain))
	}
	return c, s, force, values([]T{c, s, force})
}

// trussAssemble builds the free stiffness matrix k and the right side rhs.
func trussAssemble[T Float](t *Truss[T], strain, prescribed, k, rhs []T) {
	nf := len(rhs)
	for index, b := range t.Bars {
		kg := frameMust(TrussGlobalStiffness(b.E, b.Area, t.Nodes[b.Start], t.Nodes[b.End]))
		dofs := trussDofs(b.Start, b.End)
		var c, s, force T
		if frameGet(strain, index) != 0 {
			c, s, force = frameMust3(trussAxial(t, b, nil, strain[index]))
		}
		loads := [4]T{-T(c * force), -T(s * force), T(c * force), T(s * force)}
		for a, d := range dofs {
			i := trussFree(t, d)
			if i < 0 {
				continue
			}
			if loads[a] != 0 {
				trussAdd(rhs, i, -loads[a])
			}
			for bi, e := range dofs {
				if j := trussFree(t, e); j >= 0 {
					trussAdd(k, i*nf+j, kg[a][bi])
				} else if p := frameGet(prescribed, e); p != 0 {
					trussAdd(rhs, i, -T(kg[a][bi]*p))
				}
			}
		}
	}
	for _, load := range t.Loads {
		for j := 0; j < 2; j++ {
			if i := trussFree(t, 2*load.Node+j); i >= 0 {
				trussAdd(rhs, i, load.Force[j])
			}
		}
	}
	for d := 0; d < t.Dofs(); d++ {
		if i := trussFree(t, d); i >= 0 {
			trussAdd(k, i*nf+i, trussSpring(t, d))
		}
	}
}

func frameMust3[T Float](c, s, f T, err error) (T, T, T) {
	frameRequire(err)
	return c, s, f
}

func trussSolveCore[T Float](t *Truss[T], strain, prescribed, work, disp, react []T) {
	n := t.Dofs()
	nf := 0
	for d := 0; d < n; d++ {
		if !trussFixed(t, d) {
			nf++
		}
	}
	k, rhs := work[:nf*nf], work[nf*nf:nf*nf+nf]
	clear(k)
	clear(rhs)
	trussAssemble(t, strain, prescribed, k, rhs)
	if err := LdltSolve(k, rhs); err != nil {
		var u *UnstableError
		if errors.As(err, &u) {
			free, dof := 0, n
			for d := 0; d < n; d++ {
				if !trussFixed(t, d) {
					if free == u.Dof {
						dof = d
						break
					}
					free++
				}
			}
			err = &UnstableError{Dof: dof}
		}
		frameRequire(err)
	}
	for d := range disp {
		if i := trussFree(t, d); i >= 0 {
			disp[d] = frameGet(rhs, i)
		} else {
			disp[d] = frameGet(prescribed, d)
		}
		frameRequire(values([]T{disp[d]}))
	}
	trussRecover(t, strain, disp, react)
}

func trussRecover[T Float](t *Truss[T], strain, u, r []T) {
	clear(r)
	for index, b := range t.Bars {
		c, s, force := frameMust3(trussAxial(t, b, u, frameGet(strain, index)))
		vals := [4]T{-T(c * force), -T(s * force), T(c * force), T(s * force)}
		for a, d := range trussDofs(b.Start, b.End) {
			if trussFixed(t, d) {
				trussAdd(r, d, vals[a])
			}
		}
	}
	for _, load := range t.Loads {
		for j := 0; j < 2; j++ {
			if d := 2*load.Node + j; trussFixed(t, d) {
				trussAdd(r, d, -load.Force[j])
			}
		}
	}
	for d := range r {
		if !trussFixed(t, d) {
			r[d] = -T(trussSpring(t, d) * frameGet(u, d))
		}
		frameRequire(values([]T{r[d]}))
	}
}

// TrussSolve solves K*u = P for a plane truss and gives the reactions of the supports.
// Units: u in length, react in force (the force that a support applies to its node; of a
// spring -spring*u; of a free dof 0), work holds WorkLen(dofs) values.
// Errors: InvalidInputError (nodes, bars, supports, loads, work, disp, react), UnstableError
// with the global dof of the failed pivot, NoValueError for a result that is not finite.
func TrussSolve[T Float](truss *Truss[T], work []T, disp []T, react []T) (err error) {
	defer frameRecover(&err)
	frameRequire(truss.Check())
	frameRequire(CheckSlices(truss.Dofs(), work, disp, react))
	trussSolveCore(truss, nil, nil, work, disp, react)
	return nil
}

// BarForces gives the axial force p*(c*(u2x-u1x)+s*(u2y-u1y)) of each bar, p = e*(area/l),
// in force units, tension positive. Errors: InvalidInputError (model names, disp, out),
// NoValueError for a result that is not finite.
func BarForces[T Float](truss *Truss[T], disp []T, out []T) (err error) {
	defer frameRecover(&err)
	frameRequire(truss.Check())
	frameAssert(len(disp) == truss.Dofs(), "disp", "must hold one value per degree of freedom")
	frameAssert(len(out) == len(truss.Bars), "out", "must hold one value per bar")
	for i, b := range truss.Bars {
		_, _, out[i] = frameMust3(trussAxial(truss, b, disp, 0))
	}
	return nil
}

func trussCheckStrain[T Float](t *Truss[T], strain []T) {
	frameAssert(len(strain) == len(t.Bars), "strain", "must hold one value per bar")
	frameRequire(checkFinite("strain", strain...))
}

// TrussSolveImposed solves a truss with initial bar strains (dimensionless, positive is
// elongation) and prescribed displacements of fixed dofs (length): Kff*uf = Pf - Kfs*us,
// with equivalent initial-strain loads EA*strain along each bar. Units of disp and react
// as TrussSolve. Errors: InvalidInputError (model names, strain, prescribed, work, disp,
// react), UnstableError, NoValueError. With all strains and settlements 0 it equals TrussSolve.
func TrussSolveImposed[T Float](truss *Truss[T], strain []T, prescribed []T, work []T, disp []T, react []T) (err error) {
	defer frameRecover(&err)
	frameRequire(truss.Check())
	trussCheckStrain(truss, strain)
	frameAssert(len(prescribed) == truss.Dofs(), "prescribed", "must hold one value per dof")
	frameRequire(checkFinite("prescribed", prescribed...))
	zero := true
	for d, v := range prescribed {
		zero = zero && v == 0
		frameAssert(v == 0 || trussFixed(truss, d), "prescribed", "requires fixed components")
	}
	frameRequire(CheckSlices(truss.Dofs(), work, disp, react))
	for _, v := range strain {
		zero = zero && v == 0
	}
	if zero {
		return TrussSolve(truss, work, disp, react)
	}
	trussSolveCore(truss, strain, prescribed, work, disp, react)
	return nil
}

// BarForcesImposed gives the bar forces of BarForces less e*area*strain for each bar with
// an initial strain, in force units. Errors: InvalidInputError (model names, strain, disp,
// out), NoValueError.
func BarForcesImposed[T Float](truss *Truss[T], strain []T, disp []T, out []T) (err error) {
	defer frameRecover(&err)
	frameRequire(truss.Check())
	trussCheckStrain(truss, strain)
	frameRequire(BarForces(truss, disp, out))
	for i, b := range truss.Bars {
		if strain[i] != 0 {
			out[i] = T(out[i] - T(T(b.E*b.Area)*strain[i]))
			frameRequire(values(out[i : i+1]))
		}
	}
	return nil
}
