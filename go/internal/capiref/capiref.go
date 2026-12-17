//go:build cgo && ricemath_capi

// Package capiref calls the inclined support and band functions of the Rust C library, so the
// tests of the Go port can compare bits. It is for tests only and takes non-empty slices.
package capiref

/*
#cgo CFLAGS: -I${SRCDIR}/../../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../../target/release/libricemath_frame_capi.a -ldl -lpthread -lm
#include "ricemath_frame.h"
*/
import "C"

// Rotation is rm_frame_inclined_rotation.
func Rotation(cos, sin float64) (out [9]float64, ok bool) {
	var o [9]C.double
	code := C.rm_frame_inclined_rotation(C.double(cos), C.double(sin), &o[0], nil)
	for i, v := range o {
		out[i] = float64(v)
	}
	return out, code == 0
}

func cs(v []float64) []C.double {
	out := make([]C.double, len(v))
	for i, x := range v {
		out[i] = C.double(x)
	}
	return out
}

func back(dst []float64, src []C.double) {
	for i, x := range src {
		dst[i] = float64(x)
	}
}

// Restrain is rm_frame_inclined_restrain; k and f are overwritten.
func Restrain(k, f []float64, node int, cos, sin float64) bool {
	ck, cf := cs(k), cs(f)
	code := C.rm_frame_inclined_restrain(&ck[0], C.size_t(len(k)), &cf[0], C.size_t(len(f)), C.size_t(node), C.double(cos), C.double(sin), nil)
	back(k, ck)
	back(f, cf)
	return code == 0
}

// Restore is rm_frame_inclined_restore; v is overwritten.
func Restore(v []float64, node int, cos, sin float64) bool {
	cv := cs(v)
	code := C.rm_frame_inclined_restore(&cv[0], C.size_t(len(v)), C.size_t(node), C.double(cos), C.double(sin), nil)
	back(v, cv)
	return code == 0
}

// HalfBandwidth is rm_frame_half_bandwidth.
func HalfBandwidth(a []float64, n int) (int, bool) {
	ca := cs(a)
	var out C.size_t
	code := C.rm_frame_half_bandwidth(&ca[0], C.size_t(len(a)), C.size_t(n), &out, nil)
	return int(out), code == 0
}

// BandFromDense is rm_frame_band_from_dense; band is overwritten.
func BandFromDense(a []float64, n, bw int, band []float64) bool {
	ca, cb := cs(a), cs(band)
	code := C.rm_frame_band_from_dense(&ca[0], C.size_t(len(a)), C.size_t(n), C.size_t(bw), &cb[0], C.size_t(len(band)), nil)
	back(band, cb)
	return code == 0
}

// BandLdltSolve is rm_frame_band_ldlt_solve; band and b are overwritten.
func BandLdltSolve(band []float64, bw int, b []float64) bool {
	cm, cb := cs(band), cs(b)
	code := C.rm_frame_band_ldlt_solve(&cm[0], C.size_t(len(band)), C.size_t(bw), &cb[0], C.size_t(len(b)), nil)
	back(band, cm)
	back(b, cb)
	return code == 0
}
