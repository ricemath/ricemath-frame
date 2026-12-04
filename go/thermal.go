package frame

// FefThermal returns [nn,0,-mm,-nn,0,mm], nn=e*a*(alpha*dt), mm=e*i*(alpha*dtGrad/depth).
// Units: e force/length², a length², i length⁴, depth length, alpha inverse temperature, dt/dtGrad temperature (top minus bottom); output force and moment.
// Errors: InvalidInputError for e,a,i (positive finite), alpha,dt,dt_grad (finite),
// depth (positive finite), in that order; NoValueError for nonfinite results.
func FefThermal[T Float](e T, a T, i T, alpha T, dt T, dtGrad T, depth T) (out [6]T, err error) {
	defer frameRecover(func(value error) { err = value })
	frameRequire(checkPositive("e", e))
	frameRequire(checkPositive("a", a))
	frameRequire(checkPositive("i", i))
	frameRequire(checkFinite("alpha", alpha))
	frameRequire(checkFinite("dt", dt))
	frameRequire(checkFinite("dt_grad", dtGrad))
	frameRequire(checkPositive("depth", depth))
	nn := T(T(e*a) * T(alpha*dt))
	mm := T(T(e*i) * T(T(alpha*dtGrad)/depth))
	return finish([6]T{nn, 0, -mm, -nn, 0, mm})
}
