package frame

// The products are written with explicit conversions so that no compiler fuses a multiply
// and an add: the order of operations is the one of the Rust crate.

// condense removes the degree of freedom r from k by static condensation: every entry
// becomes k[x][y] - k[x][r]*(k[r][y]/k[r][r]), and row r and column r become zero.
func condense[T Float](k *[6][6]T, r int) {
	pivot := k[r]
	var column [6]T
	for x := range k {
		column[x] = k[x][r]
	}
	diagonal := pivot[r]
	for x := range k {
		for y := range k[x] {
			value := k[x][y] - T(column[x]*T(pivot[y]/diagonal))
			if x == r || y == r {
				value = 0
			}
			k[x][y] = value
		}
	}
}

// ReleasedLocalStiffness returns the local stiffness matrix of a frame element whose
// end moments are released at the start, the end or both (static condensation of the
// rotation degrees of freedom 2 and 5 of LocalStiffness). Units: one consistent set.
// Errors: InvalidInputError for e, a, i, l (in this order) not finite and positive;
// NoValueError when an entry is not finite.
func ReleasedLocalStiffness[T Float](e, a, i, l T, release Release) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkSection(e, a, i); err != nil {
		return zero, err
	}
	if err := checkPositive("l", l); err != nil {
		return zero, err
	}
	k := localMatrix(parts(e, a, i, l))
	if release == ReleaseStart || release == ReleaseBoth {
		condense(&k, 2)
	}
	if release == ReleaseEnd || release == ReleaseBoth {
		condense(&k, 5)
	}
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}

// timoshenkoParts returns the axial stiffness, 12EI/(l^3(1+phi)), 6EI/(l^2(1+phi)),
// (4+phi)EI/(l(1+phi)) and (2-phi)EI/(l(1+phi)) with phi = 12EI/(G*As*l^2).
func timoshenkoParts[T Float](e, g, a, aShear, i, l T) [5]T {
	axial := e * (a / l)
	phi := (fromF64[T](12) * e * i / g) / aShear / l / l
	d := 1 / (1 + phi)
	ei := e * (i / l)
	q := fromF64[T](12) * ei / l / l * d
	r := fromF64[T](6) * ei / l * d
	h := T((fromF64[T](4) + phi) * ei) * d
	j := T((fromF64[T](2) - phi) * ei) * d
	return [5]T{axial, q, r, h, j}
}

// checkTimoshenko checks e, g, a, aShear and i (finite and greater than 0, in this order).
func checkTimoshenko[T Float](e, g, a, aShear, i T) error {
	for _, c := range []struct {
		name string
		v    T
	}{{"e", e}, {"g", g}, {"a", a}, {"a_shear", aShear}, {"i", i}} {
		if err := checkPositive(c.name, c.v); err != nil {
			return err
		}
	}
	return nil
}

// TimoshenkoLocalStiffness returns the local stiffness matrix of a frame element with
// shear deformation, with phi = 12EI/(G*As*l^2); the bending terms divide by 1+phi.
// Units: one consistent set (e and g in force/area, a and aShear in area, i in length^4).
// Errors: InvalidInputError for e, g, a, aShear, i, l (in this order) not finite and
// positive; NoValueError when an entry is not finite.
func TimoshenkoLocalStiffness[T Float](e, g, a, aShear, i, l T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkTimoshenko(e, g, a, aShear, i); err != nil {
		return zero, err
	}
	if err := checkPositive("l", l); err != nil {
		return zero, err
	}
	t := timoshenkoParts(e, g, a, aShear, i, l)
	k := localMatrix([5]T{t[0], t[1], t[2], t[3], t[4]})
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}

// TimoshenkoGlobalStiffness returns the global stiffness matrix of a frame element with
// shear deformation, from the end points start and end. Units: one consistent set.
// Errors: InvalidInputError for e, g, a, aShear, i (in this order) not finite and positive,
// a nonfinite start or end, or end equal to start; NoValueError when an entry is not finite.
func TimoshenkoGlobalStiffness[T Float](e, g, a, aShear, i T, start, end [2]T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkTimoshenko(e, g, a, aShear, i); err != nil {
		return zero, err
	}
	c, s, l, err := direction(start, end)
	if err != nil {
		return zero, err
	}
	t := timoshenkoParts(e, g, a, aShear, i, l)
	axial, q, gl, h, h2 := t[0], t[1], t[2], t[3], t[4]
	cc, ss, cs := c*c, s*s, c*s
	xx := T(cc*axial) + T(ss*q)
	xy := cs * (axial - q)
	yy := T(ss*axial) + T(cc*q)
	k := globalMatrix(xx, xy, yy, s*gl, c*gl, h, h2)
	if err := checkMatrix6(k); err != nil {
		return zero, err
	}
	return k, nil
}

// subtractRatio returns f - ratio*fr entry by entry.
func subtractRatio[T Float](f, ratio [6]T, fr T) [6]T {
	for n := range f {
		f[n] -= T(ratio[n] * fr)
	}
	return f
}

