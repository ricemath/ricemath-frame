//go:build cgo && ricemath_capi

package frame

import (
	"math"
	"slices"
	"testing"

	"ricemath.com/frame/internal/capiref"
)

func sameBits(t *testing.T, ok bool, got, want []float64) {
	t.Helper()
	equal := func(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }
	if !ok || !slices.EqualFunc(got, want, equal) {
		t.Fatalf("C call ok %t: Go %v, Rust %v", ok, got, want)
	}
}

// Given the same inputs, the Go port and the Rust library give the same float64 bits.
func TestInclinedBandBitsEqualRust(t *testing.T) {
	const n, node = 9, 1
	c, s := math.Cos(0.7), math.Sin(0.7)
	k, g := make([]float64, n*n), make([]float64, n)
	for i := range n {
		g[i] = 1 / float64(i+3)
		for j := max(i-3, 0); j < min(i+4, n); j++ {
			k[i*n+j] = 1 / float64(i+j+3)
		}
		k[i*n+i] += 3
	}
	rot, err := InclinedRotation(c, s)
	modelError(t, err, "")
	want := make([]float64, 9)
	ok := capiref.Rotation(c, s, want)
	sameBits(t, ok, slices.Concat(rot[0][:], rot[1][:], rot[2][:]), want)

	rk, rg := slices.Clone(k), slices.Clone(g)
	modelError(t, InclinedRestrain(k, g, node, c, s), "")
	ok = capiref.Restrain(rk, rg, node, c, s)
	sameBits(t, ok, k, rk)
	sameBits(t, ok, g, rg)

	bw, err := HalfBandwidth(k, n)
	modelError(t, err, "")
	if wantBw, ok := capiref.HalfBandwidth(k, n); !ok || wantBw != bw {
		t.Fatalf("half bandwidth %d, Rust %d", bw, wantBw)
	}
	band, rband := make([]float64, n*(bw+1)), make([]float64, n*(bw+1))
	modelError(t, BandFromDense(k, n, bw, band), "")
	sameBits(t, capiref.BandFromDense(k, n, bw, rband), band, rband)

	modelError(t, BandLdltSolve(band, bw, g), "")
	ok = capiref.BandLdltSolve(rband, bw, rg)
	sameBits(t, ok, band, rband)
	sameBits(t, ok, g, rg)

	modelError(t, InclinedRestore(g, node, c, s), "")
	ok = capiref.Restore(rg, node, c, s)
	sameBits(t, ok, g, rg)
}
