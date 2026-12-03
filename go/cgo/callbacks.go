//go:build cgo

package framecgo

/*
#include <stdlib.h>
#include "ricemath_frame.h"
*/
import "C"

import (
	"unsafe"

	frame "github.com/ricemath/ricemath-frame-rust/go"
)

// arena owns the C arrays referenced by a model for one synchronous call.
type arena []unsafe.Pointer

func allocate[T any](a *arena, n int) []T {
	p := C.calloc(C.size_t(max(n, 1)), C.size_t(unsafe.Sizeof(*new(T))))
	if p == nil {
		panic("C model allocation failed")
	}
	*a = append(*a, p)
	return unsafe.Slice((*T)(p), max(n, 1))
}

func (a arena) free() {
	for _, p := range a {
		C.free(p)
	}
}

func withModel[F, M any](f F, build func(*arena, F) M, call func(M, *C.rm_frame_error_detail) C.int32_t) error {
	var a arena
	defer func() { a.free() }()
	var detail C.rm_frame_error_detail
	code := call(build(&a, f), &detail)
	return finish(code, &detail)
}

func store[T any](a *arena, value T) *T {
	p := &allocate[T](a, 1)[0]
	*p = value
	return p
}

func flag(b bool) C.int32_t {
	if b {
		return 1
	}
	return 0
}

func common(a *arena, nodes [][2]float64, supports []frame.Support[float64], loads []frame.NodalLoad[float64]) (*[2]C.double, *C.rm_frame_support, *C.rm_frame_nodal_load) {
	ns := allocate[[2]C.double](a, len(nodes))
	for i, n := range nodes {
		ns[i] = [2]C.double{C.double(n[0]), C.double(n[1])}
	}
	ss := allocate[C.rm_frame_support](a, len(supports))
	for i, v := range supports {
		ss[i].node = C.size_t(v.Node)
		for j := range v.Fix {
			ss[i].fix[j], ss[i].spring[j] = flag(v.Fix[j]), C.double(v.Spring[j])
		}
	}
	ls := allocate[C.rm_frame_nodal_load](a, len(loads))
	for i, v := range loads {
		ls[i].node = C.size_t(v.Node)
		for j := range v.Force {
			ls[i].force[j] = C.double(v.Force[j])
		}
	}
	return &ns[0], &ss[0], &ls[0]
}

func trussModel(a *arena, f *frame.Truss[float64]) *C.rm_frame_truss {
	ns, ss, ls := common(a, f.Nodes, f.Supports, f.Loads)
	bs := allocate[C.rm_frame_bar](a, len(f.Bars))
	for i, v := range f.Bars {
		bs[i] = C.rm_frame_bar{start: C.size_t(v.Start), end: C.size_t(v.End), e: C.double(v.E), area: C.double(v.Area)}
	}
	return store(a, C.rm_frame_truss{nodes: ns, n_nodes: C.size_t(len(f.Nodes)), bars: &bs[0], n_bars: C.size_t(len(f.Bars)), supports: ss, n_supports: C.size_t(len(f.Supports)), loads: ls, n_loads: C.size_t(len(f.Loads))})
}

func frameModel(a *arena, f *frame.Frame[float64]) *C.rm_frame_frame {
	ns, ss, ls := common(a, f.Nodes, f.Supports, f.Loads)
	ms := allocate[C.rm_frame_member](a, len(f.Members))
	for i, v := range f.Members {
		ms[i] = C.rm_frame_member{start: C.size_t(v.Start), end: C.size_t(v.End), e: C.double(v.E), area: C.double(v.Area), inertia: C.double(v.Inertia), release: releaseCode(v.Release)}
	}
	ml := allocate[C.rm_frame_member_load](a, len(f.MemberLoads))
	for i, v := range f.MemberLoads {
		ml[i].member = C.size_t(v.Member)
		for j := range v.Fef {
			ml[i].fef[j] = C.double(v.Fef[j])
		}
	}
	return store(a, C.rm_frame_frame{nodes: ns, n_nodes: C.size_t(len(f.Nodes)), members: &ms[0], n_members: C.size_t(len(f.Members)), supports: ss, n_supports: C.size_t(len(f.Supports)), loads: ls, n_loads: C.size_t(len(f.Loads)), member_loads: &ml[0], n_member_loads: C.size_t(len(f.MemberLoads))})
}

