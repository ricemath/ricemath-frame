package frame

// FefThermal returns the local fixed-end forces [nn, 0, -mm, -nn, 0, mm] of a thermal load,
// with nn = e*a*(alpha*dt) and mm = e*i*(alpha*dtGrad/depth).
//
// Units: e force/length^2, a length^2, i length^4, depth length, alpha 1/temperature,
// dt and dtGrad temperature (dtGrad is top minus bottom, top on the local +y side);
// the result is force and force*length.
//
// Errors: InvalidInputError for e, a, i (finite, > 0), then alpha, dt, dtGrad (finite),
// then depth (finite, > 0), in this order; NoValueError for a result that is not finite.
func FefThermal[T Float](e T, a T, i T, alpha T, dt T, dtGrad T, depth T) ([6]T, error) {
	var zero [6]T
	for _, c := range []error{
		checkPositive("e", e), checkPositive("a", a), checkPositive("i", i),
		checkFinite("alpha", alpha), checkFinite("dt", dt), checkFinite("dt_grad", dtGrad),
		checkPositive("depth", depth),
	} {
		if c != nil {
			return zero, c
		}
	}
	nn := T(T(e*a) * T(alpha*dt))
	mm := T(T(e*i) * T(T(alpha*dtGrad)/depth))
	out := [6]T{nn, 0, -mm, -nn, 0, mm}
	if err := values(out[:]); err != nil {
		return zero, err
	}
	return out, nil
}
