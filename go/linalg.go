package frame

// LdltSolve solves A*x=b in place using dense LDL^T without pivoting.
// n=len(b); a holds at least n*n row-major entries. Only the lower triangle
// and diagonal are read. On success b holds x; a holds L below the diagonal,
// D on the diagonal, and L[j,k]*D[k] above it. Units satisfy A*x=b.
// It returns InvalidInputError for a short a, or UnstableError at the first
// pivot j that fails D[j] > 1024*epsilon*A[j,j], including NaN pivots.
// Both slices may be partially overwritten on error.
func LdltSolve[T Float](a, b []T) error {
	n := len(b)
	if n > 0 && n > len(a)/n {
		return invalid("a", "must hold at least n * n values")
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
	return nil
}
