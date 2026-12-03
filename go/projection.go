package frame

// LocalLoad rotates a global load per member length into local axes:
// [c*qx + s*qy, c*qy - s*qx], with c and s the direction cosines from start to end.
// Unit: force per length. The result is [wx, wy] along the local axes.
// Errors: InvalidInputError for nonfinite qx, qy, start, end (in this order) or end equal
// to start; NoValueError for a nonfinite result.
func LocalLoad[T Float](qx, qy T, start, end [2]T) ([2]T, error) {
	var zero [2]T
	if err := checkFinite("qx", qx); err != nil {
		return zero, err
	}
	if err := checkFinite("qy", qy); err != nil {
		return zero, err
	}
	c, s, _, err := direction(start, end)
	if err != nil {
		return zero, err
	}
	out := [2]T{T(c*qx) + T(s*qy), T(c*qy) - T(s*qx)}
	if err := values(out[:]); err != nil {
		return zero, err
	}
	return out, nil
}

// ProjectedLoad converts a vertical load qy per horizontal projected length into local
// components: with w = qy*|c|, the result is [s*w, c*w]. Unit: force per length.
// Errors: InvalidInputError for nonfinite qy, start, end (in this order) or end equal to
// start; NoValueError for a nonfinite result.
func ProjectedLoad[T Float](qy T, start, end [2]T) ([2]T, error) {
	var zero [2]T
	if err := checkFinite("qy", qy); err != nil {
		return zero, err
	}
	c, s, _, err := direction(start, end)
	if err != nil {
		return zero, err
	}
	w := qy * abs(c)
	out := [2]T{s * w, c * w}
	if err := values(out[:]); err != nil {
		return zero, err
	}
	return out, nil
}
