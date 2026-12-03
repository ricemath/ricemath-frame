package frame

import "strconv"

// Bar joins node indices Start and End with axial rigidity E*Area.
// Units: E force/length^2, Area length^2. Truss.Check rejects invalid bars.
type Bar[T Float] struct {
	Start, End int
	E, Area    T
}

// Release identifies zero end moments of a frame member; it is dimensionless.
// Zero retains both moments; Check does not validate enum values.
type Release int

// ReleaseNeither, ReleaseStart, ReleaseEnd and ReleaseBoth release no, start, end or both moments (dimensionless; no errors).
const (
	ReleaseNeither Release = iota
	ReleaseStart
	ReleaseEnd
	ReleaseBoth
)

// String returns the dimensionless release name or Release(n); no errors.
func (r Release) String() string {
	if r >= ReleaseNeither && r <= ReleaseBoth {
		return [...]string{"Neither", "Start", "End", "Both"}[r]
	}
	return "Release(" + strconv.Itoa(int(r)) + ")"
}

// Member joins Start and End with axial rigidity E*Area and bending rigidity E*Inertia.
// Units: E force/length^2, Area length^2, Inertia length^4. Frame.Check rejects invalid members.
type Member[T Float] struct {
	Start, End       int
	E, Area, Inertia T
	Release          Release
}

// Support restrains Node in [x,y,rotation] order: Fix imposes zero displacement;
// Spring multiplies displacement (force/length) or rotation (force*length).
// Check rejects invalid indices or springs, fixed springs, and truss rotation.
type Support[T Float] struct {
	Node   int
	Fix    [3]bool
	Spring [3]T
}

// NodalLoad holds global [Fx,Fy,Mz] (force, force, force*length) at Node.
// Check rejects invalid indices, nonfinite values, and truss moments.
type NodalLoad[T Float] struct {
	Node  int
	Force [3]T
}

// MemberLoad holds local fixed-end forces [N1,V1,M1,N2,V2,M2] for an unreleased
// member, with force and force*length units. Loads on one member add.
// Frame.Check rejects invalid member indices and nonfinite Fef values.
type MemberLoad[T Float] struct {
	Member int
	Fef    [6]T
}

// Truss uses [x,y] lengths and global dof=2*node+j in consistent units.
// Check returns InvalidInputError in field order.
type Truss[T Float] struct {
	Nodes    [][2]T
	Bars     []Bar[T]
	Supports []Support[T]
	Loads    []NodalLoad[T]
}

// Frame uses [x,y] lengths and global dof=3*node+j for [ux,uy,rz] in consistent units.
// Check returns InvalidInputError in field order.
type Frame[T Float] struct {
	Nodes       [][2]T
	Members     []Member[T]
	Supports    []Support[T]
	Loads       []NodalLoad[T]
	MemberLoads []MemberLoad[T]
}

// WorkLen returns n*(n+1), the dimensionless solver workspace count.
// n must be nonnegative and the product must fit in int; it returns no error.
func WorkLen(n int) int { return n * (n + 1) }

// Dofs returns 2*len(Nodes), a dimensionless count; it returns no error.
func (f Truss[T]) Dofs() int { return 2 * len(f.Nodes) }

// Dofs returns 3*len(Nodes), a dimensionless count; it returns no error.
func (f Frame[T]) Dofs() int { return 3 * len(f.Nodes) }

// Check returns InvalidInputError in nodes, bars, supports, loads order.
// E and Area must be finite and positive in consistent units; mechanisms need a solve.
func (f Truss[T]) Check() error {
	if err := checkNodes(f.Nodes); err != nil {
		return err
	}
	for _, b := range f.Bars {
		if err := checkElement("bars", f.Nodes, b.Start, b.End, b.E, b.Area); err != nil {
			return err
		}
	}
	if err := checkSupports(f.Supports, len(f.Nodes), 2); err != nil {
		return err
	}
	return checkLoads(f.Loads, len(f.Nodes), 2)
}

// Check returns InvalidInputError in nodes, members, supports, loads, member_loads order.
// E, Area, Inertia must be finite and positive in consistent units; mechanisms need a solve.
func (f Frame[T]) Check() error {
	if err := checkNodes(f.Nodes); err != nil {
		return err
	}
	for _, m := range f.Members {
		if err := checkElement("members", f.Nodes, m.Start, m.End, m.E, m.Area, m.Inertia); err != nil {
			return err
		}
	}
	if err := checkSupports(f.Supports, len(f.Nodes), 3); err != nil {
		return err
	}
	if err := checkLoads(f.Loads, len(f.Nodes), 3); err != nil {
		return err
	}
	for _, l := range f.MemberLoads {
		if l.Member < 0 || l.Member >= len(f.Members) {
			return invalid("member_loads", "a member index is out of range")
		}
		if err := checkFinite("member_loads", l.Fef[:]...); err != nil {
			return err
		}
	}
	return nil
}

// CheckSlices checks len(work)>=n*(n+1), len(disp)==n, len(react)==n in order.
// Counts are dimensionless; n has WorkLen preconditions. InvalidInputError names
// the first short work or mismatched disp/react; values are not inspected.
func CheckSlices[T any](n int, work, disp, react []T) error {
	if len(work) < WorkLen(n) {
		return invalid("work", "must hold at least n * (n + 1) values")
	}
	if len(disp) != n {
		return invalid("disp", "must hold one value per degree of freedom")
	}
	if len(react) != n {
		return invalid("react", "must hold one value per degree of freedom")
	}
	return nil
}

func checkNodes[T Float](nodes [][2]T) error {
	for _, p := range nodes {
		if !isFinite(p[0]) || !isFinite(p[1]) {
			return invalid("nodes", "every coordinate must be finite")
		}
	}
	return nil
}

func checkElement[T Float](name string, nodes [][2]T, start, end int, properties ...T) error {
	if start < 0 || end < 0 || start >= len(nodes) || end >= len(nodes) || start == end {
		return invalid(name, "a node index is out of range, or start equals end")
	}
	for _, v := range properties {
		if checkPositive(name, v) != nil {
			return invalid(name, "a value must be finite and greater than 0")
		}
	}
	if nodes[start] == nodes[end] {
		return invalid(name, "the two end nodes are at one point")
	}
	return nil
}

func checkSupports[T Float](supports []Support[T], nNodes, dofs int) error {
	for _, s := range supports {
		if s.Node < 0 || s.Node >= nNodes {
			return invalid("supports", "a node index is out of range")
		}
		for j, k := range s.Spring {
			fixed := s.Fix[j]
			if !isFinite(k) || k < 0 || (fixed && k > 0) || (j >= dofs && (fixed || k > 0)) {
				return invalid("supports", "a spring must be finite and at least 0, not on a fixed component, and a truss support has no rotation component")
			}
		}
	}
	return nil
}

func checkLoads[T Float](loads []NodalLoad[T], nNodes, dofs int) error {
	for _, l := range loads {
		if l.Node < 0 || l.Node >= nNodes || checkFinite("loads", l.Force[:]...) != nil || (dofs != 3 && l.Force[2] != 0) {
			return invalid("loads", "a node index is out of range, a value is not finite, or a truss load has a moment")
		}
	}
	return nil
}
