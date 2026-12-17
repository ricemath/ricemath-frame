package frame

// Linear elastic analysis of a space (3-D) frame, with two second-order (P-Delta) methods:
// the Go port of src/frame3d.rs. A node has the degrees of freedom [ux,uy,uz,rx,ry,rz]:
// global index 6*node+j. Local x runs from the start node to the end node, local y lies in
// the plane of x and Up, and z = x cross y. Iz is for bending in the x-y plane, Iy in x-z.
// The element is Euler-Bernoulli with a bar and a St Venant shaft; no shear deformation and
// no warping. Every input is in one consistent unit set.
//
// Sources (source text not read by the author, locators missing): J. S. Przemieniecki,
// "Theory of Matrix Structural Analysis"; S. P. Timoshenko and J. M. Gere, "Theory of
// Elastic Stability".

import "errors"

// Matrix12 is a 12 x 12 member matrix: [u,v,w,rx,ry,rz] of the start end, then the end end.
type Matrix12[T Float] [12][12]T

// Member3 is a prismatic member of a space frame.
// Units: E, G force/length^2; Area length^2; Iy, Iz, J length^4; Up any length.
// Range: the six properties finite and greater than 0; Up not along the member.
// A true Release component carries no force or moment at that local end component.
type Member3[T Float] struct {
	Start, End            int
	E, G, Area, Iy, Iz, J T
	Up                    [3]T
	Release               [12]bool
}

// Support3 is a support of one node: rigid restraints and linear springs.
// Units: Spring force/length (translations) and force*length/radian (rotations).
// Range: Spring finite and not negative; it has no effect on a fixed component.
type Support3[T Float] struct {
	Node   int
	Fixed  [6]bool
	Spring [6]T
}

// NodalLoad3 is a load on one node in global axes [Fx,Fy,Fz,Mx,My,Mz]; force, force*length.
type NodalLoad3[T Float] struct {
	Node int
	Load [6]T
}

// MemberLoad3 holds the fixed-end forces of a load on one member; they act on the member,
// in local axes (force, force*length). Loads of one member add.
type MemberLoad3[T Float] struct {
	Member int
	Fef    [12]T
}

// Frame3 is a space frame: nodes [x,y,z] (lengths), members, supports and loads.
// Range: finite; every index in range; no member of length zero.
type Frame3[T Float] struct {
	Nodes       [][3]T
	Members     []Member3[T]
	Supports    []Support3[T]
	Loads       []NodalLoad3[T]
	MemberLoads []MemberLoad3[T]
}

func dot3[T Float](a, b []T) T {
	var s T
	for i := range a {
		if i < len(b) {
			s += T(a[i] * b[i])
		}
	}
	return s
}

func norm3[T Float](v [3]T) T { return hypot(hypot(v[0], v[1]), v[2]) }

func cross3[T Float](a, b [3]T) [3]T {
	return [3]T{
		T(a[1]*b[2]) - T(a[2]*b[1]),
		T(a[2]*b[0]) - T(a[0]*b[2]),
		T(a[0]*b[1]) - T(a[1]*b[0]),
	}
}

// axes returns the length and the local axes (rows) of a member.
func axes[T Float](start, end, up [3]T) (length T, rows [3][3]T, err error) {
	var none [3][3]T
	for _, c := range []struct {
		name string
		v    [3]T
	}{{"start", start}, {"end", end}, {"up", up}} {
		if err := checkFinite(c.name, c.v[:]...); err != nil {
			return 0, none, err
		}
	}
	d := [3]T{end[0] - start[0], end[1] - start[1], end[2] - start[2]}
	l := norm3(d)
	if checkPositive("end", l) != nil {
		return 0, none, invalid("end", "gives a member of length zero")
	}
	x := [3]T{d[0] / l, d[1] / l, d[2] / l}
	size := norm3(up)
	along := dot3(up[:], x[:])
	p := [3]T{up[0] - T(along*x[0]), up[1] - T(along*x[1]), up[2] - T(along*x[2])}
	height := norm3(p)
	if !isFinite(size) || !isFinite(height) || height <= T(64)*epsilon[T]()*size {
		return 0, none, invalid("up", "must not be zero or along the member")
	}
	y := [3]T{p[0] / height, p[1] / height, p[2] / height}
	return l, [3][3]T{x, y, cross3(x, y)}, nil
}

