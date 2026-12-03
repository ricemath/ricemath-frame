//go:build cgo

package framecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_frame_capi.a -ldl -lpthread -lm
#include "ricemath_frame.h"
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

// result gives a fixed-array C call a separate output and error record.
func result[R any](call func(unsafe.Pointer, *C.rm_frame_error_detail) C.int32_t) (out R, err error) {
	var detail C.rm_frame_error_detail
	code := call(unsafe.Pointer(&out), &detail)
	return out, finish(code, &detail)
}

// LocalStiffness calls the C frame_local_stiffness function; units and errors match frame.LocalStiffness.
func LocalStiffness(e float64, a float64, i float64, l float64) ([6][6]float64, error) {
	return result[[6][6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_local_stiffness(C.double(e), C.double(a), C.double(i), C.double(l), (*C.double)(output), detail)
	})
}

// GlobalStiffness calls the C frame_global_stiffness function; units and errors match frame.GlobalStiffness.
func GlobalStiffness(e float64, a float64, i float64, start [2]float64, end [2]float64) ([6][6]float64, error) {
	return result[[6][6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_global_stiffness(C.double(e), C.double(a), C.double(i), (*C.double)(pointer(start[:])), (*C.double)(pointer(end[:])), (*C.double)(output), detail)
	})
}

// TrussGlobalStiffness calls the C truss_global_stiffness function; units and errors match frame.TrussGlobalStiffness.
func TrussGlobalStiffness(e float64, a float64, start [2]float64, end [2]float64) ([4][4]float64, error) {
	return result[[4][4]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_truss_global_stiffness(C.double(e), C.double(a), (*C.double)(pointer(start[:])), (*C.double)(pointer(end[:])), (*C.double)(output), detail)
	})
}

// ReleasedLocalStiffness calls the C released_local_stiffness function; units and errors match frame.ReleasedLocalStiffness.
func ReleasedLocalStiffness(e float64, a float64, i float64, l float64, release frame.Release) ([6][6]float64, error) {
	return result[[6][6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_released_local_stiffness(C.double(e), C.double(a), C.double(i), C.double(l), C.int32_t(release), (*C.double)(output), detail)
	})
}

// ReleasedFixedEnd calls the C released_fixed_end function; units and errors match frame.ReleasedFixedEnd.
func ReleasedFixedEnd(l float64, fef [6]float64, release frame.Release) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_released_fixed_end(C.double(l), (*C.double)(pointer(fef[:])), C.int32_t(release), (*C.double)(output), detail)
	})
}

// LocalLoad calls the C local_load function; units and errors match frame.LocalLoad.
func LocalLoad(qx float64, qy float64, start [2]float64, end [2]float64) ([2]float64, error) {
	return result[[2]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_local_load(C.double(qx), C.double(qy), (*C.double)(pointer(start[:])), (*C.double)(pointer(end[:])), (*C.double)(output), detail)
	})
}

// ProjectedLoad calls the C projected_load function; units and errors match frame.ProjectedLoad.
func ProjectedLoad(qy float64, start [2]float64, end [2]float64) ([2]float64, error) {
	return result[[2]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_projected_load(C.double(qy), (*C.double)(pointer(start[:])), (*C.double)(pointer(end[:])), (*C.double)(output), detail)
	})
}

// FefUniform calls the C fef_uniform function; units and errors match frame.FefUniform.
func FefUniform(w float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_uniform(C.double(w), C.double(l), (*C.double)(output), detail)
	})
}

// FefPartialUniform calls the C fef_partial_uniform function; units and errors match frame.FefPartialUniform.
func FefPartialUniform(w float64, a float64, b float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_partial_uniform(C.double(w), C.double(a), C.double(b), C.double(l), (*C.double)(output), detail)
	})
}

// FefPoint calls the C fef_point function; units and errors match frame.FefPoint.
func FefPoint(p float64, a float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_point(C.double(p), C.double(a), C.double(l), (*C.double)(output), detail)
	})
}

// FefCouple calls the C fef_couple function; units and errors match frame.FefCouple.
func FefCouple(m float64, a float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_couple(C.double(m), C.double(a), C.double(l), (*C.double)(output), detail)
	})
}

