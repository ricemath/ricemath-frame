//go:build cgo

package framecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_frame_capi.a -ldl -lpthread -lm
#include "ricemath_frame.h"
#define RM_CASES(S) \
case 0: return rm_frame_frame_local_stiffness##S(a[0], a[1], a[2], a[3], out, detail); \
case 1: return rm_frame_frame_global_stiffness##S(a[0], a[1], a[2], a+3, a+5, out, detail); \
case 2: return rm_frame_truss_global_stiffness##S(a[0], a[1], a+2, a+4, out, detail); \
case 3: return rm_frame_released_local_stiffness##S(a[0], a[1], a[2], a[3], release, out, detail); \
case 4: return rm_frame_released_fixed_end##S(a[0], a+1, release, out, detail); \
case 5: return rm_frame_local_load##S(a[0], a[1], a+2, a+4, out, detail); \
case 6: return rm_frame_projected_load##S(a[0], a+1, a+3, out, detail); \
case 7: return rm_frame_fef_uniform##S(a[0], a[1], out, detail); \
case 8: return rm_frame_fef_partial_uniform##S(a[0], a[1], a[2], a[3], out, detail); \
case 9: return rm_frame_fef_point##S(a[0], a[1], a[2], out, detail); \
case 10: return rm_frame_fef_couple##S(a[0], a[1], a[2], out, detail); \
case 11: return rm_frame_fef_linear##S(a[0], a[1], a[2], a[3], a[4], out, detail); \
case 12: return rm_frame_fef_axial_uniform##S(a[0], a[1], out, detail); \
case 13: return rm_frame_fef_axial_point##S(a[0], a[1], a[2], out, detail); \
case 14: return rm_frame_fef_thermal##S(a[0], a[1], a[2], a[3], a[4], a[5], a[6], out, detail); \
case 15: return rm_frame_section_forces##S(a+0, a[6], a[7], a[8], a[9], out, detail); \
case 16: return rm_frame_section_deflection##S(a+0, a[6], a[7], a[8], a[9], a[10], out, detail); \
default: return RM_FRAME_UNKNOWN_ERROR;
static int32_t call64(int op, const double *a, int32_t release, double *out, rm_frame_error_detail *detail) { switch(op) { RM_CASES() } }
static int32_t call32(int op, const float *a, int32_t release, float *out, rm_frame_error_detail *detail) { switch(op) { RM_CASES(_f32) } }
*/
import "C"

import (
	"fmt"
	"unsafe"

	frame "github.com/ricemath/ricemath-frame-rust/go"
)

func finish(code C.int32_t, d *C.rm_frame_error_detail) error {
	switch C.rm_frame_error_kind(code) {
	case C.RM_FRAME_OK:
		return nil
	case C.RM_FRAME_INVALID_INPUT:
		return &frame.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: C.GoString(&d.reason[0])}
	case C.RM_FRAME_UNSTABLE:
		return &frame.UnstableError{Dof: int(d.index)}
	case C.RM_FRAME_NO_VALUE:
		return &frame.NoValueError{Reason: C.GoString(&d.reason[0])}
	default:
		return fmt.Errorf("c frame status %s (%d)", C.GoString(C.rm_frame_error_kind_name(code)), int(code))
	}
}

// pointer supplies a non-null boundary pointer even for an empty caller slice.
func pointer[T any](s []T) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&s[0])
}

// fixed dispatches only the fixed-array shapes declared in the header.
func fixed[T frame.Float, R any](op int, args []T, release frame.Release) (out R, err error) {
	var detail C.rm_frame_error_detail
	var code C.int32_t
	if unsafe.Sizeof(*new(T)) == 4 {
		code = C.call32(C.int(op), (*C.float)(pointer(args)), releaseCode(release), (*C.float)(unsafe.Pointer(&out)), &detail)
	} else {
		code = C.call64(C.int(op), (*C.double)(pointer(args)), releaseCode(release), (*C.double)(unsafe.Pointer(&out)), &detail)
	}
	return out, finish(code, &detail)
}

// releaseCode preserves invalid enum values when narrowing at the C boundary.
func releaseCode(r frame.Release) C.int32_t {
	if r < 0 || r > 3 {
		return -1
	}
	return C.int32_t(r)
}

// LocalStiffness calls the C API; units and errors match package frame.
func LocalStiffness(e float64, a float64, i float64, l float64) ([6][6]float64, error) {
	return fixed[float64, [6][6]float64](0, []float64{e, a, i, l}, frame.ReleaseNeither)
}