// Rotation3 gives the local axes of a member as the rows x, y, z of a rotation matrix.
// Units: start, end lengths; up any length; the result has no unit. InvalidInputError for a
// value that is not finite, a length of zero, or up along the member.
func Rotation3[T Float](start, end, up [3]T) ([3][3]T, error) {
	_, r, err := axes(start, end, up)
	return r, err
}

// bending adds a symmetric bending block on the local components [v1,r1,v2,r2]; sign is the
// sign of the coupling of translation and rotation (-1 in the x-z plane).
func bending[T Float](k *Matrix12[T], at [4]int, block [4][4]T, sign T) {
	flip := [4]T{1, sign, 1, sign}
	for a, i := range at {
		for b, j := range at {
			k[i][j] += T(T(flip[a]*flip[b]) * block[a][b])
		}
	}
}

func bendBlock[T Float](a, b, c, d T) [4][4]T {
	return [4][4]T{{a, b, -a, b}, {b, c, -b, d}, {-a, -b, a, -b}, {b, d, -b, c}}
}

func elastic[T Float](e, g, area, iy, iz, j, l T) Matrix12[T] {
	var k Matrix12[T]
	for _, c := range [][3]int{{0, 6, 0}, {3, 9, 1}} {
		s := T(e*area) / l
		if c[2] == 1 {
			s = T(g*j) / l
		}
		k[c[0]][c[0]], k[c[1]][c[1]] = s, s
		k[c[0]][c[1]], k[c[1]][c[0]] = -s, -s
	}
	for _, p := range []struct {
		at      [4]int
		inertia T
		sign    T
	}{{[4]int{1, 5, 7, 11}, iz, 1}, {[4]int{2, 4, 8, 10}, iy, -1}} {
		ei := e * p.inertia
		a, b := T(12)*ei/l/l/l, T(6)*ei/l/l
		c, d := T(4)*ei/l, T(2)*ei/l
		bending(&k, p.at, bendBlock(a, b, c, d), p.sign)
	}
	return k
}

// addGeometric adds the consistent geometric stiffness of the axial force (tension positive).
func addGeometric[T Float](k *Matrix12[T], axial, l T) {
	f := axial / (T(30) * l)
	a, b := T(36)*f, T(3)*l*f
	c, d := T(4)*l*l*f, -l*l*f
	block := bendBlock(a, b, c, d)
	bending(k, [4]int{1, 5, 7, 11}, block, 1)
	bending(k, [4]int{2, 4, 8, 10}, block, -1)
}

func checkSection3[T Float](e, g, area, iy, iz, j T) error {
	for _, c := range []struct {
		name string
		v    T
	}{{"e", e}, {"g", g}, {"area", area}, {"iy", iy}, {"iz", iz}, {"j", j}} {
		if err := checkPositive(c.name, c.v); err != nil {
			return err
		}
	}
	return nil
}

func valuesMatrix[T Float](k *Matrix12[T]) error {
	for i := range k {
		if err := values(k[i][:]); err != nil {
			return err
		}
	}
	return nil
}

// LocalStiffness3 gives the 12 x 12 stiffness matrix of a member in local axes.
// Units: e, g force/length^2; area length^2; iy, iz, j length^4; l length. Range: all finite
// and greater than 0. Order: [u,v,w,rx,ry,rz] of the start end, then of the end end.
// InvalidInputError for a value out of range; NoValueError on overflow.
func LocalStiffness3[T Float](e, g, area, iy, iz, j, l T) (Matrix12[T], error) {
	var none Matrix12[T]
	if err := checkSection3(e, g, area, iy, iz, j); err != nil {
		return none, err
	}
	if err := checkPositive("l", l); err != nil {
		return none, err
	}
	k := elastic(e, g, area, iy, iz, j, l)
	if err := valuesMatrix(&k); err != nil {
		return none, err
	}
	return k, nil
}

