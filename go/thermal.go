package frame

// FefThermal returns [nn,0,-mm,-nn,0,mm], nn=e*a*(alpha*dt), mm=e*i*(alpha*dtGrad/depth).
// Units: e force/length², a length², i length⁴, depth length, alpha inverse temperature;
// dt and dtGrad temperature (top minus bottom), output force and moment.
// Errors: InvalidInputError for e,a,i (positive finite), alpha,dt,dt_grad (finite),
// depth (positive finite), in that order; NoValueError for nonfinite results.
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