// FefLinear calls the C fef_linear function; units and errors match frame.FefLinear.
func FefLinear(w1 float64, w2 float64, a float64, b float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_linear(C.double(w1), C.double(w2), C.double(a), C.double(b), C.double(l), (*C.double)(output), detail)
	})
}

// FefAxialUniform calls the C fef_axial_uniform function; units and errors match frame.FefAxialUniform.
func FefAxialUniform(n float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_axial_uniform(C.double(n), C.double(l), (*C.double)(output), detail)
	})
}

// FefAxialPoint calls the C fef_axial_point function; units and errors match frame.FefAxialPoint.
func FefAxialPoint(p float64, a float64, l float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_axial_point(C.double(p), C.double(a), C.double(l), (*C.double)(output), detail)
	})
}

// FefThermal calls the C fef_thermal function; units and errors match frame.FefThermal.
func FefThermal(e float64, a float64, i float64, alpha float64, dt float64, dtGrad float64, depth float64) ([6]float64, error) {
	return result[[6]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_thermal(C.double(e), C.double(a), C.double(i), C.double(alpha), C.double(dt), C.double(dtGrad), C.double(depth), (*C.double)(output), detail)
	})
}

// SectionForces calls the C section_forces function; units and errors match frame.SectionForces.
func SectionForces(q [6]float64, w float64, n float64, l float64, x float64) ([3]float64, error) {
	return result[[3]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_section_forces((*C.double)(pointer(q[:])), C.double(w), C.double(n), C.double(l), C.double(x), (*C.double)(output), detail)
	})
}

// SectionDeflection calls the C section_deflection function; units and errors match frame.SectionDeflection.
func SectionDeflection(d [6]float64, e float64, i float64, w float64, l float64, x float64) ([2]float64, error) {
	return result[[2]float64](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_section_deflection((*C.double)(pointer(d[:])), C.double(e), C.double(i), C.double(w), C.double(l), C.double(x), (*C.double)(output), detail)
	})
}

// LdltSolve solves in place; units and errors match frame.LdltSolve.
func LdltSolve(a, b []float64) error {
	var detail C.rm_frame_error_detail
	return finish(C.rm_frame_ldlt_solve((*C.double)(pointer(a)), C.size_t(len(a)), (*C.double)(pointer(b)), C.size_t(len(b)), &detail), &detail)
}

// LocalStiffnessF32 calls the C frame_local_stiffness function; units and errors match frame.LocalStiffness.
func LocalStiffnessF32(e float32, a float32, i float32, l float32) ([6][6]float32, error) {
	return result[[6][6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_local_stiffness_f32(C.float(e), C.float(a), C.float(i), C.float(l), (*C.float)(output), detail)
	})
}

// GlobalStiffnessF32 calls the C frame_global_stiffness function; units and errors match frame.GlobalStiffness.
func GlobalStiffnessF32(e float32, a float32, i float32, start [2]float32, end [2]float32) ([6][6]float32, error) {
	return result[[6][6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_global_stiffness_f32(C.float(e), C.float(a), C.float(i), (*C.float)(pointer(start[:])), (*C.float)(pointer(end[:])), (*C.float)(output), detail)
	})
}

// TrussGlobalStiffnessF32 calls the C truss_global_stiffness function; units and errors match frame.TrussGlobalStiffness.
func TrussGlobalStiffnessF32(e float32, a float32, start [2]float32, end [2]float32) ([4][4]float32, error) {
	return result[[4][4]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_truss_global_stiffness_f32(C.float(e), C.float(a), (*C.float)(pointer(start[:])), (*C.float)(pointer(end[:])), (*C.float)(output), detail)
	})
}

// ReleasedLocalStiffnessF32 calls the C released_local_stiffness function; units and errors match frame.ReleasedLocalStiffness.
func ReleasedLocalStiffnessF32(e float32, a float32, i float32, l float32, release frame.Release) ([6][6]float32, error) {
	return result[[6][6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_released_local_stiffness_f32(C.float(e), C.float(a), C.float(i), C.float(l), C.int32_t(release), (*C.float)(output), detail)
	})
}

