//go:build cgo

package framecgo

/*
#include <stdlib.h>
#include "ricemath_frame.h"
// Primitive input arrays contain no Go pointers. All model records live in C.
#define MODEL(T,S) \
static int32_t model##S(int op, const size_t *ids, const T *v, const int32_t *flags, size_t nn, size_t ne, size_t ns, size_t nl, size_t nm, T *work, size_t nw, T *disp, size_t nd, T *react, size_t nr, T *out, size_t no, rm_frame_error_detail *detail) { \
 T (*nodes)[2] = calloc(nn+1, sizeof(*nodes)); \
 rm_frame_bar##S *bars = calloc(ne+1, sizeof(*bars)); \
 rm_frame_member##S *members = calloc(ne+1, sizeof(*members)); \
 rm_frame_support##S *supports = calloc(ns+1, sizeof(*supports)); \
 rm_frame_nodal_load##S *loads = calloc(nl+1, sizeof(*loads)); \
 rm_frame_member_load##S *ml = calloc(nm+1, sizeof(*ml)); \
 int32_t code = RM_FRAME_UNKNOWN_ERROR; \
 if (!nodes || !bars || !members || !supports || !loads || !ml) goto cleanup; \
 for (size_t i=0;i<nn;i++) for(size_t j=0;j<2;j++) nodes[i][j]=*v++; \
 for (size_t i=0;i<ne;i++) { if(op<3) { bars[i].start=*ids++; bars[i].end=*ids++; bars[i].e=*v++; bars[i].area=*v++; } else { members[i].start=*ids++; members[i].end=*ids++; members[i].e=*v++; members[i].area=*v++; members[i].inertia=*v++; members[i].release=*flags++; } } \
 for (size_t i=0;i<ns;i++) { supports[i].node=*ids++; for(size_t j=0;j<3;j++) { supports[i].fix[j]=*flags++; supports[i].spring[j]=*v++; } } \
 for (size_t i=0;i<nl;i++) { loads[i].node=*ids++; for(size_t j=0;j<3;j++) loads[i].force[j]=*v++; } \
 for (size_t i=0;i<nm;i++) { ml[i].member=*ids++; for(size_t j=0;j<6;j++) ml[i].fef[j]=*v++; } \
 rm_frame_truss##S tr={nodes,nn,bars,ne,supports,ns,loads,nl}; \
 rm_frame_frame##S fr={nodes,nn,members,ne,supports,ns,loads,nl,ml,nm}; \
 switch(op) { \
 case 0: code=rm_frame_truss_check##S(&tr,detail); break; \
 case 1: code=rm_frame_truss_solve##S(&tr,work,nw,disp,nd,react,nr,detail); break; \
 case 2: code=rm_frame_bar_forces##S(&tr,disp,nd,out,no,detail); break; \
 case 3: code=rm_frame_frame_check##S(&fr,detail); break; \
 case 4: code=rm_frame_frame_solve##S(&fr,work,nw,disp,nd,react,nr,detail); break; \
 case 5: code=rm_frame_member_end_forces##S(&fr,disp,nd,(T (*)[6])out,no,detail); break; \
 } \
 cleanup: free(nodes); free(bars); free(members); free(supports); free(loads); free(ml); return code; \
}
MODEL(double,)
MODEL(float,_f32)
*/
import "C"

import (
	"reflect"

	frame "github.com/ricemath/ricemath-frame-rust/go"
)

// modelOutput keeps both scalar views of the caller's output buffer at the C boundary.
type modelOutput struct {
	f64 *C.double
	f32 *C.float
}

func modelOut[T any](out []T, f32 bool) modelOutput {
	if f32 {
		return modelOutput{f32: (*C.float)(modelScalars[T, float32](out))}
	}
	return modelOutput{f64: (*C.double)(modelScalars[T, float64](out))}
}

