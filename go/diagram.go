package frame

// firstError returns the first error of the checks, in order, or nil.
func firstError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}

// checkStation checks that x is finite and between 0 and l.
func checkStation[T Float](x, l T) error {
	if !isFinite(x) || x < 0 || x > l {
		return invalid("x", "must be finite and between 0 and l")
	}
	return nil
}

// checkAbove checks that v is finite and at least floor (a not negative), or, when strict,
// finite and greater than floor (b greater than a).
func checkAbove[T Float](name string, v, floor T, strict bool) error {
	if isFinite(v) && (v > floor || (!strict && v >= floor)) {
		return nil
	}
	if strict {
		return invalid(name, "must be finite and greater than a")
	}
	return invalid(name, "must be finite and not negative")
}

// checkLength checks that l is finite, positive and not less than floor.
func checkLength[T Float](l, floor T, name string) error {
	if !isFinite(l) || l <= 0 || l < floor {
		return invalid("l", "must be finite, positive and not less than "+name)
	}
	return nil
}

// SectionForces returns [N, V, M] = [-(N1 + n*x), V1 + w*x, x*(V1 + w*x/2) - M1] at station
// x of a member with uniform loads w (transverse) and n (axial); q holds the start end forces
// [N1, V1, M1] first (q[3..6] are checked but not used).
// Units: forces and w, n consistent (force, force/length); l and x length.
// Errors: InvalidInputError for q, w, n (finite), l (finite, > 0), x (finite, 0 <= x <= l),
// in that order; NoValueError when a result is not finite.
func SectionForces[T Float](q [6]T, w T, n T, l T, x T) ([3]T, error) {
	if err := firstError(checkFinite("q", q[:]...), checkFinite("w", w), checkFinite("n", n),
		checkPositive("l", l), checkStation(x, l)); err != nil {
		return [3]T{}, err
	}
	out := [3]T{-T(q[0] + T(n*x)), T(q[1] + T(w*x)), T(x*T(q[1]+T(T(w*x)/2))) - q[2]}
	return finite3(out)
}

// finite3 returns out, or a NoValueError when an entry is not finite.
func finite3[T Float](out [3]T) ([3]T, error) {
	if err := values(out[:]); err != nil {
		return [3]T{}, err
	}
	return out, nil
}

// finite2 returns out, or a NoValueError when an entry is not finite.
func finite2[T Float](out [2]T) ([2]T, error) {
	if err := values(out[:]); err != nil {
		return [2]T{}, err
	}
	return out, nil
}

// SectionDeflection returns [u, v] at station x: u = u1*eta + u2*xi and v the Hermite
// interpolation N1*v1 + N2*theta1 + N3*v2 + N4*theta2 plus the fixed-fixed uniform-load term
// w/(24*e)/i*(x*(l-x))^2, with xi = x/l and eta = (l-x)/l; d is [u1, v1, theta1, u2, v2, theta2].
// Units: e force/length^2, i length^4, w force/length, l and x length.
// Errors: InvalidInputError for d (finite), e, i (finite, > 0), w (finite), l (finite, > 0),
// x (finite, 0 <= x <= l), in that order; NoValueError when a result is not finite.
func SectionDeflection[T Float](d [6]T, e T, i T, w T, l T, x T) ([2]T, error) {
	if err := firstError(checkFinite("d", d[:]...), checkPositive("e", e), checkPositive("i", i),
		checkFinite("w", w), checkPositive("l", l), checkStation(x, l)); err != nil {
		return [2]T{}, err
	}
	xi, eta := x/l, (l-x)/l
	u := T(d[0]*eta) + T(d[3]*xi)
	n := shapeFactored(xi, eta, l)
	t := x * (l - x)
	part := T(T(w/T(fromF64[T](24)*e))/i) * T(t*t)
	v := T(n[0]*d[1]) + T(n[1]*d[2])
	v = v + T(n[2]*d[4])
	v = v + T(n[3]*d[5])
	v = v + part
	return finite2([2]T{u, v})
}

