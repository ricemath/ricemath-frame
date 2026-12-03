package frame

import "errors"

// frameFailure unwinds only internal solver errors to the public error boundary.
type frameFailure struct{ err error }

func frameRequire(err error) {
	if err != nil {
		panic(frameFailure{err})
	}
}
func frameMust[V any](v V, err error) V { frameRequire(err); return v }
func frameRecover(err *error) {
	if value := recover(); value != nil {
		if failure, ok := value.(frameFailure); ok {
			*err = failure.err
		} else {
			panic(value)
		}
	}
}

func frameGet[T Float](v []T, i int) T {
	if i < len(v) {
		return v[i]
	}
	return 0
}

func frameRestraint[T Float](f *Frame[T], d int) (fixed bool, spring T) {
	for _, s := range f.Supports {
		if s.Node == d/3 {
			fixed = fixed || s.Fix[d%3]
			spring += s.Spring[d%3]
		}
	}
	return fixed, spring
}

func frameRotate[T Float](v [6]T, c, s T) [6]T {
	return [6]T{T(c*v[0]) + T(s*v[1]), T(c*v[1]) - T(s*v[0]), v[2], T(c*v[3]) + T(s*v[4]), T(c*v[4]) - T(s*v[3]), v[5]}
}

func frameMul[T Float](k [6][6]T, v [6]T) (out [6]T) {
	for i, row := range k {
		for j, x := range row {
			out[i] += T(x * v[j])
		}
	}
	return out
}

type frameParts[T Float] struct {
	c, s T
	k    [6][6]T
	fef  [6]T
	ds   [6]int
}

func memberParts[T Float](f *Frame[T], i int) (p frameParts[T]) {
	m := f.Members[i]
	p.ds = [6]int{3 * m.Start, 3*m.Start + 1, 3*m.Start + 2, 3 * m.End, 3*m.End + 1, 3*m.End + 2}
	c, s, l, err := direction(f.Nodes[m.Start], f.Nodes[m.End])
	frameRequire(err)
	p.c, p.s, p.k = c, s, frameMust(ReleasedLocalStiffness(m.E, m.Area, m.Inertia, l, m.Release))
	for _, load := range f.MemberLoads {
		if load.Member == i {
			for j, x := range load.Fef {
				p.fef[j] += x
			}
		}
	}
	frameRequire(values(p.fef[:]))
	p.fef = frameMust(ReleasedFixedEnd(l, p.fef, m.Release))
	return p
}

func (p frameParts[T]) vector(u []T) [6]T {
	return [6]T{frameGet(u, p.ds[0]), frameGet(u, p.ds[1]), frameGet(u, p.ds[2]), frameGet(u, p.ds[3]), frameGet(u, p.ds[4]), frameGet(u, p.ds[5])}
}

func (p frameParts[T]) forces(u []T) [6]T {
	ue := p.vector(u)
	q := frameMul(p.k, frameRotate(ue, p.c, p.s))
	for i := range q {
		q[i] += p.fef[i]
	}
	return frameMust(finish(q))
}

func frameGlobal[T Float](p frameParts[T]) (kg [6][6]T) {
	c, s := p.c, p.s
	t := [6][6]T{{c, s, 0, 0, 0, 0}, {-s, c, 0, 0, 0, 0}, {0, 0, 1, 0, 0, 0}, {0, 0, 0, c, s, 0}, {0, 0, 0, -s, c, 0}, {0, 0, 0, 0, 0, 1}}
	for j := range kg {
		var column [6]T
		for i := range column {
			column[i] = t[i][j]
		}
		kt := frameMul(p.k, column)
		for i := range kg {
			for m := range t {
				kg[i][j] += T(t[m][i] * kt[m])
			}
		}
	}
	return kg
}

func frameAssert(ok bool, name, reason string) {
	if !ok {
		frameRequire(invalid(name, reason))
	}
}