// toLocal turns a member vector from global to local axes (the rows of r are the local axes).
func toLocal[T Float](r *[3][3]T, v [12]T) [12]T {
	var out [12]T
	for p := 0; p < 4; p++ {
		for a := 0; a < 3; a++ {
			out[3*p+a] = dot3(r[a][:], v[3*p:3*p+3])
		}
	}
	return out
}

// toGlobal is the transposed rotation of toLocal.
func toGlobal[T Float](r *[3][3]T, v [12]T) [12]T {
	var t [3][3]T
	for i := range t {
		for j := range t[i] {
			t[i][j] = r[j][i]
		}
	}
	return toLocal(&t, v)
}

func transpose12[T Float](k *Matrix12[T]) (t Matrix12[T]) {
	for i := range k {
		for j := range k[i] {
			t[i][j] = k[j][i]
		}
	}
	return t
}

// rotateMatrix returns T^T k T for a symmetric k.
func rotateMatrix[T Float](r *[3][3]T, k *Matrix12[T]) Matrix12[T] {
	var half Matrix12[T]
	for i := range k {
		half[i] = toGlobal(r, k[i])
	}
	t := transpose12(&half)
	for i := range t {
		t[i] = toGlobal(r, t[i])
	}
	return transpose12(&t)
}

// GlobalStiffness3 gives the 12 x 12 stiffness matrix of a member in global axes.
// Units and ranges as LocalStiffness3 and Rotation3.
func GlobalStiffness3[T Float](e, g, area, iy, iz, j T, start, end, up [3]T) (Matrix12[T], error) {
	var none Matrix12[T]
	l, r, err := axes(start, end, up)
	if err != nil {
		return none, err
	}
	local, err := LocalStiffness3(e, g, area, iy, iz, j, l)
	if err != nil {
		return none, err
	}
	k := rotateMatrix(&r, &local)
	if err := valuesMatrix(&k); err != nil {
		return none, err
	}
	return k, nil
}

func (f *Frame3[T]) node(i int) [3]T {
	if i >= 0 && i < len(f.Nodes) {
		return f.Nodes[i]
	}
	return [3]T{}
}

func (f *Frame3[T]) check() error {
	n := len(f.Nodes)
	for _, p := range f.Nodes {
		if err := checkFinite("nodes", p[:]...); err != nil {
			return err
		}
	}
	for _, m := range f.Members {
		if m.Start < 0 || m.End < 0 || m.Start >= n || m.End >= n {
			return invalid("members", "node index out of range")
		}
		if err := checkSection3(m.E, m.G, m.Area, m.Iy, m.Iz, m.J); err != nil {
			return err
		}
		if _, _, err := axes(f.node(m.Start), f.node(m.End), m.Up); err != nil {
			return err
		}
	}
	return f.checkLoads()
}

func (f *Frame3[T]) checkLoads() error {
	n := len(f.Nodes)
	for _, s := range f.Supports {
		ok := s.Node >= 0 && s.Node < n
		for _, v := range s.Spring {
			ok = ok && isFinite(v) && v >= 0
		}
		if !ok {
			return invalid("supports", "bad node index or spring")
		}
	}
	for _, p := range f.Loads {
		if p.Node < 0 || p.Node >= n {
			return invalid("loads", "node index out of range")
		}
		if err := checkFinite("loads", p.Load[:]...); err != nil {
			return err
		}
	}
	for _, q := range f.MemberLoads {
		if q.Member < 0 || q.Member >= len(f.Members) {
			return invalid("member_loads", "member index out of range")
		}
		if err := checkFinite("member_loads", q.Fef[:]...); err != nil {
			return err
		}
	}
	return nil
}

