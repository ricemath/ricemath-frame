package frame

// checkNonNegative checks that v is finite and at least 0.
func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return invalid(name, "must be finite and at least 0")
}

// shapeFactored returns the Hermite shape values N1..N4 at xi = x/l, eta = (l-x)/l.
func shapeFactored[T Float](xi, eta, l T) [4]T {
	return [4]T{
		(eta * eta) * (1 + 2*xi),
		l * (xi * (eta * eta)),
		(xi * xi) * (fromF64[T](3) - 2*xi),
		-(l * ((xi * xi) * eta)),
	}
}

// gaussLinear integrates the linear load w1 (at a) to w2 (at b) times the shape values
// with three Gauss-Legendre points on [a, b].
func gaussLinear[T Float](w1, w2, a, b, l T) [4]T {
	half := (b - a) / 2
	mid := a + half
	r0 := sqrt(fromF64[T](0.6))
	radius := r0 * half
	endWeight := fromF64[T](5) / fromF64[T](9)
	midWeight := fromF64[T](8) / fromF64[T](9)
	xs := [3]T{mid - radius, mid, mid + radius}
	ws := [3]T{endWeight, midWeight, endWeight}
	ts := [3]T{-r0, 0, r0}
	var acc [4]T
	for p, x := range xs {
		load := T(T(w1+w2)/2) + T(T(T(w2-w1)/2)*ts[p])
		for k, n := range shapeFactored(x/l, (l-x)/l, l) {
			acc[k] = acc[k] + T(ws[p]*T(load*n))
		}
	}
	for k := range acc {
		acc[k] = half * acc[k]
	}
	return acc
}

// FefLinear returns the fixed-end forces [N1, V1, M1, N2, V2, M2] of a transverse load that
// varies linearly from w1 at a to w2 at b: [0, -c0, -c1, 0, -c2, -c3] with c the three-point
// Gauss-Legendre integrals of the load times the Hermite shape functions.
// Units: w1, w2 force/length; a, b, l length; output force and force*length.
// Errors: InvalidInputError for w1, w2 (finite), l (finite, > 0), a (finite, >= 0),
// b (finite, a < b <= l), in that order; NoValueError when an entry is not finite.
func FefLinear[T Float](w1 T, w2 T, a T, b T, l T) ([6]T, error) {
	for _, step := range []error{
		checkFinite("w1", w1), checkFinite("w2", w2), checkPositive("l", l), checkNonNegative("a", a),
	} {
		if step != nil {
			return [6]T{}, step
		}
	}
	if !(isFinite(b) && a < b && b <= l) {
		return [6]T{}, invalid("b", "must be finite, with a < b <= l")
	}
	c := gaussLinear(w1, w2, a, b, l)
	return finish([6]T{0, -c[0], -c[1], 0, -c[2], -c[3]})
}

// FefAxialUniform returns [v, 0, 0, v, 0, 0] with v = -(n*l)/2 for a uniform axial load.
// Units: n force/length, l length; output force.
// Errors: InvalidInputError for n (finite), then l (finite, > 0); NoValueError when an
// entry is not finite.
func FefAxialUniform[T Float](n T, l T) ([6]T, error) {
	if err := checkFinite("n", n); err != nil {
		return [6]T{}, err
	}
	if err := checkPositive("l", l); err != nil {
		return [6]T{}, err
	}
	v := -T(n*l) / 2
	return finish([6]T{v, 0, 0, v, 0, 0})
}

// FefAxialPoint returns [-(p*((l-a)/l)), 0, 0, -(p*(a/l)), 0, 0] for an axial point load p
// at distance a from the start.
// Units: p force, a and l length; output force.
// Errors: InvalidInputError for p (finite), l (finite, > 0), then a (finite, 0 <= a <= l);
// NoValueError when an entry is not finite.
func FefAxialPoint[T Float](p T, a T, l T) ([6]T, error) {
	if err := checkFinite("p", p); err != nil {
		return [6]T{}, err
	}
	if err := checkPositive("l", l); err != nil {
		return [6]T{}, err
	}
	if !(isFinite(a) && a >= 0 && a <= l) {
		return [6]T{}, invalid("a", "must be finite, with 0 <= a <= l")
	}
	return finish([6]T{-T(p * T(T(l-a)/l)), 0, 0, -T(p * T(a/l)), 0, 0})
}