func frameInputs[T Float](f *Frame[T], name string, input, work, disp, react []T) {
	frameRequire(f.Check())
	if name != "" {
		n := len(f.Members)
		if name == "prescribed" {
			n = f.Dofs()
		}
		frameAssert(len(input) == n, name, "must hold one finite value per component")
		frameRequire(checkFinite(name, input...))
		if name == "prescribed" {
			for d, v := range input {
				fixed, _ := frameRestraint(f, d)
				frameAssert(v == 0 || fixed, name, "requires fixed components")
			}
		}
	}
	frameRequire(CheckSlices(f.Dofs(), work, disp, react))
}

// FrameSolve solves K*u=P-T^T*fef; units are length/radians and force/moment.
// Errors: InvalidInputError (model, buffers), UnstableError (global pivot), NoValueError (overflow).
func FrameSolve[T Float](frame *Frame[T], work, disp, react []T) error {
	return frameCheckedSolve(frame, "", nil, work, disp, react)
}

// FrameSolveWithAxial solves (K+Kg)*u=P-T^T*fef, with tension-positive axial forces.
// Units: force, length/radians, force/moment. Errors: InvalidInputError (model, axial, buffers), UnstableError, NoValueError.
func FrameSolveWithAxial[T Float](frame *Frame[T], axial, work, disp, react []T) error {
	return frameCheckedSolve(frame, "axial", axial, work, disp, react)
}

// FrameSolvePrescribed solves Kff*uf=Pf-T^T*fef-Kfc*uc for fixed prescriptions.
// Units: length/radians, force/moment. Errors: InvalidInputError (model, prescribed length/finite/fixed, buffers), UnstableError, NoValueError.
func FrameSolvePrescribed[T Float](frame *Frame[T], prescribed, work, disp, react []T) error {
	return frameCheckedSolve(frame, "prescribed", prescribed, work, disp, react)
}

func frameCheckedSolve[T Float](f *Frame[T], name string, input, work, disp, react []T) (err error) {
	defer frameRecover(&err)
	frameInputs(f, name, input, work, disp, react)
	var axial, prescribed []T
	if name == "axial" {
		axial = input
	} else {
		prescribed = input
	}
	frameSolve(f, axial, prescribed, work, disp, react)
	return nil
}

// frameContribute shares member traversal between assembly and reaction recovery.
func frameContribute[T Float](f *Frame[T], axial, prescribed, matrix, rhs, u []T, index []int) {
	for i, m := range f.Members {
		p := memberParts(f, i)
		q, kg := p.fef, [6][6]T{}
		if u == nil {
			kg = frameGlobal(p)
			if m.Release == ReleaseNeither {
				kg = frameMust(GlobalStiffness(m.E, m.Area, m.Inertia, f.Nodes[m.Start], f.Nodes[m.End]))
			}
		} else {
			q = p.forces(u)
		}
		q = frameRotate(q, p.c, -p.s)
		if frameGet(axial, i) != 0 {
			g := frameMust(GlobalGeometricStiffness(axial[i], f.Nodes[m.Start], f.Nodes[m.End]))
			if u == nil {
				for j, row := range g {
					for k, x := range row {
						kg[j][k] += x
					}
				}
			} else {
				gq := frameMul(g, p.vector(u))
				for j, v := range gq {
					q[j] += v
				}
			}
		}
		frameScatter(p.ds, kg, q, prescribed, matrix, rhs, index, u != nil)
	}
	for _, load := range f.Loads {
		for j, v := range load.Force {
			d := 3*load.Node + j
			if a := index[d]; u == nil && a >= 0 {
				rhs[a] += v
			} else if u != nil && a < 0 {
				rhs[d] -= v
			}
		}
	}
	for d, a := range index {
		if a >= 0 {
			_, spring := frameRestraint(f, d)
			if u == nil {
				matrix[a*len(rhs)+a] += spring
			} else {
				rhs[d] = -T(spring * u[d])
			}
		}
	}
	frameRequire(values(rhs))
}

