package frame

// Banded storage and LDL^T solver (port of src/band.rs). With half-bandwidth bw, row i of the
// lower triangle holds bw+1 values and A[i][i-d] is at index i*(bw+1)+d (d = 0: diagonal).

// HalfBandwidth returns the half-bandwidth of the symmetric n x n row-major matrix a (0 for a
// diagonal one). InvalidInputError names a when it is short or n is negative.
func HalfBandwidth[T Float](a []T, n int) (int, error) {
	if n < 0 || (n > 0 && n > len(a)/n) {
		return 0, invalid("a", "must hold at least n * n values")
	}
	if !allFinite(a[:n*n]) {
		return 0, invalid("a", "must be finite")
	}
	bw := 0
	for i := 0; i < n; i++ {
		for j := 0; j < i; j++ {
			if a[i*n+j] != 0 {
				bw = max(bw, i-j)
			}
		}
	}
	return bw, nil
}

// bandFits reports whether a band of length size holds n*(bw+1) values, without overflow.
func bandFits(size, n, bw int) bool {
	return bw >= 0 && (n == 0 || bw < size/n)
}

// BandFromDense copies the lower band of the dense n x n matrix a into band (n*(bw+1) values).
// InvalidInputError names a or band when short (also for a negative n or bw).
func BandFromDense[T Float](a []T, n, bw int, band []T) error {
	if n < 0 || (n > 0 && n > len(a)/n) {
		return invalid("a", "must hold at least n * n values")
	}
	if !bandFits(len(band), n, bw) {
		return invalid("band", "must hold at least n * (bw + 1) values")
	}
	if !allFinite(a[:n*n]) {
		return invalid("a", "must be finite")
	}
	for i := 0; i < n; i++ {
		for d := 0; d <= bw; d++ {
			var v T
			if d <= i {
				v = a[i*n+i-d]
			}
			band[i*(bw+1)+d] = v
		}
	}
	return nil
}

// BandLdltSolve solves A*x=b for a symmetric positive definite banded A (n = len(b)). On return
// b holds x and band holds the factors. Units must make A*x=b consistent. InvalidInputError
// names band when short (also for a negative bw); UnstableError identifies the first pivot j
// failing D[j]>1024*epsilon*A[j,j] (including NaN). Errors may overwrite band.
func BandLdltSolve[T Float](band []T, bw int, b []T) error {
	n := len(b)
	if !bandFits(len(band), n, bw) {
		return invalid("band", "must hold at least n * (bw + 1) values")
	}
	if !allFinite(b) {
		return invalid("b", "must be finite")
	}
	if err := bandFactor(band, n, bw); err != nil {
		return err
	}
	w := bw + 1
	for i := 0; i < n; i++ {
		s := b[i]
		for k := max(i-bw, 0); k < i; k++ {
			s -= T(band[i*w+(i-k)] * b[k])
		}
		b[i] = s
	}
	for i := n - 1; i >= 0; i-- {
		s := b[i] / band[i*w]
		for k := i + 1; k < min(i+w, n); k++ {
			s -= T(band[k*w+(k-i)] * b[k])
		}
		b[i] = s
	}
	return solved(b)
}

func bandFactor[T Float](band []T, n, bw int) error {
	w := bw + 1
	limit := T(1024) * epsilon[T]()
	for i := 0; i < n; i++ {
		first := max(i-bw, 0)
		original := band[i*w]
		for j := first; j < i; j++ {
			s := band[i*w+(i-j)]
			for k := max(j-bw, first); k < j; k++ {
				s -= T(T(band[i*w+(i-k)]*band[j*w+(j-k)]) * band[k*w])
			}
			band[i*w+(i-j)] = s / band[j*w]
		}
		d := original
		for k := first; k < i; k++ {
			l := band[i*w+(i-k)]
			d -= T(T(l*l) * band[k*w])
		}
		pivotOK := d > T(limit*original)
		if !pivotOK {
			return &UnstableError{Dof: i}
		}
		band[i*w] = d
	}
	return nil
}
