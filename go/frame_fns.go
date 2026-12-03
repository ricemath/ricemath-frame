package frame

import "errors"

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

func frameFree[T Float](f *Frame[T], d int) int {
	if fixed, _ := frameRestraint(f, d); fixed {
		return -1
	}
	n := 0
	for i := 0; i < d; i++ {
		if fixed, _ := frameRestraint(f, i); !fixed {
			n++
		}
	}
	return n
}

func memberDofs[T Float](m Member[T]) [6]int {
	a, b := 3*m.Start, 3*m.End
	return [6]int{a, a + 1, a + 2, b, b + 1, b + 2}
}

func frameRotate[T Float](v [6]T, c, s T) [6]T {
	return [6]T{T(c*v[0]) + T(s*v[1]), T(c*v[1]) - T(s*v[0]), v[2], T(c*v[3]) + T(s*v[4]), T(c*v[4]) - T(s*v[3]), v[5]}
}

type frameParts[T Float] struct {
	c, s T
	k    [6][6]T
	fef  [6]T
}

func memberParts[T Float](f *Frame[T], i int, m Member[T]) (frameParts[T], error) {
	var p frameParts[T]
	c, s, l, err := direction(f.Nodes[m.Start], f.Nodes[m.End])
	if err != nil {
		return p, err
	}
	p.c, p.s = c, s
	p.k, err = ReleasedLocalStiffness(m.E, m.Area, m.Inertia, l, m.Release)
	if err != nil {
		return p, err
	}
	for _, load := range f.MemberLoads {
		if load.Member == i {
			for j, x := range load.Fef {
				p.fef[j] += x
			}
		}
	}
	if err = values(p.fef[:]); err != nil {
		return p, err
	}
	p.fef, err = ReleasedFixedEnd(l, p.fef, m.Release)
	return p, err
}