// ReleasedFixedEnd returns the fixed-end vector fef of a member of length l after the
// release of the end moments (condensation of the entries 2 and 5). Units: force and
// force*length, as fef.
// Errors: InvalidInputError for l not finite and positive, then a nonfinite entry of fef
// (name fef); NoValueError when an entry of the result is not finite.
func ReleasedFixedEnd[T Float](l T, fef [6]T, release Release) ([6]T, error) {
	var zero [6]T
	if err := checkPositive("l", l); err != nil {
		return zero, err
	}
	if err := checkFinite("fef", fef[:]...); err != nil {
		return zero, err
	}
	f := fef
	threeHalf := fromF64[T](3) / (2 * l)
	inv := 1 / l
	if release == ReleaseStart || release == ReleaseBoth {
		f = subtractRatio(f, [6]T{0, threeHalf, 1, 0, -threeHalf, 0.5}, f[2])
		f[2] = 0
	}
	if release == ReleaseEnd || release == ReleaseBoth {
		ratio := [6]T{0, threeHalf, 0.5, 0, -threeHalf, 1}
		if release == ReleaseBoth {
			ratio = [6]T{0, inv, 0, 0, -inv, 1}
		}
		f = subtractRatio(f, ratio, f[5])
		f[5] = 0
	}
	if err := values(f[:]); err != nil {
		return zero, err
	}
	return f, nil
}

// springInverse returns the entries [p, q, r] of the inverse of the 2x2 matrix of the
// end rotations with the springs k1 and k2, for the bending stiffness c = EI/l.
// Errors: InvalidInputError for k1, then k2, not finite and nonnegative.
func springInverse[T Float](c, k1, k2 T) ([3]T, error) {
	for _, s := range []struct {
		name string
		v    T
	}{{"k1", k1}, {"k2", k2}} {
		if !isFinite(s.v) || s.v < 0 {
			return [3]T{}, invalid(s.name, "must be finite and nonnegative")
		}
	}
	h := 2 * c
	a, d := T(2*h)+k1, T(2*h)+k2
	t := 1 - T(T(h/a)*T(h/d))
	return [3]T{T(1/a) / t, -T(T(h/a)/d) / t, T(1/d) / t}, nil
}

// SpringLocalStiffness returns the local stiffness matrix of a frame element with
// rotational springs k1 at the start and k2 at the end (moment per radian; zero is a
// release, a very large value is a rigid joint). Units: one consistent set.
// Errors: InvalidInputError for e, a, i, l (in this order) not finite and positive, then
// k1 and k2 not finite and nonnegative; NoValueError when an entry is not finite.
func SpringLocalStiffness[T Float](e, a, i, l, k1, k2 T) ([6][6]T, error) {
	var zero [6][6]T
	if err := checkSection(e, a, i); err != nil {
		return zero, err
	}
	if err := checkPositive("l", l); err != nil {
		return zero, err
	}
	inv, err := springInverse(e*(i/l), k1, k2)
	if err != nil {
		return zero, err
	}
	p, q, r := inv[0], inv[1], inv[2]
	original := localMatrix(parts(e, a, i, l))
	out := original
	for x := range out {
		for y := range out[x] {
			b, d := original[x], original[y]
			if x > y {
				b, d = d, b
			}
			u := T(b[2] * (T(p*d[2]) + T(q*d[5])))
			v := T(b[5] * (T(q*d[2]) + T(r*d[5])))
			out[x][y] = original[x][y] - (u + v)
		}
	}
	if err := checkMatrix6(out); err != nil {
		return zero, err
	}
	return out, nil
}

// SpringFixedEnd returns the fixed-end vector fef of a member with rotational springs k1
// and k2 after the springs take their share of the end moments. Units: as fef.
// Errors: InvalidInputError for e, i, l (in this order) not finite and positive, then k1
// and k2 not finite and nonnegative, then a nonfinite entry of fef (name fef);
// NoValueError when an entry of the result is not finite.
func SpringFixedEnd[T Float](e, i, l, k1, k2 T, fef [6]T) ([6]T, error) {
	var zero [6]T
	for _, c := range []struct {
		name string
		v    T
	}{{"e", e}, {"i", i}, {"l", l}} {
		if err := checkPositive(c.name, c.v); err != nil {
			return zero, err
		}
	}
	inv, err := springInverse(e*(i/l), k1, k2)
	if err != nil {
		return zero, err
	}
	if err := checkFinite("fef", fef[:]...); err != nil {
		return zero, err
	}
	p, q, r := inv[0], inv[1], inv[2]
	u := T(p*fef[2]) + T(q*fef[5])
	v := T(q*fef[2]) + T(r*fef[5])
	k := localMatrix(parts(e, 1, i, l))
	out := fef
	for n := range out {
		out[n] = fef[n] - (T(k[n][2]*u) + T(k[n][5]*v))
	}
	if err := values(out[:]); err != nil {
		return zero, err
	}
	return out, nil
}