func (f *Frame3[T]) restraint(d int) (fixed bool, spring T) {
	for _, s := range f.Supports {
		if s.Node == d/6 {
			fixed = fixed || s.Fixed[d%6]
			spring += s.Spring[d%6]
		}
	}
	return fixed, spring
}

// free returns the number of the free dof d in the reduced system, or -1 when d is fixed.
func (f *Frame3[T]) free(d int) int {
	if fixed, _ := f.restraint(d); fixed {
		return -1
	}
	count := 0
	for i := 0; i < d; i++ {
		if fixed, _ := f.restraint(i); !fixed {
			count++
		}
	}
	return count
}

func dofs3[T Float](m *Member3[T]) (ds [12]int) {
	for i := range ds {
		node := m.Start
		if i >= 6 {
			node = m.End
		}
		ds[i] = 6*node + i%6
	}
	return ds
}

// parts3 is a member after static condensation of its released components.
type parts3[T Float] struct {
	r   [3][3]T
	k   Matrix12[T]
	fef [12]T
}

func (f *Frame3[T]) parts(i int, m *Member3[T], axial T) (parts3[T], error) {
	l, r, err := axes(f.node(m.Start), f.node(m.End), m.Up)
	if err != nil {
		return parts3[T]{}, err
	}
	k := elastic(m.E, m.G, m.Area, m.Iy, m.Iz, m.J, l)
	original := k
	addGeometric(&k, axial, l)
	var fef [12]T
	for _, q := range f.MemberLoads {
		if q.Member == i {
			for j, x := range q.Fef {
				fef[j] += x
			}
		}
	}
	ds := dofs3(m)
	limit := T(1024) * epsilon[T]()
	for c, on := range m.Release {
		if !on {
			continue
		}
		row := k[c]
		pivot := row[c]
		// NaN fails the test too.
		if pivotOK := pivot > T(limit*original[c][c]); !pivotOK {
			return parts3[T]{}, &UnstableError{Dof: ds[c]}
		}
		force := fef[c]
		for a := range k {
			ratio := row[a] / pivot
			fef[a] -= T(ratio * force)
			for b := range k[a] {
				k[a][b] -= T(ratio * row[b])
			}
		}
		for a := range k {
			k[a][c] = 0
		}
		k[c] = [12]T{}
		fef[c] = 0
	}
	return parts3[T]{r: r, k: k, fef: fef}, nil
}

// forces returns the local end forces k T u + fef.
func (p *parts3[T]) forces(ds *[12]int, u []T) ([12]T, error) {
	var v [12]T
	for i, d := range ds {
		v[i] = frameGet(u, d)
	}
	ul := toLocal(&p.r, v)
	q := p.fef
	for i := range q {
		q[i] += dot3(p.k[i][:], ul[:])
	}
	return q, values(q[:])
}

// assemble builds the reduced matrix and right-hand side of the free dofs.
func (f *Frame3[T]) assemble(axial, matrix, rhs []T) error {
	for i := range f.Members {
		m := &f.Members[i]
		p, err := f.parts(i, m, frameGet(axial, i))
		if err != nil {
			return err
		}
		kg := rotateMatrix(&p.r, &p.k)
		fg := toGlobal(&p.r, p.fef)
		ds := dofs3(m)
		nf := len(rhs)
		for r, d := range ds {
			a := f.free(d)
			if a < 0 {
				continue
			}
			rhs[a] -= fg[r]
			for c, d2 := range ds {
				if b := f.free(d2); b >= 0 {
					matrix[a*nf+b] += kg[r][c]
				}
			}
		}
	}
	for _, p := range f.Loads {
		for j, v := range p.Load {
			if a := f.free(6*p.Node + j); a >= 0 {
				rhs[a] += v
			}
		}
	}
	for d := 0; d < 6*len(f.Nodes); d++ {
		if a := f.free(d); a >= 0 {
			_, spring := f.restraint(d)
			matrix[a*len(rhs)+a] += spring
		}
	}
	return nil
}