// frameMul accumulates every row in ascending column order, without fused products.
func frameMul[T Float](k [6][6]T, v [6]T) (out [6]T) {
	for i, row := range k {
		for j, x := range row {
			out[i] += T(x * v[j])
		}
	}
	return out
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

func frameForces[T Float](p frameParts[T], ds [6]int, u []T) ([6]T, error) {
	var ue [6]T
	for i, d := range ds {
		ue[i] = frameGet(u, d)
	}
	q := frameMul(p.k, frameRotate(ue, p.c, p.s))
	for i := range q {
		q[i] += p.fef[i]
	}
	return finish(q)
}

// FrameSolve solves K*u=P-T^T*fef. Units: length/radians and force/moment.
// Errors: InvalidInputError for model then buffers, UnstableError for a global
// pivot, NoValueError for a nonfinite result.
func FrameSolve[T Float](frame *Frame[T], work, disp, react []T) error {
	return frameCheckedSolve(frame, "", nil, work, disp, react)
}

func frameCheckedSolve[T Float](f *Frame[T], name string, input, work, disp, react []T) error {
	if err := frameInputs(f, name, input, work, disp, react); err != nil {
		return err
	}
	var axial, prescribed []T
	if name == "axial" {
		axial = input
	} else {
		prescribed = input
	}
	_, _, err := frameSolve(f, axial, prescribed, work, disp, react)
	return err
}

func frameInputs[T Float](f *Frame[T], name string, input, work, disp, react []T) error {
	if err := f.Check(); err != nil {
		return err
	}
	if name != "" {
		n := len(f.Members)
		if name == "prescribed" {
			n = f.Dofs()
		}
		if len(input) != n {
			return invalid(name, "must hold one finite value per component")
		}
		if err := checkFinite(name, input...); err != nil {
			return err
		}
		if name == "prescribed" {
			for d, v := range input {
				if fixed, _ := frameRestraint(f, d); v != 0 && !fixed {
					return invalid(name, "requires fixed components")
				}
			}
		}
	}
	return CheckSlices(f.Dofs(), work, disp, react)
}

// frameContribute uses the same member, load and spring traversal for assembly
// (u is nil) and reaction recovery. Each sum retains the Rust accumulation order.
func frameContribute[T Float](f *Frame[T], axial, prescribed, matrix, rhs, u []T) error {
	for i, m := range f.Members {
		p, err := memberParts(f, i, m)
		if err != nil {
			return err
		}
		ds := memberDofs(m)
		q, kg := p.fef, [6][6]T{}
		if u == nil {
			kg = frameGlobal(p)
			if m.Release == ReleaseNeither {
				kg, err = GlobalStiffness(m.E, m.Area, m.Inertia, f.Nodes[m.Start], f.Nodes[m.End])
			}
		} else {
			q, err = frameForces(p, ds, u)
		}
		if err != nil {
			return err
		}
		q = frameRotate(q, p.c, -p.s)
		if frameGet(axial, i) != 0 {
			g, err := GlobalGeometricStiffness(frameGet(axial, i), f.Nodes[m.Start], f.Nodes[m.End])
			if err != nil {
				return err
			}
			frameGeometric(&kg, &q, g, ds, u)
		}
		frameScatter(f, ds, kg, q, prescribed, matrix, rhs, u != nil)
	}
	for _, load := range f.Loads {
		for j, v := range load.Force {
			d := 3*load.Node + j
			if a := frameFree(f, d); u == nil && a >= 0 {
				rhs[a] += v
			} else if u != nil && a < 0 {
				rhs[d] -= v
			}
		}
	}
	for d := 0; d < f.Dofs(); d++ {
		if a := frameFree(f, d); a >= 0 {
			_, spring := frameRestraint(f, d)
			if u == nil {
				matrix[a*len(rhs)+a] += spring
			} else {
				rhs[d] = -T(spring * u[d])
			}
		}
	}
	return values(rhs)
}
func frameGeometric[T Float](kg *[6][6]T, q *[6]T, g [6][6]T, ds [6]int, u []T) {
	for i, row := range g {
		sum := T(0)
		for j, x := range row {
			if u == nil {
				kg[i][j] += x
			} else {
				sum += T(x * u[ds[j]])
			}
		}
		if u != nil {
			q[i] += sum
		}
	}
}
func frameScatter[T Float](f *Frame[T], ds [6]int, kg [6][6]T, q [6]T, prescribed, matrix, rhs []T, recoverForces bool) {
	for j, d := range ds {
		a := frameFree(f, d)
		if recoverForces {
			if a < 0 {
				rhs[d] += q[j]
			}
		} else if a >= 0 {
			rhs[a] -= q[j]
			for k, d2 := range ds {
				if b := frameFree(f, d2); b >= 0 {
					matrix[a*len(rhs)+b] += kg[j][k]
				} else if frameGet(prescribed, d2) != 0 {
					rhs[a] -= T(kg[j][k] * prescribed[d2])
				}
			}
		}
	}
}

func frameSolve[T Float](f *Frame[T], axial, prescribed, work, disp, react []T) (change, norm T, err error) {
	nf := 0
	for d := 0; d < f.Dofs(); d++ {
		if fixed, _ := frameRestraint(f, d); !fixed {
			nf++
		}
	}
	matrix, rhs := work[:nf*nf], work[nf*nf:nf*nf+nf]
	clear(matrix)
	clear(rhs)
	if err = frameContribute(f, axial, prescribed, matrix, rhs, nil); err != nil {
		return change, norm, err
	}
	if err = LdltSolve(matrix, rhs); err != nil {
		var unstable *UnstableError
		if errors.As(err, &unstable) {
			for d := 0; d < f.Dofs(); d++ {
				if frameFree(f, d) == unstable.Dof {
					return change, norm, &UnstableError{Dof: d}
				}
			}
		}
		return change, norm, err
	}
	for d, old := range disp {
		next := frameGet(prescribed, d)
		if a := frameFree(f, d); a >= 0 {
			next = rhs[a]
		}
		if delta := abs(next - old); delta > change {
			change = delta
		}
		if abs(next) > norm {
			norm = abs(next)
		}
		disp[d] = next
		if err = values(disp[d : d+1]); err != nil {
			return change, norm, err
		}
	}
	clear(react)
	err = frameContribute(f, axial, nil, nil, react, disp)
	return change, norm, err
}

func frameEach[T Float](f *Frame[T], disp []T, visit func(int, frameParts[T], [6]T) error) error {
	for i, m := range f.Members {
		p, err := memberParts(f, i, m)
		if err != nil {
			return err
		}
		q, err := frameForces(p, memberDofs(m), disp)
		if err != nil {
			return err
		}
		if err := visit(i, p, q); err != nil {
			return err
		}
	}
	return nil
}

// MemberEndForces recovers local q=k*T*u+fef in [N1,V1,M1,N2,V2,M2] order.
// Units: axial/shear force and bending moment; disp uses length and radians.
// Errors: InvalidInputError for model, disp length, out length in order;
// NoValueError for nonfinite results.
func MemberEndForces[T Float](frame *Frame[T], disp []T, out [][6]T) error {
	if err := frame.Check(); err != nil {
		return err
	}
	if len(disp) != frame.Dofs() {
		return invalid("disp", "must hold one value per degree of freedom")
	}
	if len(out) != len(frame.Members) {
		return invalid("out", "must hold one vector per member")
	}
	return frameEach(frame, disp, func(i int, _ frameParts[T], q [6]T) error {
		out[i] = q
		return nil
	})
}

// FrameSolveWithAxial solves (K+Kg)*u=P-T^T*fef, axial tension positive.
// Units: force, length/radians, force/moment. Errors: InvalidInputError for
// model, axial, buffers; UnstableError for pivots; NoValueError for overflow.
func FrameSolveWithAxial[T Float](frame *Frame[T], axial, work, disp, react []T) error {
	return frameCheckedSolve(frame, "axial", axial, work, disp, react)
}

func frameUpdateAxial[T Float](f *Frame[T], disp, axial []T) error {
	return frameEach(f, disp, func(i int, _ frameParts[T], q [6]T) error {
		axial[i] = T(q[3]*T(0.5)) - T(q[0]*T(0.5))
		return values(axial[i : i+1])
	})
}

// FrameSolvePDelta iterates from zero, updating axial=(N2-N1)/2 until
// max(abs(u-new minus u-old))/tol <= max(abs(u-new)); returns the solve count.
// Units: consistent force/length, rotations in radians, tol dimensionless.
// Errors: InvalidInputError for model, max_iter, tol, axial, buffers in order;
// UnstableError for a pivot; NoValueError for overflow or no convergence.
// Errors may leave partial outputs; zero load converges in one solve.
func FrameSolvePDelta[T Float](frame *Frame[T], maxIter int, tol T, axial, work, disp, react []T) (int, error) {
	if err := frame.Check(); err != nil {
		return 0, err
	}
	if maxIter < 1 {
		return 0, invalid("max_iter", "must be at least one")
	}
	if err := checkPositive("tol", tol); err != nil {
		return 0, err
	}
	if err := frameInputs(frame, "axial", axial, work, disp, react); err != nil {
		return 0, err
	}
	clear(axial)
	clear(disp)
	for iteration := 1; iteration <= maxIter; iteration++ {
		change, norm, err := frameSolve(frame, axial, nil, work, disp, react)
		if err != nil {
			return 0, err
		}
		if err = frameUpdateAxial(frame, disp, axial); err != nil {
			return 0, err
		}
		if change/tol <= norm {
			return iteration, nil
		}
	}
	return 0, &NoValueError{Reason: "P-Delta iteration did not converge"}
}

// FrameSolvePrescribed solves Kff*uf=Pf-T^T*fef-Kfc*uc for fixed prescriptions.
// Units: length/radians and force/moment. Errors: InvalidInputError for model,
// prescribed length/finite/fixed checks then buffers; UnstableError; NoValueError.
func FrameSolvePrescribed[T Float](frame *Frame[T], prescribed, work, disp, react []T) error {
	return frameCheckedSolve(frame, "prescribed", prescribed, work, disp, react)
}