// ReleasedFixedEndF32 calls the C released_fixed_end function; units and errors match frame.ReleasedFixedEnd.
func ReleasedFixedEndF32(l float32, fef [6]float32, release frame.Release) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_released_fixed_end_f32(C.float(l), (*C.float)(pointer(fef[:])), C.int32_t(release), (*C.float)(output), detail)
	})
}

// LocalLoadF32 calls the C local_load function; units and errors match frame.LocalLoad.
func LocalLoadF32(qx float32, qy float32, start [2]float32, end [2]float32) ([2]float32, error) {
	return result[[2]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_local_load_f32(C.float(qx), C.float(qy), (*C.float)(pointer(start[:])), (*C.float)(pointer(end[:])), (*C.float)(output), detail)
	})
}

// ProjectedLoadF32 calls the C projected_load function; units and errors match frame.ProjectedLoad.
func ProjectedLoadF32(qy float32, start [2]float32, end [2]float32) ([2]float32, error) {
	return result[[2]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_projected_load_f32(C.float(qy), (*C.float)(pointer(start[:])), (*C.float)(pointer(end[:])), (*C.float)(output), detail)
	})
}

// FefUniformF32 calls the C fef_uniform function; units and errors match frame.FefUniform.
func FefUniformF32(w float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_uniform_f32(C.float(w), C.float(l), (*C.float)(output), detail)
	})
}

// FefPartialUniformF32 calls the C fef_partial_uniform function; units and errors match frame.FefPartialUniform.
func FefPartialUniformF32(w float32, a float32, b float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_partial_uniform_f32(C.float(w), C.float(a), C.float(b), C.float(l), (*C.float)(output), detail)
	})
}

// FefPointF32 calls the C fef_point function; units and errors match frame.FefPoint.
func FefPointF32(p float32, a float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_point_f32(C.float(p), C.float(a), C.float(l), (*C.float)(output), detail)
	})
}

// FefCoupleF32 calls the C fef_couple function; units and errors match frame.FefCouple.
func FefCoupleF32(m float32, a float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_couple_f32(C.float(m), C.float(a), C.float(l), (*C.float)(output), detail)
	})
}

// FefLinearF32 calls the C fef_linear function; units and errors match frame.FefLinear.
func FefLinearF32(w1 float32, w2 float32, a float32, b float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_linear_f32(C.float(w1), C.float(w2), C.float(a), C.float(b), C.float(l), (*C.float)(output), detail)
	})
}

// FefAxialUniformF32 calls the C fef_axial_uniform function; units and errors match frame.FefAxialUniform.
func FefAxialUniformF32(n float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_axial_uniform_f32(C.float(n), C.float(l), (*C.float)(output), detail)
	})
}

// FefAxialPointF32 calls the C fef_axial_point function; units and errors match frame.FefAxialPoint.
func FefAxialPointF32(p float32, a float32, l float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_axial_point_f32(C.float(p), C.float(a), C.float(l), (*C.float)(output), detail)
	})
}

// FefThermalF32 calls the C fef_thermal function; units and errors match frame.FefThermal.
func FefThermalF32(e float32, a float32, i float32, alpha float32, dt float32, dtGrad float32, depth float32) ([6]float32, error) {
	return result[[6]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_fef_thermal_f32(C.float(e), C.float(a), C.float(i), C.float(alpha), C.float(dt), C.float(dtGrad), C.float(depth), (*C.float)(output), detail)
	})
}

// SectionForcesF32 calls the C section_forces function; units and errors match frame.SectionForces.
func SectionForcesF32(q [6]float32, w float32, n float32, l float32, x float32) ([3]float32, error) {
	return result[[3]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_section_forces_f32((*C.float)(pointer(q[:])), C.float(w), C.float(n), C.float(l), C.float(x), (*C.float)(output), detail)
	})
}

// SectionDeflectionF32 calls the C section_deflection function; units and errors match frame.SectionDeflection.
func SectionDeflectionF32(d [6]float32, e float32, i float32, w float32, l float32, x float32) ([2]float32, error) {
	return result[[2]float32](func(output unsafe.Pointer, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_section_deflection_f32((*C.float)(pointer(d[:])), C.float(e), C.float(i), C.float(w), C.float(l), C.float(x), (*C.float)(output), detail)
	})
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
