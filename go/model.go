package frame

import "strconv"

// Bar is an axial truss member with pinned ends. Start and End are node indices;
// E has units force/length^2 and Area has units length^2 (axial rigidity E*Area).
// Truss.Check reports invalid indices, nonpositive values, or coincident ends.
type Bar[T Float] struct {
	// Start and End index distinct nodes.
	Start, End int
	// E is the modulus; Area is the cross-section area.
	E, Area T
}

// Release identifies zero end moments of a frame member; it is dimensionless.
// Its zero value retains both moments. Frame.Check does not validate enum values.
type Release int

const (
	// ReleaseNeither retains both end moments.
	ReleaseNeither Release = iota
	// ReleaseStart sets the start moment to zero.
	ReleaseStart
	// ReleaseEnd sets the end moment to zero.
	ReleaseEnd
	// ReleaseBoth sets both end moments to zero.
	ReleaseBoth
)

// String returns the dimensionless release name, or Release(n) for unknown n.
// It returns no error.
func (r Release) String() string {
	switch r {
	case ReleaseNeither:
		return "Neither"
	case ReleaseStart:
		return "Start"
	case ReleaseEnd:
		return "End"
	case ReleaseBoth:
		return "Both"
	default:
		return "Release(" + strconv.Itoa(int(r)) + ")"
	}
}

// Member is an Euler-Bernoulli frame element between Start and End node indices.
// E has units force/length^2, Area length^2, and Inertia length^4; bending rigidity
// is E*Inertia. Frame.Check reports invalid indices, values, or coincident ends.
type Member[T Float] struct {
	// Start and End index distinct nodes.
	Start, End int
	// E is the modulus, Area the cross-section area, and Inertia its second moment.
	E, Area, Inertia T
	// Release identifies the end moment releases.
	Release Release
}

// Support holds restraints in [x,y,rotation] order at Node. Fix imposes zero
// displacement. Spring relates force or moment to displacement or rotation:
// units force/length for translations and force*length for rotation.
// Check rejects invalid indices, negative/nonfinite springs, springs on fixed
// components, and any rotational restraint for a truss.
type Support[T Float] struct {
	// Node indexes the restrained node.
	Node int
	// Fix selects zero displacements in [x,y,rotation] order.
	Fix [3]bool
	// Spring holds stiffnesses in [x,y,rotation] order; zero means no spring.
	Spring [3]T
}

// NodalLoad holds global [Fx,Fy,Mz] at Node, with force and force*length units.
// Check rejects invalid indices, nonfinite values, and truss moments.
type NodalLoad[T Float] struct {
	// Node indexes the loaded node.
	Node int
	// Force holds global [Fx,Fy,Mz].
	Force [3]T
}

// MemberLoad holds local fixed-end forces [N1,V1,M1,N2,V2,M2] for an unreleased
// member, with force and force*length units. Loads on one member add.
// Frame.Check rejects invalid member indices and nonfinite Fef values.
type MemberLoad[T Float] struct {
	// Member indexes the loaded frame element.
	Member int
	// Fef holds local [N1,V1,M1,N2,V2,M2] before releases.
	Fef [6]T
}

// Truss is a plane axial model. Nodes are [x,y] lengths; global dof=2*node+j.
// Use one consistent unit set. Check reports InvalidInputError in field order.
type Truss[T Float] struct {
	// Nodes holds global [x,y] coordinates.
	Nodes [][2]T
	// Bars holds the axial elements.
	Bars []Bar[T]
	// Supports holds fixed components and springs; duplicate nodes combine.
	Supports []Support[T]
	// Loads holds global nodal forces and moments.
	Loads []NodalLoad[T]
}

// Frame is a plane bending model. Nodes are [x,y] lengths; global dof=3*node+j,
// with components [ux,uy,rz]. Use one consistent unit set.
// Check reports InvalidInputError in field order.
type Frame[T Float] struct {
	// Nodes holds global [x,y] coordinates.
	Nodes [][2]T
	// Members holds the bending elements.
	Members []Member[T]
	// Supports holds fixed components and springs; duplicate nodes combine.
	Supports []Support[T]
	// Loads holds global nodal forces and moments.
	Loads []NodalLoad[T]
	// MemberLoads holds local fixed-end vectors; duplicate member loads add.
	MemberLoads []MemberLoad[T]
}

// WorkLen returns n*(n+1), the dimensionless solver workspace count.
// n must be nonnegative and the product must fit in int; it returns no error.
func WorkLen(n int) int { return n * (n + 1) }

// Dofs returns 2*len(Nodes), a dimensionless count; it returns no error.
func (f Truss[T]) Dofs() int { return 2 * len(f.Nodes) }

// Dofs returns 3*len(Nodes), a dimensionless count; it returns no error.
func (f Frame[T]) Dofs() int { return 3 * len(f.Nodes) }

// Check validates nodes, bars, supports, then loads in one consistent unit set.
// Bar E and Area must be finite and positive. It returns InvalidInputError
// named nodes, bars, supports, or loads at the first invalid field.
// It does not detect mechanisms, which require solving the stiffness equations.
func (f Truss[T]) Check() error {
	if err := checkNodes(f.Nodes); err != nil {
		return err
	}
	for _, b := range f.Bars {
		if err := checkEnds("bars", f.Nodes, b.Start, b.End); err != nil {
			return err
		}
		if err := checkProperties("bars", b.E, b.Area); err != nil {
			return err
		}
		if err := checkLength("bars", f.Nodes, b.Start, b.End); err != nil {
			return err
		}
	}
	if err := checkSupports(f.Supports, len(f.Nodes), 2); err != nil {
		return err
	}
	return checkLoads(f.Loads, len(f.Nodes), 2)
}

// Check validates nodes, members, supports, loads, then member loads in one
// consistent unit set. Member E, Area and Inertia must be finite and positive.
// It returns InvalidInputError named nodes, members, supports, loads, or
// member_loads at the first invalid field. It does not detect mechanisms.
func (f Frame[T]) Check() error {
	if err := checkNodes(f.Nodes); err != nil {
		return err
	}
	for _, m := range f.Members {
		if err := checkEnds("members", f.Nodes, m.Start, m.End); err != nil {
			return err
		}
		if err := checkProperties("members", m.E, m.Area, m.Inertia); err != nil {
			return err
		}
		if err := checkLength("members", f.Nodes, m.Start, m.End); err != nil {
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

// CheckSlices checks len(work)>=n*(n+1), len(disp)==n and len(react)==n in that
// order. Counts are dimensionless; values are not inspected. It returns
// InvalidInputError named work, disp, or react at the first invalid length.
// n has the same nonnegative, representable-product preconditions as WorkLen.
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

func checkEnds[T Float](name string, nodes [][2]T, start, end int) error {
	if start < 0 || end < 0 || start >= len(nodes) || end >= len(nodes) || start == end {
		return invalid(name, "a node index is out of range, or start equals end")
	}
	return nil
}

func checkLength[T Float](name string, nodes [][2]T, start, end int) error {
	if nodes[start] == nodes[end] {
		return invalid(name, "the two end nodes are at one point")
	}
	return nil
}

func checkProperties[T Float](name string, values ...T) error {
	for _, v := range values {
		if !isFinite(v) || v <= 0 {
			return invalid(name, "a value must be finite and greater than 0")
		}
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