// TrussCheck calls the C truss_check function with caller-owned error details.
func TrussCheck(f *frame.Truss[float64]) error {
	return withModel(f, trussModel, func(m *C.rm_frame_truss, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_truss_check(m, detail)
	})
}

// TrussSolve calls the C truss_solve function with caller-owned error details.
func TrussSolve(f *frame.Truss[float64], work, disp, react []float64) error {
	return withModel(f, trussModel, func(m *C.rm_frame_truss, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_truss_solve(m, (*C.double)(pointer(work)), C.size_t(len(work)), (*C.double)(pointer(disp)), C.size_t(len(disp)), (*C.double)(pointer(react)), C.size_t(len(react)), detail)
	})
}

// BarForces calls the C bar_forces function with caller-owned error details.
func BarForces(f *frame.Truss[float64], disp []float64, out []float64) error {
	return withModel(f, trussModel, func(m *C.rm_frame_truss, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_bar_forces(m, (*C.double)(pointer(disp)), C.size_t(len(disp)), (*C.double)(pointer(out)), C.size_t(len(out)), detail)
	})
}

// FrameCheck calls the C frame_check function with caller-owned error details.
func FrameCheck(f *frame.Frame[float64]) error {
	return withModel(f, frameModel, func(m *C.rm_frame_frame, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_check(m, detail)
	})
}

// Solve calls the C frame_solve function with caller-owned error details.
func Solve(f *frame.Frame[float64], work, disp, react []float64) error {
	return withModel(f, frameModel, func(m *C.rm_frame_frame, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_solve(m, (*C.double)(pointer(work)), C.size_t(len(work)), (*C.double)(pointer(disp)), C.size_t(len(disp)), (*C.double)(pointer(react)), C.size_t(len(react)), detail)
	})
}

// MemberEndForces calls the C member_end_forces function with caller-owned error details.
func MemberEndForces(f *frame.Frame[float64], disp []float64, out [][6]float64) error {
	return withModel(f, frameModel, func(m *C.rm_frame_frame, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_member_end_forces(m, (*C.double)(pointer(disp)), C.size_t(len(disp)), (*[6]C.double)(pointer(out)), C.size_t(len(out)), detail)
	})
}

func commonF32(a *arena, nodes [][2]float32, supports []frame.Support[float32], loads []frame.NodalLoad[float32]) (*[2]C.float, *C.rm_frame_support_f32, *C.rm_frame_nodal_load_f32) {
	ns := allocate[[2]C.float](a, len(nodes))
	for i, n := range nodes {
		ns[i] = [2]C.float{C.float(n[0]), C.float(n[1])}
	}
	ss := allocate[C.rm_frame_support_f32](a, len(supports))
	for i, v := range supports {
		ss[i].node = C.size_t(v.Node)
		for j := range v.Fix {
			ss[i].fix[j], ss[i].spring[j] = flag(v.Fix[j]), C.float(v.Spring[j])
		}
	}
	ls := allocate[C.rm_frame_nodal_load_f32](a, len(loads))
	for i, v := range loads {
		ls[i].node = C.size_t(v.Node)
		for j := range v.Force {
			ls[i].force[j] = C.float(v.Force[j])
		}
	}
	return &ns[0], &ss[0], &ls[0]
}

func trussModelF32(a *arena, f *frame.Truss[float32]) *C.rm_frame_truss_f32 {
	ns, ss, ls := commonF32(a, f.Nodes, f.Supports, f.Loads)
	bs := allocate[C.rm_frame_bar_f32](a, len(f.Bars))
	for i, v := range f.Bars {
		bs[i] = C.rm_frame_bar_f32{start: C.size_t(v.Start), end: C.size_t(v.End), e: C.float(v.E), area: C.float(v.Area)}
	}
	return store(a, C.rm_frame_truss_f32{nodes: ns, n_nodes: C.size_t(len(f.Nodes)), bars: &bs[0], n_bars: C.size_t(len(f.Bars)), supports: ss, n_supports: C.size_t(len(f.Supports)), loads: ls, n_loads: C.size_t(len(f.Loads))})
}

