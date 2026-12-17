package frame

// Inclined (skew) roller supports of a plane frame, by rotating the dofs of one node; the port
// of src/inclined.rs. Local x runs along the surface with direction cosines (cos, sin), local y
// is normal, and T = [[c, s, 0], [-s, c, 0], [0, 0, 1]].

func checkAxes[T Float](cos, sin T) error {
	norm := T(cos*cos) + T(sin*sin)
	tol := T(64) * epsilon[T]()
	if isFinite(cos) && isFinite(sin) && abs(norm-1) <= tol {
		return nil
	}
	return invalid("cos", "cos^2 + sin^2 must be 1 within 64 eps")
}

// rot2 applies T to the pair at v[at], v[at+1]; a negated sin gives T^T.
func rot2[T Float](v []T, at int, cos, sin T) {
	x, y := v[at], v[at+1]
	v[at] = T(cos*x) + T(sin*y)
	v[at+1] = T(cos*y) - T(sin*x)
}

// InclinedRotation returns the node rotation matrix T for a surface with the direction cosines
// (cos, sin), which must be finite with cos^2+sin^2 = 1 within 64 eps (InvalidInputError "cos").
func InclinedRotation[T Float](cos, sin T) ([3][3]T, error) {
	if err := checkAxes(cos, sin); err != nil {
		return [3][3]T{}, err
	}
	var z T
	return [3][3]T{{cos, sin, z}, {z - sin, cos, z}, {z, z, 1}}, nil
}

// InclinedRestrain rotates node of the dense symmetric system k (n x n row-major, both
// triangles) and f (n = len(f)) to the inclined axes and fixes the local y dof by elimination.
// Call it after assembly, solve with LdltSolve, then call InclinedRestore. Units: those of k
// and f. InvalidInputError names cos, k (short) or node; then k and f are not changed.
func InclinedRestrain[T Float](k, f []T, node int, cos, sin T) error {
	if err := checkAxes(cos, sin); err != nil {
		return err
	}
	n := len(f)
	if n > 0 && n > len(k)/n {
		return invalid("k", "must hold at least n * n values")
	}
	if node < 0 || node >= n/3 {
		return invalid("node", "must be a node of the system")
	}
	at := 3 * node
	for j := 0; j < n; j++ {
		x, y := k[at*n+j], k[(at+1)*n+j]
		k[at*n+j] = T(cos*x) + T(sin*y)
		k[(at+1)*n+j] = T(cos*y) - T(sin*x)
	}
	for i := 0; i < n; i++ {
		rot2(k, i*n+at, cos, sin)
	}
	rot2(f, at, cos, sin)
	for i := 0; i < n; i++ {
		k[i*n+at+1] = 0
		k[(at+1)*n+i] = 0
	}
	k[(at+1)*(n+1)] = 1
	f[at+1] = 0
	return nil
}

// InclinedRestore rotates the local values of node in v back to global axes (v = T^T v'), in
// the units of v. InvalidInputError names cos or node.
func InclinedRestore[T Float](v []T, node int, cos, sin T) error {
	if err := checkAxes(cos, sin); err != nil {
		return err
	}
	if node < 0 || node >= len(v)/3 {
		return invalid("node", "must be a node of the system")
	}
	var z T
	rot2(v, 3*node, cos, z-sin)
	return nil
}
