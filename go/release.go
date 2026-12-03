package frame

// condense removes the degree of freedom r from k by static condensation: every entry
// becomes k[x][y] - k[x][r]*(k[r][y]/k[r][r]), and row r and column r become zero.
func condense[T Float](k *[6][6]T, r int) {
	o := *k
	for x := range k {
		for y := range k[x] {
			k[x][y] = o[x][y] - T(o[x][r]*T(o[r][y]/o[r][r]))
			if x == r || y == r {
				k[x][y] = 0
			}
		}
	}
}

// checkPositives checks that every v is finite and greater than 0, in order, by name.
func checkPositives[T Float](names []string, v ...T) error {
	for n, x := range v {
		if err := checkPositive(names[n], x); err != nil {
			return err
		}
	}
	return nil
}

// finish6 and finish return the result, or the NoValueError of an entry that is not finite.
func finish6[T Float](k [6][6]T) ([6][6]T, error) {
	if err := checkMatrix6(k); err != nil {
		return [6][6]T{}, err
	}
	return k, nil
}

func finish[T Float](f [6]T) ([6]T, error) {
	if err := values(f[:]); err != nil {
		return [6]T{}, err
	}
	return f, nil
}

// ReleasedLocalStiffness returns the local stiffness matrix of a frame element whose
// end moments are released at the start, the end or both (static condensation of the
// rotation degrees of freedom 2 and 5 of LocalStiffness): Kxy - Kxr*Kry/Krr.
// Units: e in force/area, a in area, i in length^4, l in length.
// Errors: InvalidInputError for e, a, i, l (in this order) not finite and positive;
// NoValueError when an entry is not finite.
func ReleasedLocalStiffness[T Float](e, a, i, l T, release Release) ([6][6]T, error) {
	if err := checkPositives([]string{"e", "a", "i", "l"}, e, a, i, l); err != nil {
		return [6][6]T{}, err
	}
	k := localMatrix(parts(e, a, i, l))
	if release == ReleaseStart || release == ReleaseBoth {
		condense(&k, 2)
	}
	if release == ReleaseEnd || release == ReleaseBoth {
		condense(&k, 5)
	}
	return finish6(k)
}

var timoshenkoNames = []string{"e", "g", "a", "a_shear", "i", "l"}

// timoshenkoParts returns the axial stiffness, 12EI/(l^3(1+phi)), 6EI/(l^2(1+phi)),
// (4+phi)EI/(l(1+phi)) and (2-phi)EI/(l(1+phi)) with phi = 12EI/(G*As*l^2).
func timoshenkoParts[T Float](e, g, a, aShear, i, l T) [5]T {
	phi := (fromF64[T](12) * e * i / g) / aShear / l / l
	d := 1 / (1 + phi)
	ei := e * (i / l)
	return [5]T{
		e * (a / l), fromF64[T](12) * ei / l / l * d, fromF64[T](6) * ei / l * d,
		T((fromF64[T](4)+phi)*ei) * d, T((fromF64[T](2)-phi)*ei) * d,
	}
}

// TimoshenkoLocalStiffness returns the local stiffness matrix of a frame element with
// shear deformation, with phi = 12EI/(G*As*l^2); the bending terms divide by 1+phi.
// Units: one consistent set (e and g in force/area, a and aShear in area, i in length^4).
// Errors: InvalidInputError for e, g, a, aShear, i, l (in this order) not finite and
// positive; NoValueError when an entry is not finite.
func TimoshenkoLocalStiffness[T Float](e, g, a, aShear, i, l T) ([6][6]T, error) {
	if err := checkPositives(timoshenkoNames, e, g, a, aShear, i, l); err != nil {
		return [6][6]T{}, err
	}
	return finish6(localMatrix(timoshenkoParts(e, g, a, aShear, i, l)))
}

