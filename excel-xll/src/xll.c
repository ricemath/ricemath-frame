#include "xll_abi.h"
#include "ricemath_frame.h"
#include <string.h>
#include <stddef.h>
#include <corecrt.h>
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
#define EXPAND(...) __VA_ARGS__
#define SHAPE(shape, params, forward, prototype, body, type, names, replay) \
    static const char shape##_type[] = (type); static const char shape##_names[] = (names); \
    static XLOPER12 *shape(int32_t (*fn) prototype, EXPAND params) { EXPAND body } // NOLINT(bugprone-macro-parentheses): Parameters and bodies are declaration tokens.
#include "udf_list.h"
#undef SHAPE
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name params_invalid;
#undef UDF
#define SHAPE(shape, params, forward, prototype, body, type, names, replay) \
    typedef XLOPER12 *(WINAPI *shape##_pointer) params; // NOLINT(bugprone-macro-parentheses): The tuple is a parameter declaration.
#include "udf_list.h"
#undef SHAPE
#define EXPORT_S0(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double l) { return S0(rm_frame_##name, e, a, i, l); }
#define EXPORT_S1(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, XLOPER12 *start, XLOPER12 *end); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, XLOPER12 *start, XLOPER12 *end) { return S1(rm_frame_##name, e, a, i, start, end); }
#define EXPORT_S2(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, XLOPER12 *start, XLOPER12 *end); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, XLOPER12 *start, XLOPER12 *end) { return S2(rm_frame_##name, e, a, start, end); }
#define EXPORT_S3(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double l, double release); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double l, double release) { return S3(rm_frame_##name, e, a, i, l, release); }
#define EXPORT_S4(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double l, XLOPER12 *fef, double release); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double l, XLOPER12 *fef, double release) { return S4(rm_frame_##name, l, fef, release); }
#define EXPORT_S5(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double qx, double qy, XLOPER12 *start, XLOPER12 *end); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double qx, double qy, XLOPER12 *start, XLOPER12 *end) { return S5(rm_frame_##name, qx, qy, start, end); }
#define EXPORT_S6(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double qy, XLOPER12 *start, XLOPER12 *end); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double qy, XLOPER12 *start, XLOPER12 *end) { return S6(rm_frame_##name, qy, start, end); }
#define EXPORT_S7(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w, double l) { return S7(rm_frame_##name, w, l); }
#define EXPORT_S8(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w, double a, double b, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w, double a, double b, double l) { return S8(rm_frame_##name, w, a, b, l); }
#define EXPORT_S9(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double p, double a, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double p, double a, double l) { return S9(rm_frame_##name, p, a, l); }
#define EXPORT_S10(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double m, double a, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double m, double a, double l) { return S10(rm_frame_##name, m, a, l); }
#define EXPORT_S11(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w1, double w2, double a, double b, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w1, double w2, double a, double b, double l) { return S11(rm_frame_##name, w1, w2, a, b, l); }
#define EXPORT_S12(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double l) { return S12(rm_frame_##name, n, l); }
#define EXPORT_S13(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double p, double a, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double p, double a, double l) { return S13(rm_frame_##name, p, a, l); }
#define EXPORT_S14(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double alpha, double dt, double dt_grad, double depth); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double alpha, double dt, double dt_grad, double depth) { return S14(rm_frame_##name, e, a, i, alpha, dt, dt_grad, depth); }
#define EXPORT_S15(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double w, double n, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double w, double n, double l, double x) { return S15(rm_frame_##name, q, w, n, l, x); }
#define EXPORT_S16(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, double w, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, double w, double l, double x) { return S16(rm_frame_##name, d, e, i, w, l, x); }
#define EXPORT_S17(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) { return S17(rm_frame_##name, a, b); }
#define EXPORT_S18(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n) { return S18(rm_frame_##name, n); }
#define EXPORT_S21(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S21(rm_frame_##name, model_input, work, disp, react); }
#define EXPORT_S22(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output) { return S22(rm_frame_##name, model_input, disp, output); }
#define EXPORT_S23(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S23(rm_frame_##name, model_input, work, disp, react); }
#define EXPORT_S24(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output) { return S24(rm_frame_##name, model_input, disp, output); }
#define EXPORT_S25(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double p, double a, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double p, double a, double l, double x) { return S25(rm_frame_##name, q, p, a, l, x); }
#define EXPORT_S26(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double w1, double w2, double a, double b, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double w1, double w2, double a, double b, double l, double x) { return S26(rm_frame_##name, q, w1, w2, a, b, l, x); }
#define EXPORT_S27(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double m, double a, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *q, double m, double a, double l, double x) { return S27(rm_frame_##name, q, m, a, l, x); }
#define EXPORT_S28(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, double p, double a, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, double p, double a, double l, double x) { return S28(rm_frame_##name, d, e, i, p, a, l, x); }
#define EXPORT_S29(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, double m, double a, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, double m, double a, double l, double x) { return S29(rm_frame_##name, d, e, i, m, a, l, x); }
#define EXPORT_S30(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, XLOPER12 *load, double l, double x); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *d, double e, double i, XLOPER12 *load, double l, double x) { return S30(rm_frame_##name, d, e, i, load, l, x); }
#define EXPORT_S31(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double l) { return S31(rm_frame_##name, n, l); }
#define EXPORT_S32(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, XLOPER12 *start, XLOPER12 *end); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, XLOPER12 *start, XLOPER12 *end) { return S32(rm_frame_##name, n, start, end); }
#define EXPORT_S33(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S33(rm_frame_##name, model_input, axial, work, disp, react); }
#define EXPORT_S34(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, double max_iter, double tol, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, double max_iter, double tol, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S34(rm_frame_##name, model_input, max_iter, tol, axial, work, disp, react); }
#define EXPORT_S35(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S35(rm_frame_##name, model_input, prescribed, work, disp, react); }
#define EXPORT_S36(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S36(rm_frame_##name, n, work, disp, react); }
#define EXPORT_S37(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double g, double a, double a_shear, double i, double l); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double g, double a, double a_shear, double i, double l) { return S37(rm_frame_##name, e, g, a, a_shear, i, l); }
#define EXPORT_S38(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double g, double a, double a_shear, double i, XLOPER12 *start, XLOPER12 *end); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double g, double a, double a_shear, double i, XLOPER12 *start, XLOPER12 *end) { return S38(rm_frame_##name, e, g, a, a_shear, i, start, end); }
#define EXPORT_S39(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double l, double k1, double k2); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double a, double i, double l, double k1, double k2) { return S39(rm_frame_##name, e, a, i, l, k1, k2); }
#define EXPORT_S40(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double i, double l, double k1, double k2, XLOPER12 *fef); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double e, double i, double l, double k1, double k2, XLOPER12 *fef) { return S40(rm_frame_##name, e, i, l, k1, k2, fef); }
#define EXPORT_S41(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) { return S41(rm_frame_##name, model_input, strain, prescribed, work, disp, react); }
#define EXPORT_S42(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *disp, XLOPER12 *output); __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *disp, XLOPER12 *output) { return S42(rm_frame_##name, model_input, strain, disp, output); }
#define UDF(name, id, shape, help) EXPORT_##shape(name)
#include "udf_list.h"
#undef UDF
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
