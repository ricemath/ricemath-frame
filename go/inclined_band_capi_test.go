//go:build cgo && ricemath_capi

package frame

import (
	"math"
	"slices"
	"testing"

	"ricemath.com/frame/internal/capiref"
)

func sameBits(t *testing.T, name string, got, want []float64) {
	t.Helper()
	equal := func(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }
	if !slices.EqualFunc(got, want, equal) {
		t.Fatalf("%s: Go %v, Rust %v", name, got, want)
	}
}

// Given the same inputs, the Go port and the Rust library give the same float64 bits.
func TestInclinedBandBitsEqualRust(t *testing.T) {
	const n, node = 9, 1
	c, s := math.Cos(0.7), math.Sin(0.7)
	a := make([]float64, n*n)
	f := make([]float64, n)
	for i := range n {
		f[i] = 1 / float64(i+3)
		for j := range n {
			if d := max(i-j, j-i); d < 4 {
				a[i*n+j] = 1 / float64(i+j+3)
				if d == 0 {
					a[i*n+j] += 3
				}
			}
		}
	}
	rot, err := InclinedRotation(c, s)
	modelError(t, err, "")
	wantRot, ok := capiref.Rotation(c, s)
	if !ok {
		t.Fatal("rotation failed")
	}
	sameBits(t, "rotation", slices.Concat(rot[0][:], rot[1][:], rot[2][:]), wantRot[:])

	k, g := slices.Clone(a), slices.Clone(f)
	rk, rg := slices.Clone(a), slices.Clone(f)
	modelError(t, InclinedRestrain(k, g, node, c, s), "")
	if !capiref.Restrain(rk, rg, node, c, s) {
		t.Fatal("restrain failed")
	}
	sameBits(t, "restrain k", k, rk)
	sameBits(t, "restrain f", g, rg)
	bandBits(t, k, g, rg, n)

	modelError(t, InclinedRestore(g, node, c, s), "")
	if !capiref.Restore(rg, node, c, s) {
		t.Fatal("restore failed")
	}
	sameBits(t, "restore", g, rg)
}

// bandBits solves the same system banded in Go and in Rust; g and rg become the solutions.
func bandBits(t *testing.T, k, g, rg []float64, n int) {
	t.Helper()
	bw, err := HalfBandwidth(k, n)
	modelError(t, err, "")
	if want, ok := capiref.HalfBandwidth(k, n); !ok || want != bw {
		t.Fatalf("half bandwidth %d, Rust %d", bw, want)
	}
	band := make([]float64, n*(bw+1))
	rband := make([]float64, n*(bw+1))
	modelError(t, BandFromDense(k, n, bw, band), "")
	if !capiref.BandFromDense(k, n, bw, rband) {
		t.Fatal("band from dense failed")
	}
	sameBits(t, "band", band, rband)

	modelError(t, BandLdltSolve(band, bw, g), "")
	if !capiref.BandLdltSolve(rband, bw, rg) {
		t.Fatal("band solve failed")
	}
	sameBits(t, "factors", band, rband)
	sameBits(t, "solution", g, rg)
}