// SectionForcesPoint returns [N, V, M] = [-N1, V1 + R, x*V1 - M1 + Mw] at station x with a
// transverse point load p at a: R = p and Mw = p*(x - a) when x > a, else 0 (at x = a the
// station is left of the load).
// Units: as SectionForces, p force.
// Errors: InvalidInputError for q, p (finite), a (finite, >= 0), l (finite, > 0, >= a),
// x (finite, 0 <= x <= l), in that order; NoValueError when a result is not finite.
func SectionForcesPoint[T Float](q [6]T, p T, a T, l T, x T) ([3]T, error) {
	if err := firstError(checkFinite("q", q[:]...), checkFinite("p", p), checkAbove("a", a, 0, false),
		checkLength(l, a, "a"), checkStation(x, l)); err != nil {
		return [3]T{}, err
	}
	var r, mw T
	if x > a {
		r, mw = p, T(p*T(x-a))
	}
	return finite3([3]T{-q[0], T(q[1] + r), T(T(T(x*q[1])-q[2]) + mw)})
}

// SectionForcesLinear returns [N, V, M] = [-N1, V1 + R, x*V1 - M1 + Mw] at station x with a
// load from w1 at a to w2 at b. With t = min(x, b) - a (0 when x <= a) and
// wx = w1 + (w2 - w1)*t/(b - a): R = t*(w1 + wx)/2 and Mw = t*t*(2*w1 + wx)/6 + (x - a - t)*R.
// Units: as SectionForces, w1, w2 force/length.
// Errors: InvalidInputError for q, w1, w2 (finite), a (finite, >= 0), b (finite, > a),
// l (finite, > 0, >= b), x (finite, 0 <= x <= l), in that order; NoValueError when a result
// is not finite.
func SectionForcesLinear[T Float](q [6]T, w1 T, w2 T, a T, b T, l T, x T) ([3]T, error) {
	if err := firstError(checkFinite("q", q[:]...), checkFinite("w1", w1), checkFinite("w2", w2),
		checkAbove("a", a, 0, false), checkAbove("b", b, a, true), checkLength(l, b, "b"),
		checkStation(x, l)); err != nil {
		return [3]T{}, err
	}
	t := T(0)
	if x > a && x < b {
		t = x - a
	} else if x >= b {
		t = b - a
	}
	wx := w1 + T(T((w2-w1)*t)/(b-a))
	r := T(t*T(w1+wx)) / 2
	mw := T(T(T(T(t*t)*T(2*w1+wx))/fromF64[T](6)) + T(T(T(x-a)-t)*r))
	return finite3([3]T{-q[0], T(q[1] + r), T(T(T(x*q[1])-q[2]) + mw)})
}

// momentIntegral is the double integral of the unloaded start-end moment, with zero start
// displacement and slope: x*x*(-M1/2 + V1*x/6).
func momentIntegral[T Float](q [6]T, x T) T {
	return T(x*x) * (T(-q[2]/2) + T(T(q[1]*x)/fromF64[T](6)))
}

// past returns x - a when x > a, else 0.
func past[T Float](x, a T) T {
	if x > a {
		return x - a
	}
	return 0
}

// SectionForcesCouple returns [-N1, V1, x*V1 - M1 - m*(x > a)] at station x under a
// counterclockwise couple m at a (at x = a the left value applies).
// Units: as SectionForces, m force*length.
// Errors: InvalidInputError for q, m (finite), l (finite, > 0), a (finite, 0 <= a <= l),
// x (finite, 0 <= x <= l), in that order; NoValueError when a result is not finite.
func SectionForcesCouple[T Float](q [6]T, m T, a T, l T, x T) ([3]T, error) {
	if err := firstError(checkFinite("q", q[:]...), checkFinite("m", m), checkPositive("l", l)); err != nil {
		return [3]T{}, err
	}
	if !(isFinite(a) && a >= 0 && a <= l) {
		return [3]T{}, invalid("a", "must be finite and between 0 and l")
	}
	v, err := SectionForces(q, 0, 0, l, x)
	if err != nil {
		return [3]T{}, err
	}
	if x > a {
		v[2] = v[2] - m
	}
	return finite3(v)
}

