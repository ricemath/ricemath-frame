package frame

// parts returns [p, q, g, h, h2] = [EA/l, 12EI/l^3, 6EI/l^2, 4EI/l, 2EI/l] (no checks).
// The divisions by l one at a time keep l^3 out of the method.
func parts[T Float](e, a, i, l T) [5]T {
	axial := e * (a / l)
	flex1 := e * (i / l)
	flex2 := flex1 / l
	flex3 := flex2 / l
	c12, c6, c4 := fromF64[T](12), fromF64[T](6), fromF64[T](4)
	return [5]T{axial, c12 * flex3, c6 * flex2, c4 * flex1, 2 * flex1}
}

// localMatrix returns the 6x6 local stiffness from parts (no checks).
func localMatrix[T Float](pt [5]T) [6][6]T {
	p, q, g, h, h2 := pt[0], pt[1], pt[2], pt[3], pt[4]
	return [6][6]T{
		{p, 0, 0, -p, 0, 0},
		{0, q, g, 0, -q, g},
		{0, g, h, 0, -g, h2},
		{-p, 0, 0, p, 0, 0},
		{0, -q, -g, 0, q, -g},
		{0, g, h2, 0, -g, h},
	}
}

// globalMatrix returns the 6x6 global matrix from the entries of the rotated blocks.
func globalMatrix[T Float](xx, xy, yy, sg, cg, h, h2 T) [6][6]T {
	return [6][6]T{
		{xx, xy, -sg, -xx, -xy, -sg},
		{xy, yy, cg, -xy, -yy, cg},
		{-sg, cg, h, sg, -cg, h2},
		{-xx, -xy, sg, xx, xy, sg},
		{-xy, -yy, -cg, xy, yy, -cg},
		{-sg, cg, h2, sg, -cg, h},
	}
}

// checkMatrix6 returns a NoValueError when an entry of k is not finite.
func checkMatrix6[T Float](k [6][6]T) error {
	for _, row := range k {
		if err := values(row[:]); err != nil {
			return err
		}
	}
	return nil
}

// direction checks the end points and returns c, s and l of the element from start to end.
func direction[T Float](start, end [2]T) (c, s, l T, err error) {
	if err := checkFinite("start", start[:]...); err != nil {
		return 0, 0, 0, err
	}
	if err := checkFinite("end", end[:]...); err != nil {
		return 0, 0, 0, err
	}
	dx, dy := end[0]-start[0], end[1]-start[1]
	l = hypot(dx, dy)
	if l <= 0 {
		return 0, 0, 0, invalid("end", "must differ from start")
	}
	return dx / l, dy / l, l, nil
}

// checkSection checks e, a and i (finite and greater than 0, in this order).
func checkSection[T Float](e, a, i T) error {
	if err := checkPositive("e", e); err != nil {
		return err
	}
	if err := checkPositive("a", a); err != nil {
		return err
	}
	return checkPositive("i", i)
}

// LocalStiffness returns the local stiffness matrix of a plane frame element, with
// p = EA/l, q = 12EI/l^3, g = 6EI/l^2, h = 4EI/l, h2 = 2EI/l and the end vector
// [u1, v1, theta1, u2, v2, theta2]. Units: one consistent set (kN, m).
// Errors: InvalidInputError for e, a, i, l (in this order) not finite and positive;
// NoValueError when an entry is not finite.
func LocalStiffness[T Float](e, a, i, l T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkSection(e, a, i); err != nil {
		return zero, err
	}
	if err := checkPositive("l", l); err != nil {
		return zero, err
	}
	k := localMatrix(parts(e, a, i, l))
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}