func frameModelF32(a *arena, f *frame.Frame[float32]) *C.rm_frame_frame_f32 {
	ns, ss, ls := commonF32(a, f.Nodes, f.Supports, f.Loads)
	ms := allocate[C.rm_frame_member_f32](a, len(f.Members))
	for i, v := range f.Members {
		ms[i] = C.rm_frame_member_f32{start: C.size_t(v.Start), end: C.size_t(v.End), e: C.float(v.E), area: C.float(v.Area), inertia: C.float(v.Inertia), release: releaseCode(v.Release)}
	}
	ml := allocate[C.rm_frame_member_load_f32](a, len(f.MemberLoads))
	for i, v := range f.MemberLoads {
		ml[i].member = C.size_t(v.Member)
		for j := range v.Fef {
			ml[i].fef[j] = C.float(v.Fef[j])
		}
	}
	return store(a, C.rm_frame_frame_f32{nodes: ns, n_nodes: C.size_t(len(f.Nodes)), members: &ms[0], n_members: C.size_t(len(f.Members)), supports: ss, n_supports: C.size_t(len(f.Supports)), loads: ls, n_loads: C.size_t(len(f.Loads)), member_loads: &ml[0], n_member_loads: C.size_t(len(f.MemberLoads))})
}

// TrussCheckF32 calls the C truss_check function with caller-owned error details.
func TrussCheckF32(f *frame.Truss[float32]) error {
	return withModel(f, trussModelF32, func(m *C.rm_frame_truss_f32, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_truss_check_f32(m, detail)
	})
}

// TrussSolveF32 calls the C truss_solve function with caller-owned error details.
func TrussSolveF32(f *frame.Truss[float32], work, disp, react []float32) error {
	return withModel(f, trussModelF32, func(m *C.rm_frame_truss_f32, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_truss_solve_f32(m, (*C.float)(pointer(work)), C.size_t(len(work)), (*C.float)(pointer(disp)), C.size_t(len(disp)), (*C.float)(pointer(react)), C.size_t(len(react)), detail)
	})
}

// BarForcesF32 calls the C bar_forces function with caller-owned error details.
func BarForcesF32(f *frame.Truss[float32], disp []float32, out []float32) error {
	return withModel(f, trussModelF32, func(m *C.rm_frame_truss_f32, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_bar_forces_f32(m, (*C.float)(pointer(disp)), C.size_t(len(disp)), (*C.float)(pointer(out)), C.size_t(len(out)), detail)
	})
}

// FrameCheckF32 calls the C frame_check function with caller-owned error details.
func FrameCheckF32(f *frame.Frame[float32]) error {
	return withModel(f, frameModelF32, func(m *C.rm_frame_frame_f32, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_check_f32(m, detail)
	})
}

// SolveF32 calls the C frame_solve function with caller-owned error details.
func SolveF32(f *frame.Frame[float32], work, disp, react []float32) error {
	return withModel(f, frameModelF32, func(m *C.rm_frame_frame_f32, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_frame_solve_f32(m, (*C.float)(pointer(work)), C.size_t(len(work)), (*C.float)(pointer(disp)), C.size_t(len(disp)), (*C.float)(pointer(react)), C.size_t(len(react)), detail)
	})
}

// MemberEndForcesF32 calls the C member_end_forces function with caller-owned error details.
func MemberEndForcesF32(f *frame.Frame[float32], disp []float32, out [][6]float32) error {
	return withModel(f, frameModelF32, func(m *C.rm_frame_frame_f32, detail *C.rm_frame_error_detail) C.int32_t {
		return C.rm_frame_member_end_forces_f32(m, (*C.float)(pointer(disp)), C.size_t(len(disp)), (*[6]C.float)(pointer(out)), C.size_t(len(out)), detail)
	})
}