// step assembles and solves; it returns the largest change and the largest size of disp.
func (f *Frame3[T]) step(axial, work, disp, react []T) (change, size T, err error) {
	n := 6 * len(f.Nodes)
	nf := 0
	for d := 0; d < n; d++ {
		if fixed, _ := f.restraint(d); !fixed {
			nf++
		}
	}
	matrix, rhs := work[:nf*nf], work[nf*nf:nf*nf+nf]
	clear(matrix)
	clear(rhs)
	if err := f.assemble(axial, matrix, rhs); err != nil {
		return 0, 0, err
	}
	if err := LdltSolve(matrix, rhs); err != nil {
		var u *UnstableError
		if errors.As(err, &u) {
			return 0, 0, &UnstableError{Dof: f.nthFree(u.Dof, n)}
		}
		return 0, 0, err
	}
	for d := range disp {
		var next T
		if a := f.free(d); a >= 0 {
			next = rhs[a]
		}
		if err := values([]T{next}); err != nil {
			return 0, 0, err
		}
		change = max(change, abs(next-disp[d]))
		size = max(size, abs(next))
		disp[d] = next
	}
	return change, size, f.reactions(axial, disp, react)
}

// nthFree returns the global number of the k-th free dof, or n.
func (f *Frame3[T]) nthFree(k, n int) int {
	count := 0
	for d := 0; d < n; d++ {
		if fixed, _ := f.restraint(d); !fixed {
			if count == k {
				return d
			}
			count++
		}
	}
	return n
}

func (f *Frame3[T]) reactions(axial, disp, react []T) error {
	clear(react)
	for i := range f.Members {
		m := &f.Members[i]
		p, err := f.parts(i, m, frameGet(axial, i))
		if err != nil {
			return err
		}
		ds := dofs3(m)
		local, err := p.forces(&ds, disp)
		if err != nil {
			return err
		}
		q := toGlobal(&p.r, local)
		for j, d := range ds {
			react[d] += q[j]
		}
	}
	for _, p := range f.Loads {
		for j, v := range p.Load {
			react[6*p.Node+j] -= v
		}
	}
	for d := range react {
		if fixed, spring := f.restraint(d); !fixed {
			react[d] = -T(spring * disp[d])
		}
		if err := values([]T{react[d]}); err != nil {
			return err
		}
	}
	return nil
}

// Solve3 solves a space frame to first order: displacements and support reactions.
// Units: as the model; disp lengths and radians, react forces and force*length. Range: work
// holds WorkLen(n) values, disp and react hold n = 6*nodes. Member loads are local
// fixed-end forces. InvalidInputError for a bad model or buffer length; UnstableError for a
// mechanism (Dof is global); NoValueError for a result that is not finite.
func Solve3[T Float](frame *Frame3[T], work, disp, react []T) error {
	if err := frame.check(); err != nil {
		return err
	}
	if err := CheckSlices(6*len(frame.Nodes), work, disp, react); err != nil {
		return err
	}
	_, _, err := frame.step(nil, work, disp, react)
	return err
}

// SolvePDeltaGS3 solves to second order by the geometric-stiffness (gs) P-Delta iteration.
// Units: as Solve3; axial force, tension positive; tol no unit. Range: maxIter at least 1;
// tol finite and greater than 0; one axial value per member. The consistent geometric
// stiffness of bending in both planes is added to each member (no torsion term), and the
// axial forces are updated until max|d_new - d_old| <= tol * max|d_new|. It returns the
// number of solves. Errors as Solve3; NoValueError when it does not converge.
func SolvePDeltaGS3[T Float](frame *Frame3[T], maxIter int, tol T, axial, work, disp, react []T) (int, error) {
	if err := frame.check(); err != nil {
		return 0, err
	}
	if maxIter < 1 {
		return 0, invalid("max_iter", "must be at least one")
	}
	if err := checkPositive("tol", tol); err != nil {
		return 0, err
	}
	if len(axial) != len(frame.Members) {
		return 0, invalid("axial", "must hold one value per member")
	}
	if err := CheckSlices(6*len(frame.Nodes), work, disp, react); err != nil {
		return 0, err
	}
	clear(axial)
	clear(disp)
	for iteration := 1; iteration <= maxIter; iteration++ {
		change, size, err := frame.step(axial, work, disp, react)
		if err != nil {
			return 0, err
		}
		for i := range frame.Members {
			m := &frame.Members[i]
			p, err := frame.parts(i, m, axial[i])
			if err != nil {
				return 0, err
			}
			ds := dofs3(m)
			q, err := p.forces(&ds, disp)
			if err != nil {
				return 0, err
			}
			axial[i] = q[6]/2 - q[0]/2
		}
		if change/tol <= size {
			return iteration, nil
		}
	}
	return 0, &NoValueError{Reason: "P-Delta iteration did not converge"}
}