// TimoshenkoGlobalStiffness returns the global stiffness matrix of a frame element with
// shear deformation, from the end points start and end: T^T k T, where k is
// TimoshenkoLocalStiffness and T rotates global displacements into local axes.
// Units: e and g in force/area, a and aShear in area, i in length^4, points in length.
// Errors: InvalidInputError for e, g, a, aShear, i (in this order) not finite and positive,
// a nonfinite start or end, or end equal to start; NoValueError when an entry is not finite.
func TimoshenkoGlobalStiffness[T Float](e, g, a, aShear, i T, start, end [2]T) ([6][6]T, error) {
	if err := checkPositives(timoshenkoNames, e, g, a, aShear, i); err != nil {
		return [6][6]T{}, err
	}
	c, s, l, err := direction(start, end)
	if err != nil {
		return [6][6]T{}, err
	}
	t := timoshenkoParts(e, g, a, aShear, i, l)
	axial, q := t[0], t[1]
	xx := T(c*c*axial) + T(s*s*q)
	yy := T(s*s*axial) + T(c*c*q)
	return finish6(globalMatrix(xx, (c*s)*(axial-q), yy, s*t[2], c*t[2], t[3], t[4]))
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
// force*length, as fef. Each released rotation r gives f[j] - (Kjr/Krr)*f[r].
// Errors: InvalidInputError for l not finite and positive, then a nonfinite entry of fef
// (name fef); NoValueError when an entry of the result is not finite.
func ReleasedFixedEnd[T Float](l T, fef [6]T, release Release) ([6]T, error) {
	if err := checkPositive("l", l); err != nil {
		return [6]T{}, err
	}
	if err := checkFinite("fef", fef[:]...); err != nil {
		return [6]T{}, err
	}
	f, threeHalf := fef, fromF64[T](3)/(2*l)
	if release == ReleaseStart || release == ReleaseBoth {
		f = subtractRatio(f, [6]T{0, threeHalf, 1, 0, -threeHalf, 0.5}, f[2])
		f[2] = 0
	}
	if release == ReleaseEnd || release == ReleaseBoth {
		ratio := [6]T{0, threeHalf, 0.5, 0, -threeHalf, 1}
		if release == ReleaseBoth {
			ratio = [6]T{0, 1 / l, 0, 0, -1 / l, 1}
		}
		f = subtractRatio(f, ratio, f[5])
		f[5] = 0
	}
	return finish(f)
}

// springInverse returns the entries [p, q, r] of the inverse of the 2x2 matrix of the
// end rotations with the springs k1 and k2, for the bending stiffness c = EI/l.
// Errors: InvalidInputError for k1, then k2, not finite and nonnegative.
func springInverse[T Float](c, k1, k2 T) ([3]T, error) {
	for n, s := range [2]T{k1, k2} {
		if !isFinite(s) || s < 0 {
			return [3]T{}, invalid([2]string{"k1", "k2"}[n], "must be finite and nonnegative")
		}
	}
	h := 2 * c
	a, d := T(2*h)+k1, T(2*h)+k2
	t := 1 - T(T(h/a)*T(h/d))
	return [3]T{T(1/a) / t, -T(T(h/a)/d) / t, T(1/d) / t}, nil
}

// SpringLocalStiffness returns the local stiffness matrix of a frame element with
// rotational springs: K - B*(R+S)^-1*B^T, where B = K[:,[2,5]], R = K[[2,5],[2,5]],
// and S = diag(k1,k2). Springs k1 at the start and k2 at the end (moment per radian; zero is a
// release, a very large value is a rigid joint). Units: one consistent set.
// Errors: InvalidInputError for e, a, i, l (in this order) not finite and positive, then
// k1 and k2 not finite and nonnegative; NoValueError when an entry is not finite.
func SpringLocalStiffness[T Float](e, a, i, l, k1, k2 T) ([6][6]T, error) {
	if err := checkPositives([]string{"e", "a", "i", "l"}, e, a, i, l); err != nil {
		return [6][6]T{}, err
	}
	inv, err := springInverse(e*(i/l), k1, k2)
	if err != nil {
		return [6][6]T{}, err
	}
	original := localMatrix(parts(e, a, i, l))
	out := original
	for x := range out {
		for y := range out[x] {
			b, d := original[x], original[y]
			if x > y {
				b, d = d, b
			}
			u := T(b[2] * (T(inv[0]*d[2]) + T(inv[1]*d[5])))
			v := T(b[5] * (T(inv[1]*d[2]) + T(inv[2]*d[5])))
			out[x][y] = original[x][y] - (u + v)
		}
	}
	return finish6(out)
}

// SpringFixedEnd returns the fixed-end vector fef of a member with rotational springs k1
// and k2: f - B*(R+S)^-1*[f[2],f[5]], using B, R, S from SpringLocalStiffness.
// Units: force and force*length as fef; k1 and k2 in moment per radian.
// Errors: InvalidInputError for e, i, l (in this order) not finite and positive, then k1
// and k2 not finite and nonnegative, then a nonfinite entry of fef (name fef);
// NoValueError when an entry of the result is not finite.
func SpringFixedEnd[T Float](e, i, l, k1, k2 T, fef [6]T) ([6]T, error) {
	if err := checkPositives([]string{"e", "i", "l"}, e, i, l); err != nil {
		return [6]T{}, err
	}
	inv, err := springInverse(e*(i/l), k1, k2)
	if err != nil {
		return [6]T{}, err
	}
	if err := checkFinite("fef", fef[:]...); err != nil {
		return [6]T{}, err
	}
	u := T(inv[0]*fef[2]) + T(inv[1]*fef[5])
	v := T(inv[1]*fef[2]) + T(inv[2]*fef[5])
	k := localMatrix(parts(e, 1, i, l))
	out := fef
	for n := range out {
		out[n] = fef[n] - (T(k[n][2]*u) + T(k[n][5]*v))
	}
	return finish(out)
}