// GlobalStiffness returns the stiffness matrix of a plane frame element in global axes,
// T^T k T, from the end points start and end. Units: one consistent set (kN, m).
// Errors: InvalidInputError for e, a, i not finite and positive, a nonfinite start or end,
// or end equal to start; NoValueError when an entry is not finite.
func GlobalStiffness[T Float](e, a, i T, start, end [2]T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkSection(e, a, i); err != nil {
		return zero, err
	}
	c, s, l, err := direction(start, end)
	if err != nil {
		return zero, err
	}
	pt := parts(e, a, i, l)
	p, q, g, h, h2 := pt[0], pt[1], pt[2], pt[3], pt[4]
	cc, ss, cs := c*c, s*s, c*s
	xx := T(cc*p) + T(ss*q)
	xy := cs * (p - q)
	yy := T(ss*p) + T(cc*q)
	k := globalMatrix(xx, xy, yy, s*g, c*g, h, h2)
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}

// TrussGlobalStiffness returns the stiffness matrix of a truss bar in global axes,
// [u1, v1, u2, v2], with p = EA/l and entries p*(c*c), p*(c*s), p*(s*s).
// Units: one consistent set (kN, m).
// Errors: InvalidInputError for e or a not finite and positive, a nonfinite start or end,
// or end equal to start; NoValueError when an entry is not finite.
func TrussGlobalStiffness[T Float](e, a T, start, end [2]T) ([4][4]T, error) {
	var zero [4][4]T
	if err := checkPositive("e", e); err != nil {
		return zero, err
	}
	if err := checkPositive("a", a); err != nil {
		return zero, err
	}
	c, s, l, err := direction(start, end)
	if err != nil {
		return zero, err
	}
	p := e * (a / l)
	xx, xy, yy := p*(c*c), p*(c*s), p*(s*s)
	k := [4][4]T{
		{xx, xy, -xx, -xy},
		{xy, yy, -xy, -yy},
		{-xx, -xy, xx, xy},
		{-xy, -yy, xy, yy},
	}
	for _, row := range k {
		if err := values(row[:]); err != nil {
			return zero, err
		}
	}
	return k, nil
}

// LocalGeometricStiffness returns the consistent local geometric stiffness; n is the axial
// force, positive in tension, and l the length. On (v1, theta1, v2, theta2) it is n/(30 l)
// times [[36, 3l, -36, 3l], [3l, 4l^2, -3l, -l^2], [-36, -3l, 36, -3l], [3l, -l^2, -3l, 4l^2]];
// the axial entries are zero. Units: one consistent set.
// Errors: InvalidInputError for nonfinite n, then nonfinite or nonpositive l;
// NoValueError for a nonfinite result.
func LocalGeometricStiffness[T Float](n, l T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkFinite("n", n); err != nil {
		return zero, err
	}
	if err := checkPositive("l", l); err != nil {
		return zero, err
	}
	base := n / fromF64[T](30)
	q := fromF64[T](36) * (base / l)
	g := fromF64[T](3) * base
	h2 := -(l * base)
	h := -fromF64[T](4) * h2
	k := localMatrix([5]T{0, q, g, h, h2})
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}

// GlobalGeometricStiffness returns the global consistent geometric stiffness, T^T kg T;
// n is the axial force, positive in tension. End points follow GlobalStiffness.
// Errors: InvalidInputError for nonfinite n, start, end, then coincident points;
// NoValueError for a nonfinite result or an unrepresentable length.
func GlobalGeometricStiffness[T Float](n T, start, end [2]T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkFinite("n", n); err != nil {
		return zero, err
	}
	c, s, l, err := direction(start, end)
	if err != nil {
		return zero, err
	}
	if valueErr := values([]T{c, s, l}); valueErr != nil {
		return zero, valueErr
	}
	local, err := LocalGeometricStiffness(n, l)
	if err != nil {
		return zero, err
	}
	q, g, h, h2 := local[1][1], local[1][2], local[2][2], local[2][5]
	xx, xy, yy := s*s*q, -(c * s * q), c*c*q
	k := globalMatrix(xx, xy, yy, s*g, c*g, h, h2)
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}
