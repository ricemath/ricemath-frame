//go:build cgo && ricemath_capi

// Package capiref calls the inclined support and band functions of the Rust C library, so the
// tests of the Go port can compare bits. It is for tests only and takes non-empty slices.
// Each function reports whether the C call succeeded and overwrites the same lists as the C call.
package capiref

/*
#cgo CFLAGS: -I${SRCDIR}/../../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../../target/release/libricemath_frame_capi.a -ldl -lpthread -lm
#include "ricemath_frame.h"
*/
import "C"

func ptr(v []float64) *C.double { return (*C.double)(&v[0]) }

func size(n int) C.size_t { return C.size_t(n) }

// Rotation is rm_frame_inclined_rotation; out has 9 values.
func Rotation(cos, sin float64, out []float64) bool {
	return C.rm_frame_inclined_rotation(C.double(cos), C.double(sin), ptr(out), nil) == 0
}

// Restrain is rm_frame_inclined_restrain.
func Restrain(k, f []float64, node int, cos, sin float64) bool {
	return C.rm_frame_inclined_restrain(ptr(k), size(len(k)), ptr(f), size(len(f)), size(node), C.double(cos), C.double(sin), nil) == 0
}

// Restore is rm_frame_inclined_restore.
func Restore(v []float64, node int, cos, sin float64) bool {
	return C.rm_frame_inclined_restore(ptr(v), size(len(v)), size(node), C.double(cos), C.double(sin), nil) == 0
}

// HalfBandwidth is rm_frame_half_bandwidth.
func HalfBandwidth(a []float64, n int) (int, bool) {
	var out C.size_t
	code := C.rm_frame_half_bandwidth(ptr(a), size(len(a)), size(n), &out, nil)
	return int(out), code == 0
}

// BandFromDense is rm_frame_band_from_dense.
func BandFromDense(a []float64, n, bw int, band []float64) bool {
	return C.rm_frame_band_from_dense(ptr(a), size(len(a)), size(n), size(bw), ptr(band), size(len(band)), nil) == 0
}

// BandLdltSolve is rm_frame_band_ldlt_solve.
func BandLdltSolve(band []float64, bw int, b []float64) bool {
	return C.rm_frame_band_ldlt_solve(ptr(band), size(len(band)), size(bw), ptr(b), size(len(b)), nil) == 0
}
