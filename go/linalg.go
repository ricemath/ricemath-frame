package frame

// LdltSolve solves A*x=b in place by dense LDL^T, with units satisfying A*x=b.
// n=len(b); a needs n*n row-major entries. Only lower A is read; a becomes
// L below, D on, and L[j,k]*D[k] above its diagonal; b becomes x.
// InvalidInputError names short a; UnstableError identifies the first pivot j
// failing D[j]>1024*epsilon*A[j,j] (including NaN). Errors may overwrite slices.
func LdltSolve[T Float](a, b []T) error {
	n := len(b)
	if n > 0 && n > len(a)/n {
		return invalid("a", "must hold at least n * n values")
	}
	if !allFinite(b) {
		return invalid("b", "must be finite")
	}
	limit := T(1024) * epsilon[T]()
	for j := 0; j < n; j++ {
		d := a[j*n+j]
		for k := 0; k < j; k++ {
			v := T(a[j*n+k] * a[k*n+k])
			a[k*n+j] = v
			d -= T(a[j*n+k] * v)
		}
		pivotOK := d > T(limit*a[j*n+j])
		if !pivotOK {
			return &UnstableError{Dof: j}
		}
		a[j*n+j] = d
		for i := j + 1; i < n; i++ {
			s := a[i*n+j]
			for k := 0; k < j; k++ {
				s -= T(a[i*n+k] * a[k*n+j])
			}
			a[i*n+j] = s / d
		}
	}
	for i := 0; i < n; i++ {
		s := b[i]
		for k := 0; k < i; k++ {
			s -= T(a[i*n+k] * b[k])
		}
		b[i] = s
	}
	for i := n - 1; i >= 0; i-- {
		s := b[i] / a[i*n+i]
		for k := i + 1; k < n; k++ {
			s -= T(a[k*n+i] * b[k])
		}
		b[i] = s
	}
	return solved(b)
}
