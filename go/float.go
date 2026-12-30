package frame

// Float helpers shared by the functions of the package.
//
// Wrappers that give libm bits: abs is exact, and sqrt is correctly rounded (a float32
// square root computed in float64 and rounded once is the correctly rounded float32 value).
// Wrappers that are other algorithms than libm: hypot (the Go algorithm, computed in
// float64 and rounded to T for float32). Results agree with the Rust crate within the
// fixture tolerances.

import "math"

// is32 reports whether T has the precision of float32.
func is32[T Float]() bool {
	one := T(1)
	tiny := T(math.Ldexp(1, -30))
	return one+tiny == one
}

// epsilon returns the distance from 1 to the next larger value of T.
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](math.Ldexp(1, -23))
	}
	return fromF64[T](math.Ldexp(1, -52))
}

// minPositive returns the smallest positive normal value of T.
func minPositive[T Float]() T {
	if is32[T]() {
		return fromF64[T](math.Ldexp(1, -126))
	}
	return fromF64[T](math.Ldexp(1, -1022))
}

// fromF64 returns the value of T nearest to v.
func fromF64[T Float](v float64) T { return T(v) }

// isFinite reports whether x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	v := float64(x)
	return !math.IsInf(v, 0) && !math.IsNaN(v)
}

// abs returns the absolute value of x.
func abs[T Float](x T) T { return T(math.Abs(float64(x))) }

// sqrt returns the square root of x.
func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }

// hypot returns sqrt(x*x + y*y) without overflow of the squares.
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }

func invalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

// checkPositive checks that v is finite and greater than 0.
func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return invalid(name, "must be finite and greater than 0")
}

// checkFinite checks that every value of v is finite.
func checkFinite[T Float](name string, v ...T) error {
	for _, x := range v {
		if !isFinite(x) {
			return invalid(name, "must be finite")
		}
	}
	return nil
}

// values returns a NoValueError when a value of rows is not finite.
func values[T Float](rows ...[]T) error {
	for _, row := range rows {
		for _, x := range row {
			if !isFinite(x) {
				return &NoValueError{Reason: "a result is not a finite value of the type"}
			}
		}
	}
	return nil
}

// allFinite reports whether every value of v is finite.
func allFinite[T Float](v []T) bool {
	for _, x := range v {
		if !isFinite(x) {
			return false
		}
	}
	return true
}

// solved gives an UnstableError at the first value of b that is not finite: an overflow is an error.
func solved[T Float](b []T) error {
	for i, x := range b {
		if !isFinite(x) {
			return &UnstableError{Dof: i}
		}
	}
	return nil
}