// modelCall packs scalar arrays, then C creates and frees the model in one call.
func modelCall[T frame.Float](tr *frame.Truss[T], fr *frame.Frame[T], op int, work, disp, react []T, out modelOutput, count int) error {
	var nodes [][2]T
	var supports []frame.Support[T]
	var loads []frame.NodalLoad[T]
	var ne, nm int
	if tr != nil {
		nodes, supports, loads, ne = tr.Nodes, tr.Supports, tr.Loads, len(tr.Bars)
	} else {
		nodes, supports, loads, ne, nm = fr.Nodes, fr.Supports, fr.Loads, len(fr.Members), len(fr.MemberLoads)
	}
	values := make([]T, 0, 2*len(nodes)+3*ne+3*len(supports)+3*len(loads)+6*nm)
	ids := make([]C.size_t, 0, 2*ne+len(supports)+len(loads)+nm)
	flags := make([]C.int32_t, 0, ne+3*len(supports))
	for _, v := range nodes {
		values = append(values, v[:]...)
	}
	if tr != nil {
		for _, v := range tr.Bars {
			ids = append(ids, C.size_t(v.Start), C.size_t(v.End))
			values = append(values, v.E, v.Area)
		}
	} else {
		for _, v := range fr.Members {
			ids = append(ids, C.size_t(v.Start), C.size_t(v.End))
			values = append(values, v.E, v.Area, v.Inertia)
			flags = append(flags, releaseCode(v.Release))
		}
	}
	for _, v := range supports {
		ids = append(ids, C.size_t(v.Node))
		values = append(values, v.Spring[:]...)
		for _, b := range v.Fix {
			flag := C.int32_t(0)
			if b {
				flag = 1
			}
			flags = append(flags, flag)
		}
	}
	for _, v := range loads {
		ids = append(ids, C.size_t(v.Node))
		values = append(values, v.Force[:]...)
	}
	if fr != nil {
		for _, v := range fr.MemberLoads {
			ids = append(ids, C.size_t(v.Member))
			values = append(values, v.Fef[:]...)
		}
	}
	var detail C.rm_frame_error_detail
	var code C.int32_t
	if reflect.TypeFor[T]().Size() == 4 {
		code = C.model_f32(C.int(op), (*C.size_t)(pointer(ids)), (*C.float)(scalars[T, float32](values)), (*C.int32_t)(pointer(flags)), C.size_t(len(nodes)), C.size_t(ne), C.size_t(len(supports)), C.size_t(len(loads)), C.size_t(nm), (*C.float)(scalars[T, float32](work)), C.size_t(len(work)), (*C.float)(scalars[T, float32](disp)), C.size_t(len(disp)), (*C.float)(scalars[T, float32](react)), C.size_t(len(react)), out.f32, C.size_t(count), &detail)
	} else {
		code = C.model(C.int(op), (*C.size_t)(pointer(ids)), (*C.double)(scalars[T, float64](values)), (*C.int32_t)(pointer(flags)), C.size_t(len(nodes)), C.size_t(ne), C.size_t(len(supports)), C.size_t(len(loads)), C.size_t(nm), (*C.double)(scalars[T, float64](work)), C.size_t(len(work)), (*C.double)(scalars[T, float64](disp)), C.size_t(len(disp)), (*C.double)(scalars[T, float64](react)), C.size_t(len(react)), out.f64, C.size_t(count), &detail)
	}
	return finish(code, &detail)
}

// TrussCheck calls the C API; units and errors match package frame.
func TrussCheck(f *frame.Truss[float64]) error {
	return modelCall[float64](f, nil, 0, nil, nil, nil, modelOut([]float64{}, false), 0)
}

// TrussSolve calls the C API; units and errors match package frame.
func TrussSolve(f *frame.Truss[float64], work, disp, react []float64) error {
	return modelCall[float64](f, nil, 1, work, disp, react, modelOut([]float64{}, false), 0)
}

// BarForces calls the C API; units and errors match package frame.
func BarForces(f *frame.Truss[float64], disp, out []float64) error {
	return modelCall[float64](f, nil, 2, nil, disp, nil, modelOut(out, false), len(out))
}

// FrameCheck calls the C API; units and errors match package frame.
func FrameCheck(f *frame.Frame[float64]) error {
	return modelCall[float64](nil, f, 3, nil, nil, nil, modelOut([]float64{}, false), 0)
}

// Solve calls the C API; units and errors match package frame.
func Solve(f *frame.Frame[float64], work, disp, react []float64) error {
	return modelCall[float64](nil, f, 4, work, disp, react, modelOut([]float64{}, false), 0)
}

// MemberEndForces calls the C API; units and errors match package frame.
func MemberEndForces(f *frame.Frame[float64], disp []float64, out [][6]float64) error {
	return modelCall[float64](nil, f, 5, nil, disp, nil, modelOut(out, false), len(out))
}

// TrussCheckF32 calls the C API; units and errors match package frame.
func TrussCheckF32(f *frame.Truss[float32]) error {
	return modelCall[float32](f, nil, 0, nil, nil, nil, modelOut([]float32{}, true), 0)
}

// TrussSolveF32 calls the C API; units and errors match package frame.
func TrussSolveF32(f *frame.Truss[float32], work, disp, react []float32) error {
	return modelCall[float32](f, nil, 1, work, disp, react, modelOut([]float32{}, true), 0)
}

// BarForcesF32 calls the C API; units and errors match package frame.
func BarForcesF32(f *frame.Truss[float32], disp, out []float32) error {
	return modelCall[float32](f, nil, 2, nil, disp, nil, modelOut(out, true), len(out))
}

// FrameCheckF32 calls the C API; units and errors match package frame.
func FrameCheckF32(f *frame.Frame[float32]) error {
	return modelCall[float32](nil, f, 3, nil, nil, nil, modelOut([]float32{}, true), 0)
}

// SolveF32 calls the C API; units and errors match package frame.
func SolveF32(f *frame.Frame[float32], work, disp, react []float32) error {
	return modelCall[float32](nil, f, 4, work, disp, react, modelOut([]float32{}, true), 0)
}

// MemberEndForcesF32 calls the C API; units and errors match package frame.
func MemberEndForcesF32(f *frame.Frame[float32], disp []float32, out [][6]float32) error {
	return modelCall[float32](nil, f, 5, nil, disp, nil, modelOut(out, true), len(out))
}