// SolvePDelta3 is the name that the reference tests use for SolvePDeltaGS3.
func SolvePDelta3[T Float](frame *Frame3[T], maxIter int, tol T, axial, work, disp, react []T) (int, error) {
	return SolvePDeltaGS3(frame, maxIter, tol, axial, work, disp, react)
}

// AmplifyPDeltaAF3 amplifies a first-order sway value by the amplified first-order (af)
// P-Delta method: firstOrder / (1 - p / pCr). Units: firstOrder any, the result has the same
// unit; p, pCr force. Range: 0 <= p < pCr, all finite. It is an approximation: use it for a
// sway result only. InvalidInputError for a value out of range; NoValueError on overflow.
func AmplifyPDeltaAF3[T Float](firstOrder, p, pCr T) (T, error) {
	if err := checkFinite("first_order", firstOrder); err != nil {
		return 0, err
	}
	if err := checkPositive("p_cr", pCr); err != nil {
		return 0, err
	}
	if !isFinite(p) || p < 0 || p >= pCr {
		return 0, invalid("p", "must be at least 0 and less than p_cr")
	}
	v := firstOrder / (1 - p/pCr)
	return v, values([]T{v})
}

// MemberEndForces3 gives the local end forces of each member, k T u + fef, to first order.
// Units: force, force*length; they act on the member, in local axes. Range: disp holds
// 6*nodes finite values, out one vector per member. Give the disp of Solve3.
func MemberEndForces3[T Float](frame *Frame3[T], disp []T, out [][12]T) error {
	if err := frame.check(); err != nil {
		return err
	}
	if len(disp) != 6*len(frame.Nodes) {
		return invalid("disp", "must hold one value per degree of freedom")
	}
	if err := checkFinite("disp", disp...); err != nil {
		return err
	}
	if len(out) != len(frame.Members) {
		return invalid("out", "must hold one vector per member")
	}
	for i := range frame.Members {
		m := &frame.Members[i]
		p, err := frame.parts(i, m, 0)
		if err != nil {
			return err
		}
		ds := dofs3(m)
		if out[i], err = p.forces(&ds, disp); err != nil {
			return err
		}
	}
	return nil
}

// Combine3 adds result vectors of load cases, each times its factor (linear superposition).
// Units: each case in one unit set, factors no unit. Range: finite; one factor per case;
// every case as long as out. Valid for first-order results only. The factors are the
// caller's numbers.
func Combine3[T Float](cases [][]T, factors, out []T) error {
	for _, c := range cases {
		if len(c) != len(out) {
			return invalid("cases", "each case must be as long as out")
		}
	}
	for _, c := range cases {
		if err := checkFinite("cases", c...); err != nil {
			return err
		}
	}
	if len(factors) != len(cases) {
		return invalid("factors", "must hold one value per case")
	}
	if err := checkFinite("factors", factors...); err != nil {
		return err
	}
	for i := range out {
		var sum T
		for k, c := range cases {
			sum += T(factors[k] * c[i])
		}
		if err := values([]T{sum}); err != nil {
			return err
		}
		out[i] = sum
	}
	return nil
}
