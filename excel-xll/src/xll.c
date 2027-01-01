#include "xll_abi.h"
#include "ricemath_frame.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <minwindef.h>
#include <libloaderapi.h>
#define CAPACITY 16384
static ExcelCallback12 callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 entries[CAPACITY];
static _Thread_local double buffer[7][CAPACITY], out[CAPACITY];
static _Thread_local size_t length[7];
static XLOPER12 *finish(int32_t status, const double *values, size_t count) {
    int32_t kind = rm_frame_error_kind(status);
    result.xltype = xltypeErr; result.val.err = kind == RM_FRAME_INVALID_INPUT || kind == RM_FRAME_NO_VALUE ? xlerrNum : xlerrValue;
    if (status == RM_FRAME_OK) {
        for (size_t j = 0; j < count; ++j) { entries[j].xltype = xltypeNum; entries[j].val.num = values[j]; }
        result.xltype = xltypeMulti; result.val.array.lparray = entries; result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    }
    return &result;
}
static XLOPER12 *number_result(int32_t status, double value) {
    (void)finish(status, &value, 0);
    if (status == 0) { result.xltype = xltypeNum; result.val.num = value; } return &result;
}
static int index_value(double value, size_t *dest) {
    if (!(value > -HUGE_VAL && value < HUGE_VAL) || value < 0 || value >= 0x1p64 || trunc(value) != value) { return 0; }
    *dest = (size_t)value; return 1;
}
static int release_value(double value, int32_t *dest) {
    if (!(value > -HUGE_VAL && value < HUGE_VAL) || value < 0 || value > 3 || trunc(value) != value) { return 0; }
    *dest = (int32_t)value; return 1;
}
static int copy_range(const XLOPER12 *value, double *dest, size_t *count) {
    if ((value->xltype & ~(uint32_t)xlbitXLFree) != xltypeMulti || value->val.array.rows < 0 || value->val.array.columns < 0) { return 0; }
    size_t n = (size_t)value->val.array.rows * (size_t)value->val.array.columns;
    if (n > CAPACITY || (n != 0 && value->val.array.lparray == NULL)) { return 0; }
    for (size_t j = 0; j < n; ++j) {
        if (value->val.array.lparray[j].xltype != xltypeNum) { return 0; } dest[j] = value->val.array.lparray[j].val.num;
    }
    *count = n; return 1;
}
static int range(XLOPER12 *input, double *dest, size_t *count) {
    XLOPER12 converted = {0}; XLOPER12 target = {.val.integer = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &target};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &converted) != xlretSuccess) { return 0; }
    int valid = copy_range(&converted, dest, count); XLOPER12 *release[] = {&converted}; (void)callback(xlFree, 1, release, NULL); return valid;
}
typedef struct { rm_frame_frame frame; rm_frame_truss truss; size_t dofs; size_t n_members; size_t n_bars; } Model;
static _Thread_local double nodes[CAPACITY][2];
static _Thread_local rm_frame_member members[CAPACITY];
static _Thread_local rm_frame_bar bars[CAPACITY];
static _Thread_local rm_frame_support supports[CAPACITY];
static _Thread_local rm_frame_nodal_load loads[CAPACITY];
static _Thread_local rm_frame_member_load member_loads[CAPACITY];
static int decode_group1(const double *a, size_t count, size_t *position, int truss) {
    (void)truss;
    for (size_t j = 0; j < count; ++j) {
        size_t start = 0; size_t end = 0; if (!index_value(a[*position], &start) || !index_value(a[*position+1], &end)) { return 0; }
        if (truss != 0) { bars[j] = (rm_frame_bar){start, end, a[*position+2], a[*position+3]}; *position += 4; }
        else { int32_t release = 0; if (!release_value(a[*position+5], &release)) { return 0; } members[j] = (rm_frame_member){start, end, a[*position+2], a[*position+3], a[*position+4], release}; *position += 6; }
    }
    return 1;
}
static int decode_group2(const double *a, size_t count, size_t *position, int truss) {
    (void)truss;
    for (size_t j = 0; j < count; ++j) {
        if (!index_value(a[(*position)++], &supports[j].node)) { return 0; }
        for (size_t k = 0; k < 3; ++k) { double flag = a[(*position)++]; if (flag != 0 && flag != 1) { return 0; } supports[j].fix[k] = (int32_t)flag; }
        for (size_t k = 0; k < 3; ++k) { supports[j].spring[k] = a[(*position)++]; }
    }
    return 1;
}
static int decode_group3(const double *a, size_t count, size_t *position, int truss) {
    (void)truss;
    for (size_t j = 0; j < count; ++j) { if (!index_value(a[(*position)++], &loads[j].node)) { return 0; } for (size_t k = 0; k < 3; ++k) { loads[j].force[k] = a[(*position)++]; } }
    return 1;
}
static int decode_group4(const double *a, size_t count, size_t *position, int truss) {
    (void)truss;
    for (size_t j = 0; j < count; ++j) { if (!index_value(a[(*position)++], &member_loads[j].member)) { return 0; } for (size_t k = 0; k < 6; ++k) { member_loads[j].fef[k] = a[(*position)++]; } }
    return 1;
}
static int decode(const double *a, size_t size, int truss, Model *model) {
    size_t n[5] = {0}; size_t pos = truss != 0 ? 4 : 5;
    if (size < pos) { return 0; }
    for (size_t j = 0; j < pos; ++j) { if (!index_value(a[j], &n[j]) || n[j] > CAPACITY) { return 0; } }
    size_t required = pos + 2*n[0] + (truss != 0 ? 4 : 6)*n[1] + 7*n[2] + 4*n[3] + 7*n[4];
    if (required != size) { return 0; }
    for (size_t j = 0; j < n[0]; ++j) { nodes[j][0] = a[pos++]; nodes[j][1] = a[pos++]; }
    if (!decode_group1(a,n[1],&pos,truss)) { return 0; }
    if (!decode_group2(a,n[2],&pos,truss)) { return 0; }
    if (!decode_group3(a,n[3],&pos,truss)) { return 0; }
    if (!decode_group4(a,n[4],&pos,truss)) { return 0; }
    model->n_members = n[1]; model->n_bars = n[1]; model->dofs = n[0] * (truss != 0 ? 2 : 3);
    model->frame = (rm_frame_frame){(const double (*)[2])nodes,n[0],members,n[1],supports,n[2],loads,n[3],member_loads,n[4]};
    model->truss = (rm_frame_truss){(const double (*)[2])nodes,n[0],bars,n[1],supports,n[2],loads,n[3]}; return 1;
}