// GlobalStiffness calls the C API; units and errors match package frame.
func GlobalStiffness(e float64, a float64, i float64, start [2]float64, end [2]float64) ([6][6]float64, error) {
	return fixed[float64, [6][6]float64](1, []float64{e, a, i, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// TrussGlobalStiffness calls the C API; units and errors match package frame.
func TrussGlobalStiffness(e float64, a float64, start [2]float64, end [2]float64) ([4][4]float64, error) {
	return fixed[float64, [4][4]float64](2, []float64{e, a, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// ReleasedLocalStiffness calls the C API; units and errors match package frame.
func ReleasedLocalStiffness(e float64, a float64, i float64, l float64, release frame.Release) ([6][6]float64, error) {
	return fixed[float64, [6][6]float64](3, []float64{e, a, i, l}, release)
}

// ReleasedFixedEnd calls the C API; units and errors match package frame.
func ReleasedFixedEnd(l float64, fef [6]float64, release frame.Release) ([6]float64, error) {
	return fixed[float64, [6]float64](4, []float64{l, fef[0], fef[1], fef[2], fef[3], fef[4], fef[5]}, release)
}

// LocalLoad calls the C API; units and errors match package frame.
func LocalLoad(qx float64, qy float64, start [2]float64, end [2]float64) ([2]float64, error) {
	return fixed[float64, [2]float64](5, []float64{qx, qy, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// ProjectedLoad calls the C API; units and errors match package frame.
func ProjectedLoad(qy float64, start [2]float64, end [2]float64) ([2]float64, error) {
	return fixed[float64, [2]float64](6, []float64{qy, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// FefUniform calls the C API; units and errors match package frame.
func FefUniform(w float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](7, []float64{w, l}, frame.ReleaseNeither)
}

// FefPartialUniform calls the C API; units and errors match package frame.
func FefPartialUniform(w float64, a float64, b float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](8, []float64{w, a, b, l}, frame.ReleaseNeither)
}

// FefPoint calls the C API; units and errors match package frame.
func FefPoint(p float64, a float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](9, []float64{p, a, l}, frame.ReleaseNeither)
}

// FefCouple calls the C API; units and errors match package frame.
func FefCouple(m float64, a float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](10, []float64{m, a, l}, frame.ReleaseNeither)
}

// FefLinear calls the C API; units and errors match package frame.
func FefLinear(w1 float64, w2 float64, a float64, b float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](11, []float64{w1, w2, a, b, l}, frame.ReleaseNeither)
}

// FefAxialUniform calls the C API; units and errors match package frame.
func FefAxialUniform(n float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](12, []float64{n, l}, frame.ReleaseNeither)
}

// FefAxialPoint calls the C API; units and errors match package frame.
func FefAxialPoint(p float64, a float64, l float64) ([6]float64, error) {
	return fixed[float64, [6]float64](13, []float64{p, a, l}, frame.ReleaseNeither)
}

// FefThermal calls the C API; units and errors match package frame.
func FefThermal(e float64, a float64, i float64, alpha float64, dt float64, dtGrad float64, depth float64) ([6]float64, error) {
	return fixed[float64, [6]float64](14, []float64{e, a, i, alpha, dt, dtGrad, depth}, frame.ReleaseNeither)
}

// SectionForces calls the C API; units and errors match package frame.
func SectionForces(q [6]float64, w float64, n float64, l float64, x float64) ([3]float64, error) {
	return fixed[float64, [3]float64](15, []float64{q[0], q[1], q[2], q[3], q[4], q[5], w, n, l, x}, frame.ReleaseNeither)
}

// SectionDeflection calls the C API; units and errors match package frame.
func SectionDeflection(d [6]float64, e float64, i float64, w float64, l float64, x float64) ([2]float64, error) {
	return fixed[float64, [2]float64](16, []float64{d[0], d[1], d[2], d[3], d[4], d[5], e, i, w, l, x}, frame.ReleaseNeither)
}

// LdltSolve solves in place; units and errors match frame.LdltSolve.
func LdltSolve(a, b []float64) error {
	var detail C.rm_frame_error_detail
	return finish(C.rm_frame_ldlt_solve((*C.double)(pointer(a)), C.size_t(len(a)), (*C.double)(pointer(b)), C.size_t(len(b)), &detail), &detail)
}

// LocalStiffnessF32 calls the C API; units and errors match package frame.
func LocalStiffnessF32(e float32, a float32, i float32, l float32) ([6][6]float32, error) {
	return fixed[float32, [6][6]float32](0, []float32{e, a, i, l}, frame.ReleaseNeither)
}

// GlobalStiffnessF32 calls the C API; units and errors match package frame.
func GlobalStiffnessF32(e float32, a float32, i float32, start [2]float32, end [2]float32) ([6][6]float32, error) {
	return fixed[float32, [6][6]float32](1, []float32{e, a, i, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// TrussGlobalStiffnessF32 calls the C API; units and errors match package frame.
func TrussGlobalStiffnessF32(e float32, a float32, start [2]float32, end [2]float32) ([4][4]float32, error) {
	return fixed[float32, [4][4]float32](2, []float32{e, a, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// ReleasedLocalStiffnessF32 calls the C API; units and errors match package frame.
func ReleasedLocalStiffnessF32(e float32, a float32, i float32, l float32, release frame.Release) ([6][6]float32, error) {
	return fixed[float32, [6][6]float32](3, []float32{e, a, i, l}, release)
}

// ReleasedFixedEndF32 calls the C API; units and errors match package frame.
func ReleasedFixedEndF32(l float32, fef [6]float32, release frame.Release) ([6]float32, error) {
	return fixed[float32, [6]float32](4, []float32{l, fef[0], fef[1], fef[2], fef[3], fef[4], fef[5]}, release)
}

// LocalLoadF32 calls the C API; units and errors match package frame.
func LocalLoadF32(qx float32, qy float32, start [2]float32, end [2]float32) ([2]float32, error) {
	return fixed[float32, [2]float32](5, []float32{qx, qy, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// ProjectedLoadF32 calls the C API; units and errors match package frame.
func ProjectedLoadF32(qy float32, start [2]float32, end [2]float32) ([2]float32, error) {
	return fixed[float32, [2]float32](6, []float32{qy, start[0], start[1], end[0], end[1]}, frame.ReleaseNeither)
}

// FefUniformF32 calls the C API; units and errors match package frame.
func FefUniformF32(w float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](7, []float32{w, l}, frame.ReleaseNeither)
}

// FefPartialUniformF32 calls the C API; units and errors match package frame.
func FefPartialUniformF32(w float32, a float32, b float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](8, []float32{w, a, b, l}, frame.ReleaseNeither)
}

// FefPointF32 calls the C API; units and errors match package frame.
func FefPointF32(p float32, a float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](9, []float32{p, a, l}, frame.ReleaseNeither)
}

// FefCoupleF32 calls the C API; units and errors match package frame.
func FefCoupleF32(m float32, a float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](10, []float32{m, a, l}, frame.ReleaseNeither)
}

// FefLinearF32 calls the C API; units and errors match package frame.
func FefLinearF32(w1 float32, w2 float32, a float32, b float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](11, []float32{w1, w2, a, b, l}, frame.ReleaseNeither)
}

// FefAxialUniformF32 calls the C API; units and errors match package frame.
func FefAxialUniformF32(n float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](12, []float32{n, l}, frame.ReleaseNeither)
}

// FefAxialPointF32 calls the C API; units and errors match package frame.
func FefAxialPointF32(p float32, a float32, l float32) ([6]float32, error) {
	return fixed[float32, [6]float32](13, []float32{p, a, l}, frame.ReleaseNeither)
}

// FefThermalF32 calls the C API; units and errors match package frame.
func FefThermalF32(e float32, a float32, i float32, alpha float32, dt float32, dtGrad float32, depth float32) ([6]float32, error) {
	return fixed[float32, [6]float32](14, []float32{e, a, i, alpha, dt, dtGrad, depth}, frame.ReleaseNeither)
}

// SectionForcesF32 calls the C API; units and errors match package frame.
func SectionForcesF32(q [6]float32, w float32, n float32, l float32, x float32) ([3]float32, error) {
	return fixed[float32, [3]float32](15, []float32{q[0], q[1], q[2], q[3], q[4], q[5], w, n, l, x}, frame.ReleaseNeither)
}

// SectionDeflectionF32 calls the C API; units and errors match package frame.
func SectionDeflectionF32(d [6]float32, e float32, i float32, w float32, l float32, x float32) ([2]float32, error) {
	return fixed[float32, [2]float32](16, []float32{d[0], d[1], d[2], d[3], d[4], d[5], e, i, w, l, x}, frame.ReleaseNeither)
}

// LdltSolveF32 solves in place; units and errors match frame.LdltSolve.
func LdltSolveF32(a, b []float32) error {
	var detail C.rm_frame_error_detail
	return finish(C.rm_frame_ldlt_solve_f32((*C.float)(pointer(a)), C.size_t(len(a)), (*C.float)(pointer(b)), C.size_t(len(b)), &detail), &detail)
}

// WorkLen returns the workspace count with the same preconditions as frame.WorkLen.
// It panics if the C count cannot be represented as a Go int.
func WorkLen(n int) int {
	var out C.size_t
	var detail C.rm_frame_error_detail
	if err := finish(C.rm_frame_work_len(C.size_t(n), &out, &detail), &detail); err != nil {
		panic(err)
	}
	if uint64(out) > uint64(^uint(0)>>1) {
		panic("workspace count exceeds int")
	}
	return int(out)
}