// deflectionWith returns the section deflection without load plus the load term of the
// fixed-end forces q at the interior station x: (momentIntegral + extra)/e/i added to v.
func deflectionWith[T Float](d [6]T, e, i, l, x T, q [6]T, extra func(z T) T) ([2]T, error) {
	v, err := SectionDeflection(d, e, i, 0, l, x)
	if err != nil {
		return [2]T{}, err
	}
	if x > 0 && x < l {
		v[1] = v[1] + T(T(T(momentIntegral(q, x)+extra(x))/e)/i)
	}
	return finite2(v)
}

// checkDeflectionInputs checks d, then e, then i.
func checkDeflectionInputs[T Float](d [6]T, e, i T) error {
	return firstError(checkFinite("d", d[:]...), checkPositive("e", e), checkPositive("i", i))
}

// SectionDeflectionPoint returns [u, v] at station x under a transverse point load p at a:
// SectionDeflection with w = 0 plus the double integral of the fixed-end moment divided by e*i.
// Units: as SectionDeflection, p force.
// Errors: InvalidInputError for d, e, i, then the arguments of FefPoint (p, l, a), then x;
// NoValueError when a result is not finite.
func SectionDeflectionPoint[T Float](d [6]T, e T, i T, p T, a T, l T, x T) ([2]T, error) {
	if err := checkDeflectionInputs(d, e, i); err != nil {
		return [2]T{}, err
	}
	q, err := FefPoint(p, a, l)
	if err != nil {
		return [2]T{}, err
	}
	return deflectionWith(d, e, i, l, x, q, func(x T) T {
		z := past(x, a)
		return T(T(T(T(p*z)*z)*z) / fromF64[T](6))
	})
}

// SectionDeflectionCouple returns [u, v] at station x under a counterclockwise couple m at a:
// SectionDeflection with w = 0 plus the double integral of the fixed-end moment (jump -m
// strictly after a) divided by e*i.
// Units: as SectionDeflection, m force*length.
// Errors: InvalidInputError for d, e, i, then the arguments of FefCouple (m, l, a), then x;
// NoValueError when a result is not finite.
func SectionDeflectionCouple[T Float](d [6]T, e T, i T, m T, a T, l T, x T) ([2]T, error) {
	if err := checkDeflectionInputs(d, e, i); err != nil {
		return [2]T{}, err
	}
	q, err := FefCouple(m, a, l)
	if err != nil {
		return [2]T{}, err
	}
	return deflectionWith(d, e, i, l, x, q, func(x T) T {
		z := past(x, a)
		return -T(T(T(m*z)*z) / 2)
	})
}

// LinearLoad is a transverse load that varies linearly from W1 at station A to W2 at station
// B, in local member axes (force/length; A and B length, with 0 <= A < B <= l).
type LinearLoad[T Float] struct{ W1, W2, A, B T }

// SectionDeflectionLinear returns [u, v] at station x under the load, W1 at A to W2 at B:
// SectionDeflection with w = 0 plus the double integral of the fixed-end moment divided by e*i.
// Units: as SectionDeflection, load intensities force/length.
// Errors: InvalidInputError for d, e, i, then the arguments of FefLinear (w1, w2, l, a, b),
// then x; NoValueError when a result is not finite.
func SectionDeflectionLinear[T Float](d [6]T, e T, i T, load LinearLoad[T], l T, x T) ([2]T, error) {
	if err := checkDeflectionInputs(d, e, i); err != nil {
		return [2]T{}, err
	}
	w1, w2, a, b := load.W1, load.W2, load.A, load.B
	q, err := FefLinear(w1, w2, a, b, l)
	if err != nil {
		return [2]T{}, err
	}
	return deflectionWith(d, e, i, l, x, q, func(x T) T {
		za, zb := past(x, a), past(x, b)
		slope := T(w2-w1) / T(b-a)
		quartic := func(z, w T) T {
			zzzz := T(T(T(z*z)*z) * z)
			return T(zzzz * T(T(w/fromF64[T](24))+T(T(slope*z)/fromF64[T](120))))
		}
		return quartic(za, w1) - quartic(zb, w2)
	})
}