static XLOPER12 *S0(int32_t (*fn)(double e, double a, double i, double l, double out[36], rm_frame_error_detail *detail), double e, double a, double i, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, a, i, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S1(int32_t (*fn)(double e, double a, double i, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail), double e, double a, double i, XLOPER12 *start, XLOPER12 *end) {  if (!(range(start, buffer[0], &length[0]) && length[0] == 2 && range(end, buffer[1], &length[1]) && length[1] == 2)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, a, i, buffer[0], buffer[1], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S2(int32_t (*fn)(double e, double a, const double start[2], const double end[2], double out[16], rm_frame_error_detail *detail), double e, double a, XLOPER12 *start, XLOPER12 *end) {  if (!(range(start, buffer[0], &length[0]) && length[0] == 2 && range(end, buffer[1], &length[1]) && length[1] == 2)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 16; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, a, buffer[0], buffer[1], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S3(int32_t (*fn)(double e, double a, double i, double l, int32_t release, double out[36], rm_frame_error_detail *detail), double e, double a, double i, double l, double release) { int32_t release_checked = 0; if (!(release_value(release, &release_checked))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, a, i, l, release_checked, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S4(int32_t (*fn)(double l, const double fef[6], int32_t release, double out[6], rm_frame_error_detail *detail), double l, XLOPER12 *fef, double release) { int32_t release_checked = 0; if (!(range(fef, buffer[0], &length[0]) && length[0] == 6 && release_value(release, &release_checked))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(l, buffer[0], release_checked, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S5(int32_t (*fn)(double qx, double qy, const double start[2], const double end[2], double out[2], rm_frame_error_detail *detail), double qx, double qy, XLOPER12 *start, XLOPER12 *end) {  if (!(range(start, buffer[0], &length[0]) && length[0] == 2 && range(end, buffer[1], &length[1]) && length[1] == 2)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(qx, qy, buffer[0], buffer[1], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S6(int32_t (*fn)(double qy, const double start[2], const double end[2], double out[2], rm_frame_error_detail *detail), double qy, XLOPER12 *start, XLOPER12 *end) {  if (!(range(start, buffer[0], &length[0]) && length[0] == 2 && range(end, buffer[1], &length[1]) && length[1] == 2)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(qy, buffer[0], buffer[1], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S7(int32_t (*fn)(double w, double l, double out[6], rm_frame_error_detail *detail), double w, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(w, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S8(int32_t (*fn)(double w, double a, double b, double l, double out[6], rm_frame_error_detail *detail), double w, double a, double b, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(w, a, b, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S9(int32_t (*fn)(double p, double a, double l, double out[6], rm_frame_error_detail *detail), double p, double a, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(p, a, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S10(int32_t (*fn)(double m, double a, double l, double out[6], rm_frame_error_detail *detail), double m, double a, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(m, a, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S11(int32_t (*fn)(double w1, double w2, double a, double b, double l, double out[6], rm_frame_error_detail *detail), double w1, double w2, double a, double b, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(w1, w2, a, b, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S12(int32_t (*fn)(double n, double l, double out[6], rm_frame_error_detail *detail), double n, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(n, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S13(int32_t (*fn)(double p, double a, double l, double out[6], rm_frame_error_detail *detail), double p, double a, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(p, a, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S14(int32_t (*fn)(double e, double a, double i, double alpha, double dt, double dt_grad, double depth, double out[6], rm_frame_error_detail *detail), double e, double a, double i, double alpha, double dt, double dt_grad, double depth) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, a, i, alpha, dt, dt_grad, depth, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S15(int32_t (*fn)(const double q[6], double w, double n, double l, double x, double out[3], rm_frame_error_detail *detail), XLOPER12 *q, double w, double n, double l, double x) {  if (!(range(q, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 3; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], w, n, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S16(int32_t (*fn)(const double d[6], double e, double i, double w, double l, double x, double out[2], rm_frame_error_detail *detail), XLOPER12 *d, double e, double i, double w, double l, double x) {  if (!(range(d, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], e, i, w, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S17(int32_t (*fn)(double *a, size_t a_len, double *b, size_t n, rm_frame_error_detail *detail), XLOPER12 *a, XLOPER12 *b) {  if (!(range(a, buffer[0], &length[0]) && range(b, buffer[1], &length[1]))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = length[1]; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], length[0], buffer[1], length[1], NULL); if (status == 0) { memcpy(out, buffer[1], length[1] * sizeof(double)); } return finish(status, out, count); }
static XLOPER12 *S18(int32_t (*fn)(size_t n, size_t *out, rm_frame_error_detail *detail), double n) { size_t n_checked = 0; size_t integer = 0; if (!(index_value(n, &n_checked))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 1; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(n_checked, &integer, NULL); if (status == 0) { out[0] = (double)integer; } return number_result(status, out[0]); }
static XLOPER12 *S21(int32_t (*fn)(const rm_frame_truss *model, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 1, &model) && range(work, buffer[1], &length[1]) && range(disp, buffer[2], &length[2]) && range(react, buffer[3], &length[3]) && length[2] == model.dofs && length[3] == model.dofs)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2 * model.dofs; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.truss, buffer[1], length[1], buffer[2], length[2], buffer[3], length[3], NULL); if (status == 0) { memcpy(out, buffer[2], model.dofs * sizeof(double)); memcpy(out + model.dofs, buffer[3], model.dofs * sizeof(double)); } return finish(status, out, count); }
static XLOPER12 *S22(int32_t (*fn)(const rm_frame_truss *model, const double *disp, size_t disp_len, double *out, size_t out_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 1, &model) && range(disp, buffer[1], &length[1]) && range(output, buffer[2], &length[2]) && length[2] == model.n_bars)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = model.n_bars; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.truss, buffer[1], length[1], out, model.n_bars, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S23(int32_t (*fn)(const rm_frame_frame *model, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 0, &model) && range(work, buffer[1], &length[1]) && range(disp, buffer[2], &length[2]) && range(react, buffer[3], &length[3]) && length[2] == model.dofs && length[3] == model.dofs)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2 * model.dofs; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.frame, buffer[1], length[1], buffer[2], length[2], buffer[3], length[3], NULL); if (status == 0) { memcpy(out, buffer[2], model.dofs * sizeof(double)); memcpy(out + model.dofs, buffer[3], model.dofs * sizeof(double)); } return finish(status, out, count); }
static XLOPER12 *S24(int32_t (*fn)(const rm_frame_frame *model, const double *disp, size_t disp_len, double (*out)[6], size_t out_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 0, &model) && range(disp, buffer[1], &length[1]) && range(output, buffer[2], &length[2]) && length[2] == model.n_members * 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = model.n_members * 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.frame, buffer[1], length[1], (double (*)[6])out, model.n_members, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S25(int32_t (*fn)(const double q[6], double p, double a, double l, double x, double out[3], rm_frame_error_detail *detail), XLOPER12 *q, double p, double a, double l, double x) {  if (!(range(q, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 3; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], p, a, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S26(int32_t (*fn)(const double q[6], double w1, double w2, double a, double b, double l, double x, double out[3], rm_frame_error_detail *detail), XLOPER12 *q, double w1, double w2, double a, double b, double l, double x) {  if (!(range(q, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 3; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], w1, w2, a, b, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S27(int32_t (*fn)(const double q[6], double m, double a, double l, double x, double out[3], rm_frame_error_detail *detail), XLOPER12 *q, double m, double a, double l, double x) {  if (!(range(q, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 3; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], m, a, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S28(int32_t (*fn)(const double d[6], double e, double i, double p, double a, double l, double x, double out[2], rm_frame_error_detail *detail), XLOPER12 *d, double e, double i, double p, double a, double l, double x) {  if (!(range(d, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], e, i, p, a, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S29(int32_t (*fn)(const double d[6], double e, double i, double m, double a, double l, double x, double out[2], rm_frame_error_detail *detail), XLOPER12 *d, double e, double i, double m, double a, double l, double x) {  if (!(range(d, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], e, i, m, a, l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S30(int32_t (*fn)(const double d[6], double e, double i, const double load[4], double l, double x, double out[2], rm_frame_error_detail *detail), XLOPER12 *d, double e, double i, XLOPER12 *load, double l, double x) {  if (!(range(d, buffer[0], &length[0]) && length[0] == 6 && range(load, buffer[1], &length[1]) && length[1] == 4)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(buffer[0], e, i, buffer[1], l, x, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S31(int32_t (*fn)(double n, double l, double out[36], rm_frame_error_detail *detail), double n, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(n, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S32(int32_t (*fn)(double n, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail), double n, XLOPER12 *start, XLOPER12 *end) {  if (!(range(start, buffer[0], &length[0]) && length[0] == 2 && range(end, buffer[1], &length[1]) && length[1] == 2)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(n, buffer[0], buffer[1], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S33(int32_t (*fn)(const rm_frame_frame *model, const double *axial, size_t axial_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 0, &model) && range(axial, buffer[1], &length[1]) && range(work, buffer[2], &length[2]) && range(disp, buffer[3], &length[3]) && range(react, buffer[4], &length[4]) && length[3] == model.dofs && length[4] == model.dofs)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2 * model.dofs; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.frame, buffer[1], length[1], buffer[2], length[2], buffer[3], length[3], buffer[4], length[4], NULL); if (status == 0) { memcpy(out, buffer[3], model.dofs * sizeof(double)); memcpy(out + model.dofs, buffer[4], model.dofs * sizeof(double)); } return finish(status, out, count); }
static XLOPER12 *S34(int32_t (*fn)(const rm_frame_frame *model, size_t max_iter, double tol, double *axial, size_t axial_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, size_t *iterations, rm_frame_error_detail *detail), XLOPER12 *model_input, double max_iter, double tol, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { Model model; size_t max_iter_checked = 0; size_t steps = 0; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 0, &model) && index_value(max_iter, &max_iter_checked) && range(axial, buffer[1], &length[1]) && range(work, buffer[2], &length[2]) && range(disp, buffer[3], &length[3]) && range(react, buffer[4], &length[4]) && length[3] == model.dofs && length[4] == model.dofs)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2 * model.dofs + model.n_members + 1; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.frame, max_iter_checked, tol, buffer[1], length[1], buffer[2], length[2], buffer[3], length[3], buffer[4], length[4], &steps, NULL); if (status == 0) { memcpy(out, buffer[3], model.dofs * sizeof(double)); memcpy(out + model.dofs, buffer[4], model.dofs * sizeof(double)); memcpy(out + 2 * model.dofs, buffer[1], model.n_members * sizeof(double)); out[2 * model.dofs + model.n_members] = (double)steps; } return finish(status, out, count); }
static XLOPER12 *S35(int32_t (*fn)(const rm_frame_frame *model, const double *prescribed, size_t prescribed_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 0, &model) && range(prescribed, buffer[1], &length[1]) && range(work, buffer[2], &length[2]) && range(disp, buffer[3], &length[3]) && range(react, buffer[4], &length[4]) && length[3] == model.dofs && length[4] == model.dofs)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2 * model.dofs; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.frame, buffer[1], length[1], buffer[2], length[2], buffer[3], length[3], buffer[4], length[4], NULL); if (status == 0) { memcpy(out, buffer[3], model.dofs * sizeof(double)); memcpy(out + model.dofs, buffer[4], model.dofs * sizeof(double)); } return finish(status, out, count); }
static XLOPER12 *S36(int32_t (*fn)(size_t n, size_t work, size_t disp, size_t react, size_t *out, rm_frame_error_detail *detail), double n, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { size_t n_checked = 0; size_t integer = 0; if (!(index_value(n, &n_checked) && range(work, buffer[0], &length[0]) && range(disp, buffer[1], &length[1]) && range(react, buffer[2], &length[2]))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 1; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(n_checked, length[0], length[1], length[2], &integer, NULL); if (status == 0) { out[0] = (double)integer; } return number_result(status, out[0]); }
static XLOPER12 *S37(int32_t (*fn)(double e, double g, double a, double a_shear, double i, double l, double out[36], rm_frame_error_detail *detail), double e, double g, double a, double a_shear, double i, double l) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, g, a, a_shear, i, l, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S38(int32_t (*fn)(double e, double g, double a, double a_shear, double i, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail), double e, double g, double a, double a_shear, double i, XLOPER12 *start, XLOPER12 *end) {  if (!(range(start, buffer[0], &length[0]) && length[0] == 2 && range(end, buffer[1], &length[1]) && length[1] == 2)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, g, a, a_shear, i, buffer[0], buffer[1], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S39(int32_t (*fn)(double e, double a, double i, double l, double k1, double k2, double out[36], rm_frame_error_detail *detail), double e, double a, double i, double l, double k1, double k2) {  if (!(1)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 36; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, a, i, l, k1, k2, out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S40(int32_t (*fn)(double e, double i, double l, double k1, double k2, const double fef[6], double out[6], rm_frame_error_detail *detail), double e, double i, double l, double k1, double k2, XLOPER12 *fef) {  if (!(range(fef, buffer[0], &length[0]) && length[0] == 6)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 6; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(e, i, l, k1, k2, buffer[0], out, NULL); if (status == 0) {  } return finish(status, out, count); }
static XLOPER12 *S41(int32_t (*fn)(const rm_frame_truss *model, const double *strain, size_t strain_len, const double *prescribed, size_t prescribed_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 1, &model) && range(strain, buffer[1], &length[1]) && range(prescribed, buffer[2], &length[2]) && range(work, buffer[3], &length[3]) && range(disp, buffer[4], &length[4]) && range(react, buffer[5], &length[5]) && length[4] == model.dofs && length[5] == model.dofs)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = 2 * model.dofs; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.truss, buffer[1], length[1], buffer[2], length[2], buffer[3], length[3], buffer[4], length[4], buffer[5], length[5], NULL); if (status == 0) { memcpy(out, buffer[4], model.dofs * sizeof(double)); memcpy(out + model.dofs, buffer[5], model.dofs * sizeof(double)); } return finish(status, out, count); }
static XLOPER12 *S42(int32_t (*fn)(const rm_frame_truss *model, const double *strain, size_t strain_len, const double *disp, size_t disp_len, double *out, size_t out_len, rm_frame_error_detail *detail), XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *disp, XLOPER12 *output) { Model model; if (!(range(model_input, buffer[0], &length[0]) && decode(buffer[0], length[0], 1, &model) && range(strain, buffer[1], &length[1]) && range(disp, buffer[2], &length[2]) && range(output, buffer[3], &length[3]) && length[3] == model.n_bars)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } size_t count = model.n_bars; if (count > CAPACITY) { return finish(RM_FRAME_INVALID_INPUT, out, 0); } int32_t status = fn(&model.truss, buffer[1], length[1], buffer[2], length[2], out, model.n_bars, NULL); if (status == 0) {  } return finish(status, out, count); }
/* 3-D member functions. Matrices and vectors spill as one row, row-major. */
static int vector3(XLOPER12 *input, size_t slot) { return range(input, buffer[slot], &length[slot]) && length[slot] == 3; }
static XLOPER12 *S43(int32_t (*fn)(const double start[3], const double end[3], const double up[3], double out[9], rm_frame_error_detail *detail), XLOPER12 *start, XLOPER12 *end, XLOPER12 *up) {
    if (!(vector3(start, 0) && vector3(end, 1) && vector3(up, 2))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(buffer[0], buffer[1], buffer[2], out, NULL); return finish(status, out, 9);
}
static XLOPER12 *S44(int32_t (*fn)(double e, double g, double area, double iy, double iz, double j, double l, double out[144], rm_frame_error_detail *detail), double e, double g, double area, double iy, double iz, double j, double l) {
    int32_t status = fn(e, g, area, iy, iz, j, l, out, NULL); return finish(status, out, 144);
}
static XLOPER12 *S45(int32_t (*fn)(double e, double g, double area, double iy, double iz, double j, const double start[3], const double end[3], const double up[3], double out[144], rm_frame_error_detail *detail), double e, double g, double area, double iy, double iz, double j, XLOPER12 *start, XLOPER12 *end, XLOPER12 *up) {
    if (!(vector3(start, 0) && vector3(end, 1) && vector3(up, 2))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(e, g, area, iy, iz, j, buffer[0], buffer[1], buffer[2], out, NULL); return finish(status, out, 144);
}
static XLOPER12 *S46(int32_t (*fn)(double first_order, double p, double p_cr, double *out, rm_frame_error_detail *detail), double first_order, double p, double p_cr) {
    int32_t status = fn(first_order, p, p_cr, out, NULL); return number_result(status, out[0]);
}
static XLOPER12 *S47(int32_t (*fn)(const double *cases, const double *factors, size_t count, size_t len, double *out, rm_frame_error_detail *detail), XLOPER12 *factors, XLOPER12 *cases) {
    if (!(range(factors, buffer[0], &length[0]) && range(cases, buffer[1], &length[1]) && length[0] != 0 && length[1] % length[0] == 0)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    size_t len = length[1] / length[0];
    int32_t status = fn(buffer[1], buffer[0], length[0], len, out, NULL); return finish(status, out, len);
}
static XLOPER12 *S48(int32_t (*fn)(double c, double s, double t[9], rm_frame_error_detail *detail), double c, double s) {
    int32_t status = fn(c, s, out, NULL);
    return finish(status, out, 9);
}
static XLOPER12 *S49(int32_t (*fn)(double *k, size_t k_len, double *f, size_t n, size_t node, double c, double s, rm_frame_error_detail *detail), XLOPER12 *k, XLOPER12 *f, double node, double c, double s) {
    size_t at = 0;
    if (!(range(k, buffer[0], &length[0]) && range(f, buffer[1], &length[1]) && index_value(node, &at) && length[0] + length[1] <= CAPACITY)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(buffer[0], length[0], buffer[1], length[1], at, c, s, NULL);
    if (status == 0) { memcpy(out, buffer[0], length[0] * sizeof(double)); memcpy(out + length[0], buffer[1], length[1] * sizeof(double)); }
    return finish(status, out, length[0] + length[1]);
}
static XLOPER12 *S50(int32_t (*fn)(double *v, size_t n, size_t node, double c, double s, rm_frame_error_detail *detail), XLOPER12 *v, double node, double c, double s) {
    size_t at = 0;
    if (!(range(v, buffer[0], &length[0]) && index_value(node, &at))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(buffer[0], length[0], at, c, s, NULL);
    return finish(status, buffer[0], length[0]);
}
static XLOPER12 *S51(int32_t (*fn)(const double *a, size_t a_len, size_t n, size_t *bw, rm_frame_error_detail *detail), XLOPER12 *a, double n) {
    size_t order = 0; size_t width = 0;
    if (!(range(a, buffer[0], &length[0]) && index_value(n, &order))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(buffer[0], length[0], order, &width, NULL);
    return number_result(status, (double)width);
}
static XLOPER12 *S52(int32_t (*fn)(const double *a, size_t a_len, size_t n, size_t bw, double *band, size_t band_len, rm_frame_error_detail *detail), XLOPER12 *a, double n, double bw) {
    size_t order = 0; size_t width = 0;
    if (!(range(a, buffer[0], &length[0]) && index_value(n, &order) && index_value(bw, &width) && order <= CAPACITY && width < CAPACITY && order * (width + 1) <= CAPACITY)) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    size_t count = order * (width + 1);
    int32_t status = fn(buffer[0], length[0], order, width, out, count, NULL);
    return finish(status, out, count);
}
static XLOPER12 *S53(int32_t (*fn)(double *band, size_t band_len, size_t bw, double *b, size_t n, rm_frame_error_detail *detail), XLOPER12 *band, double bw, XLOPER12 *b) {
    size_t width = 0;
    if (!(range(band, buffer[0], &length[0]) && index_value(bw, &width) && range(b, buffer[1], &length[1]))) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(buffer[0], length[0], width, buffer[1], length[1], NULL);
    return finish(status, buffer[1], length[1]);
}
/* Model validation returns a scalar success marker, without solving. */
static XLOPER12 *S54(int32_t (*fn)(const rm_frame_truss *, rm_frame_error_detail *), XLOPER12 *input) {
    Model model;
    if (!(range(input, buffer[0], &length[0]) && decode(buffer[0], length[0], 1, &model))) {
        return number_result(RM_FRAME_INVALID_INPUT, 0);
    }
    return number_result(fn(&model.truss, NULL), 1);
}
static XLOPER12 *S55(int32_t (*fn)(const rm_frame_frame *, rm_frame_error_detail *), XLOPER12 *input) {
    Model model;
    if (!(range(input, buffer[0], &length[0]) && decode(buffer[0], length[0], 0, &model))) {
        return number_result(RM_FRAME_INVALID_INPUT, 0);
    }
    return number_result(fn(&model.frame, NULL), 1);
}
static XLOPER12 *S56(const char *(*fn)(void), int unused) {
    static _Thread_local XCHAR text[256];
    (void)unused;
    const char *value = fn();
    size_t count = strlen(value);
    if (count > 255) { return number_result(RM_FRAME_INVALID_INPUT, 0); }
    text[0] = (XCHAR)count;
    for (size_t j = 0; j < count; ++j) { text[j + 1] = (XCHAR)(unsigned char)value[j]; }
    result.xltype = xltypeStr; result.val.str = text;
    return &result;
}
#include "udf_u_run.h"
#define EXPAND(...) __VA_ARGS__
#define SHAPE(name, shape, params, forward, type, names) \
    static const char shape##_type[] = {type}; static const char shape##_names[] = {names}; \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(EXPAND params); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(EXPAND params) { return shape(rm_frame_##name, EXPAND forward); }
#include "udf_list.h"
#undef SHAPE
static int register_one(XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *arguments, const char *help) {
    const char *texts[] = {procedure, type, name, arguments, "", "ricemath frame", "", "", help};
    XCHAR strings[9][256] = {{0}};
    XLOPER12 values[9] = {0}; XLOPER12 *args[10] = {module}; XLOPER12 answer = {0};
    for (size_t i = 0; i < 9; ++i) {
        size_t text_length = strlen(texts[i]);
        if (text_length > 255) { return 0; }
        strings[i][0] = (XCHAR)text_length;
        for (size_t j = 0; j < text_length; ++j) { strings[i][j + 1] = (unsigned char)texts[i][j]; }
        values[i].xltype = xltypeStr; values[i].val.str = strings[i]; args[i + 1] = &values[i];
    }
    XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum}; args[5] = &macro_type;
    return callback(xlfRegister, 10, args, &answer) == xlretSuccess && answer.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(address) == sizeof(callback), "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    static const struct { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; } registrations[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_type, "FRAME." #id, shape##_names, help},
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, m, rel, type, names, help) {"xll_" #name "_u", type, "FRAME." #id, names, help},
#include "udf_u.h"
#undef UDFU
    };
    for (size_t j = 0; j < sizeof(registrations)/sizeof(registrations[0]); ++j) {
        if (!register_one(&module,registrations[j].procedure,registrations[j].type,registrations[j].name,registrations[j].arguments,registrations[j].help)) { ok = 0; }
    }
    XLOPER12 *release[] = {&module}; (void)callback(xlFree, 1, release, NULL);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR title[] = {14, 'r','i','c','e','m','a','t','h',' ','f','r','a','m','e'};
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.integer == 1))) {
        result.xltype = xltypeStr; result.val.str = title;
    }
    return &result;
}
