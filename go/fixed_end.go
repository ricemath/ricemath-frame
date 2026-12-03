package frame

// shape returns the Hermite shape values N1..N4 at xi = x/l, eta = (l-x)/l.
func shape[T Float](xi, eta, l T) [4]T {
	return [4]T{
		eta * eta * (1 + 2*xi),
		l * (xi * (eta * eta)),
		xi * xi * (fromF64[T](3) - 2*xi),
		-(l * (xi * xi * eta)),
	}
}

// gauss integrates the load w times the shape values over [a, b] with three Gauss points.
func gauss[T Float](w, a, b, l T) [4]T {
	half := (b - a) / 2
	mid := a + half
	r := sqrt(fromF64[T](0.6)) * half
	outer := fromF64[T](5) / fromF64[T](9)
	inner := fromF64[T](8) / fromF64[T](9)
	var acc [4]T
	xs := [3]T{mid - r, mid, mid + r}
	ws := [3]T{outer, inner, outer}
	for p, x := range xs {
		for k, n := range shape(x/l, (l-x)/l, l) {
			acc[k] = acc[k] + T(ws[p]*T(w*n))
		}
	}
	for k := range acc {
		acc[k] = half * acc[k]
	}
	return acc
}

// checkPosition checks that a is finite and between 0 and l.
func checkPosition[T Float](a, l T) error {
	if isFinite(a) && a >= 0 && a <= l {
		return nil
	}
	return invalid("a", "must be finite and between 0 and l")
}

// checkLoad checks the load value, then l, then the position a (when position is true).
func checkLoad[T Float](name string, load, a, l T, position bool) error {
	if err := checkFinite(name, load); err != nil {
		return err
	}
	if err := checkPositive("l", l); err != nil {
		return err
	}
	if position {
		return checkPosition(a, l)
	}
	return nil
}

// fef6 returns [0, v1, m1, 0, v2, m2] after the finite check.
func fef6[T Float](v1, m1, v2, m2 T) ([6]T, error) {
	out := [6]T{0, v1, m1, 0, v2, m2}
	if err := values(out[:]); err != nil {
		return [6]T{}, err
	}
	return out, nil
}

// FefUniform returns the fixed-end forces [N1, V1, M1, N2, V2, M2] in local axes of a
// uniform load w (positive along local y) on a member of length l: V = -wl/2, M = wl^2/12.
// Units: force per length, length. Errors: InvalidInputError for w, then l;
// NoValueError for a nonfinite result.
func FefUniform[T Float](w, l T) ([6]T, error) {
	if err := checkLoad("w", w, 0, l, false); err != nil {
		return [6]T{}, err
	}
	wl := w * l
	v := -wl / 2
	m := wl * l / fromF64[T](12)
	return fef6(v, -m, v, m)
}

// FefPartialUniform returns the fixed-end forces of a uniform load w between the distances
// a and b from the start of a member of length l (three-point Gauss-Legendre, exact for
// the cubic). Units: force per length, length. Errors: InvalidInputError for w, l, a, then
// b (a < b <= l); NoValueError for a nonfinite result.
func FefPartialUniform[T Float](w, a, b, l T) ([6]T, error) {
	if err := checkLoad("w", w, a, l, true); err != nil {
		return [6]T{}, err
	}
	if !isFinite(b) || b <= a || b > l {
		return [6]T{}, invalid("b", "must be finite with a < b <= l")
	}
	g := gauss(w, a, b, l)
	return fef6(-g[0], -g[1], -g[2], -g[3])
}

// FefPoint returns the fixed-end forces of a point load p at the distance a from the start
// of a member of length l. Units: force, length. Errors: InvalidInputError for p, l, then
// a (0 <= a <= l); NoValueError for a nonfinite result.
func FefPoint[T Float](p, a, l T) ([6]T, error) {
	if err := checkLoad("p", p, a, l, true); err != nil {
		return [6]T{}, err
	}
	n := shape(a/l, (l-a)/l, l)
	return fef6(-(p * n[0]), -(p * n[1]), -(p * n[2]), -(p * n[3]))
}

// FefCouple returns the fixed-end forces of a counterclockwise couple m at the distance a
// from the start of a member of length l. Units: moment, length. Errors: InvalidInputError
// for m, l, then a (0 <= a <= l); NoValueError for a nonfinite result.
func FefCouple[T Float](m, a, l T) ([6]T, error) {
	if err := checkLoad("m", m, a, l, true); err != nil {
		return [6]T{}, err
	}
	xi := a / l
	eta := (l - a) / l
	c6, c3 := fromF64[T](6), fromF64[T](3)
	d1 := -(c6 * (xi * eta)) / l
	d2 := eta * (1 - c3*xi)
	d3 := c6 * (xi * eta) / l
	d4 := xi * (c3*xi - 2)
	return fef6(-(m * d1), -(m * d2), -(m * d3), -(m * d4))
}