func frameScatter[T Float](ds [6]int, kg [6][6]T, q [6]T, prescribed, matrix, rhs []T, index []int, recoverForces bool) {
	for j, d := range ds {
		a := index[d]
		if recoverForces {
			if a < 0 {
				rhs[d] += q[j]
			}
		} else if a >= 0 {
			rhs[a] -= q[j]
			for k, d2 := range ds {
				if b := index[d2]; b >= 0 {
					matrix[a*len(rhs)+b] += kg[j][k]
				} else if frameGet(prescribed, d2) != 0 {
					rhs[a] -= T(kg[j][k] * prescribed[d2])
				}
			}
		}
	}
}

func frameSolve[T Float](f *Frame[T], axial, prescribed, work, disp, react []T) (change, norm T) {
	index, free := make([]int, f.Dofs()), []int{}
	for d := range index {
		index[d] = -1
		if fixed, _ := frameRestraint(f, d); !fixed {
			index[d] = len(free)
			free = append(free, d)
		}
	}
	nf := len(free)
	matrix, rhs := work[:nf*nf], work[nf*nf:nf*nf+nf]
	clear(work[:nf*(nf+1)])
	frameContribute(f, axial, prescribed, matrix, rhs, nil, index)
	if err := LdltSolve(matrix, rhs); err != nil {
		var unstable *UnstableError
		if errors.As(err, &unstable) {
			frameRequire(&UnstableError{Dof: free[unstable.Dof]})
		}
		frameRequire(err)
	}
	for d, old := range disp {
		next := frameGet(prescribed, d)
		if a := index[d]; a >= 0 {
			next = rhs[a]
		}
		change, norm, disp[d] = max(change, abs(next-old)), max(norm, abs(next)), next
		frameRequire(values(disp[d : d+1]))
	}
	clear(react)
	frameContribute(f, axial, nil, nil, react, disp, index)
	return change, norm
}

// MemberEndForces recovers q=k*T*u+fef, [N1,V1,M1,N2,V2,M2], in force/moment units.
// Errors: InvalidInputError (model, disp length, out length), NoValueError (nonfinite results).
func MemberEndForces[T Float](frame *Frame[T], disp []T, out [][6]T) (err error) {
	defer frameRecover(&err)
	frameRequire(frame.Check())
	frameAssert(len(disp) == frame.Dofs(), "disp", "must hold one value per degree of freedom")
	frameAssert(len(out) == len(frame.Members), "out", "must hold one vector per member")
	frameEach(frame, disp, func(i int, q [6]T) { out[i] = q })
	return nil
}

func frameEach[T Float](f *Frame[T], disp []T, visit func(int, [6]T)) {
	for i := range f.Members {
		visit(i, memberParts(f, i).forces(disp))
	}
}

// FrameSolvePDelta iterates axial=(N2-N1)/2 until max(abs(du))/tol <= max(abs(u)).
// Units: force, length/radians, dimensionless tol. Errors: InvalidInputError (model, max_iter, tol, axial, buffers), UnstableError, NoValueError (overflow/nonconvergence).
func FrameSolvePDelta[T Float](frame *Frame[T], maxIter int, tol T, axial, work, disp, react []T) (count int, err error) {
	defer frameRecover(&err)
	frameRequire(frame.Check())
	frameAssert(maxIter >= 1, "max_iter", "must be at least one")
	frameRequire(checkPositive("tol", tol))
	frameInputs(frame, "axial", axial, work, disp, react)
	clear(axial)
	clear(disp)
	for iteration := 1; iteration <= maxIter; iteration++ {
		change, norm := frameSolve(frame, axial, nil, work, disp, react)
		frameEach(frame, disp, func(i int, q [6]T) { axial[i] = T(q[3]*T(0.5)) - T(q[0]*T(0.5)); frameRequire(values(axial[i : i+1])) })
		if change/tol <= norm {
			return iteration, nil
		}
	}
	return 0, &NoValueError{Reason: "P-Delta iteration did not converge"}
}
