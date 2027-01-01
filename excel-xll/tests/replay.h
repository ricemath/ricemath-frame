/* Included by harness.c: replay the native records through loaded UDF pointers. */
#include <stdlib.h>
#include <stddef.h>
#include <inttypes.h>
#define REPLAY_CAPACITY 16384
static XLOPER12 *replay_S54(FARPROC address, const double *scalars, XLOPER12 **ranges) {
    XLOPER12 *(WINAPI *fn)(XLOPER12 *) = NULL;
    memcpy((void *)&fn, (const void *)&address, sizeof(fn)); (void)scalars;
    return ranges == NULL ? NULL : fn(ranges[0]);
}
#define replay_S55 replay_S54
static XLOPER12 *replay_S56(FARPROC address, const double *scalars, XLOPER12 **ranges) {
    XLOPER12 *(WINAPI *fn)(void) = NULL;
    memcpy((void *)&fn, (const void *)&address, sizeof(fn)); (void)scalars; (void)ranges;
    return fn();
}
static XLOPER12 *replay_S0(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double a, double i, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3]); }
static XLOPER12 *replay_S1(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double a, double i, XLOPER12 *start, XLOPER12 *end) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], ranges[0], ranges[1]); }
static XLOPER12 *replay_S2(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double a, XLOPER12 *start, XLOPER12 *end) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], ranges[0], ranges[1]); }
static XLOPER12 *replay_S3(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double a, double i, double l, double release) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4]); }
static XLOPER12 *replay_S4(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double l, XLOPER12 *fef, double release) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], ranges[0], scalars[1]); }
static XLOPER12 *replay_S5(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double qx, double qy, XLOPER12 *start, XLOPER12 *end) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], ranges[0], ranges[1]); }
static XLOPER12 *replay_S6(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double qy, XLOPER12 *start, XLOPER12 *end) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], ranges[0], ranges[1]); }
static XLOPER12 *replay_S7(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double w, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1]); }
static XLOPER12 *replay_S8(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double w, double a, double b, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3]); }
static XLOPER12 *replay_S9(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double p, double a, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2]); }
static XLOPER12 *replay_S10(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double m, double a, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2]); }
static XLOPER12 *replay_S11(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double w1, double w2, double a, double b, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4]); }
static XLOPER12 *replay_S12(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double n, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1]); }
static XLOPER12 *replay_S13(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double p, double a, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2]); }
static XLOPER12 *replay_S14(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double a, double i, double alpha, double dt, double dt_grad, double depth) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5], scalars[6]); }
static XLOPER12 *replay_S15(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *q, double w, double n, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3]); }
static XLOPER12 *replay_S16(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *d, double e, double i, double w, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3], scalars[4]); }
static XLOPER12 *replay_S17(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *a, XLOPER12 *b) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1]); }
static XLOPER12 *replay_S18(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double n) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0]); }
static XLOPER12 *replay_S21(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2], ranges[3]); }
static XLOPER12 *replay_S22(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2]); }
static XLOPER12 *replay_S23(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2], ranges[3]); }
static XLOPER12 *replay_S24(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *disp, XLOPER12 *output) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2]); }
static XLOPER12 *replay_S25(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *q, double p, double a, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3]); }
static XLOPER12 *replay_S26(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *q, double w1, double w2, double a, double b, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5]); }
static XLOPER12 *replay_S27(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *q, double m, double a, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3]); }
static XLOPER12 *replay_S28(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *d, double e, double i, double p, double a, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5]); }
static XLOPER12 *replay_S29(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *d, double e, double i, double m, double a, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5]); }
static XLOPER12 *replay_S30(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *d, double e, double i, XLOPER12 *load, double l, double x) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], ranges[1], scalars[2], scalars[3]); }
static XLOPER12 *replay_S31(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double n, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1]); }
static XLOPER12 *replay_S32(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double n, XLOPER12 *start, XLOPER12 *end) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], ranges[0], ranges[1]); }
static XLOPER12 *replay_S33(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2], ranges[3], ranges[4]); }
static XLOPER12 *replay_S34(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, double max_iter, double tol, XLOPER12 *axial, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], ranges[1], ranges[2], ranges[3], ranges[4]); }
static XLOPER12 *replay_S35(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2], ranges[3], ranges[4]); }
static XLOPER12 *replay_S36(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double n, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], ranges[0], ranges[1], ranges[2]); }
static XLOPER12 *replay_S37(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double g, double a, double a_shear, double i, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5]); }
static XLOPER12 *replay_S38(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double g, double a, double a_shear, double i, XLOPER12 *start, XLOPER12 *end) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], ranges[0], ranges[1]); }
static XLOPER12 *replay_S39(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double a, double i, double l, double k1, double k2) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5]); }
static XLOPER12 *replay_S40(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double i, double l, double k1, double k2, XLOPER12 *fef) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], ranges[0]); }
static XLOPER12 *replay_S41(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *prescribed, XLOPER12 *work, XLOPER12 *disp, XLOPER12 *react) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2], ranges[3], ranges[4], ranges[5]); }
static XLOPER12 *replay_S42(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *model_input, XLOPER12 *strain, XLOPER12 *disp, XLOPER12 *output) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2], ranges[3]); }
static XLOPER12 *replay_S48(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double cos, double sin) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1]); }
static XLOPER12 *replay_S49(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *k, XLOPER12 *f, double node, double cos, double sin) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], scalars[0], scalars[1], scalars[2]); }
static XLOPER12 *replay_S50(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *v, double node, double cos, double sin) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1], scalars[2]); }
static XLOPER12 *replay_S51(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *a, double n) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0]); }
static XLOPER12 *replay_S52(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *a, double n, double bw) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], scalars[1]); }
static XLOPER12 *replay_S53(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *band, double bw, XLOPER12 *b) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], scalars[0], ranges[1]); }
static const char *const function_names[] = {"frame_local_stiffness","frame_global_stiffness","truss_global_stiffness","released_local_stiffness","released_fixed_end","local_load","projected_load","fef_uniform","fef_partial_uniform","fef_point","fef_couple","fef_linear","fef_axial_uniform","fef_axial_point","fef_thermal","section_forces","section_deflection","ldlt_solve","work_len","truss_check","frame_check","truss_solve","bar_forces","frame_solve","member_end_forces","section_forces_point","section_forces_linear","section_forces_couple","section_deflection_point","section_deflection_couple","section_deflection_linear","frame_local_geometric_stiffness","frame_global_geometric_stiffness","frame_solve_with_axial","frame_solve_p_delta","frame_solve_prescribed","check_slices","timoshenko_local_stiffness","timoshenko_global_stiffness","spring_local_stiffness","spring_fixed_end","truss_solve_imposed","bar_forces_imposed"};
static XLOPER12 *replay_S43(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *start, XLOPER12 *end, XLOPER12 *up) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1], ranges[2]); }
static XLOPER12 *replay_S44(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double g, double area, double iy, double iz, double j, double l) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5], scalars[6]); }
static XLOPER12 *replay_S45(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double e, double g, double area, double iy, double iz, double j, XLOPER12 *start, XLOPER12 *end, XLOPER12 *up) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2], scalars[3], scalars[4], scalars[5], ranges[0], ranges[1], ranges[2]); }
static XLOPER12 *replay_S46(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(double first_order, double p, double p_cr) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(scalars[0], scalars[1], scalars[2]); }
static XLOPER12 *replay_S47(FARPROC address, const double *scalars, XLOPER12 **ranges) { XLOPER12 *(WINAPI *fn)(XLOPER12 *factors, XLOPER12 *cases) = NULL; memcpy((void *)&fn,(const void *)&address,sizeof(fn)); (void)scalars; (void)ranges; return fn(ranges[0], ranges[1]); }
static XLOPER12 *invoke_udf(HMODULE dll, const char *name, const double *scalars, XLOPER12 **ranges) {
    static const struct { const char *name; XLOPER12 *(*call)(FARPROC,const double *,XLOPER12 **); } dispatch[] = {
#define UDF(name, id, shape, help) {#name,replay_##shape},
#include "udf_list.h"
#undef UDF
    };
    for (size_t j = 0; j < sizeof(dispatch)/sizeof(dispatch[0]); ++j) {
        if (strcmp(name,dispatch[j].name) == 0) { FARPROC address = GetProcAddress(dll,procedures[j]); return address == NULL ? NULL : dispatch[j].call(address,scalars,ranges); }
    } return NULL;
}
static int parse_bits(char *text, double *values, size_t *count) {
    *count = 0; if (strcmp(text, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        uint64_t bits = 0; char *end = NULL;
        if (*count == REPLAY_CAPACITY || strlen(part) != 16) { return 0; }
        bits = strtoull(part, &end, 16); if (*end != '\0') { return 0; }
        memcpy(&values[(*count)++], &bits, sizeof(bits));
    }
    return 1;
}
static int whole(double v, size_t *n) {
    if (!(v >= 0 && v <= REPLAY_CAPACITY)) { return 0; } *n = (size_t)v; return (double)*n == v;
}
static XLOPER12 replay_cells[7][REPLAY_CAPACITY], replay_ranges[7];
static double zeros[REPLAY_CAPACITY];
static int set_range(size_t slot, const double *values, size_t size) {
    if (slot >= 7 || size > REPLAY_CAPACITY) { return 0; }
    for (size_t j = 0; j < size; ++j) { replay_cells[slot][j].xltype = xltypeNum; replay_cells[slot][j].val.num = values[j]; }
    replay_ranges[slot] = (XLOPER12){.val.array = {replay_cells[slot], 1, (int32_t)size}, .xltype = xltypeMulti}; return 1;
}
static int model_tail(size_t fid, const double *rest, size_t left, size_t dofs, size_t work, size_t members_count, double *scalars) {
    size_t slot = 1;
    if (fid >= 41) {
        size_t strain = 0; if (left == 0 || !whole(rest[0], &strain) || strain >= left) { return 0; }
        if (!set_range(slot++, rest + 1, strain)) { return 0; } rest += strain + 1; left -= strain + 1;
        if (!set_range(slot++, rest, left)) { return 0; }
        if (fid == 42) { return set_range(slot, zeros, members_count); }
    } else if (fid == 33 || fid == 35) { if (!set_range(slot++, rest, left)) { return 0; } }
    else if (fid == 34) { if (left != 2) { return 0; } scalars[0] = rest[0]; scalars[1] = rest[1]; if (!set_range(slot++, zeros, members_count)) { return 0; } }
    return set_range(slot, zeros, work) && set_range(slot+1, zeros, dofs) && set_range(slot+2, zeros, dofs);
}
static int model_inputs(size_t fid, const double *a, size_t size, double *scalars) {
    int truss = fid == 21 || fid == 22 || fid == 41 || fid == 42;
    size_t n[5] = {0}; size_t head = truss != 0 ? 4 : 5;
    if (size < head) { return 0; }
    for (size_t j = 0; j < head; ++j) { if (!whole(a[j], &n[j])) { return 0; } }
    size_t pos = head + 2*n[0] + (truss != 0 ? 4 : 6)*n[1] + 7*n[2] + 4*n[3] + 7*n[4];
    size_t dofs = n[0] * (truss != 0 ? 2 : 3); size_t work = dofs * (dofs + 1);
    if (pos > size || work > REPLAY_CAPACITY || !set_range(0, a, pos)) { return 0; }
    const double *rest = a + pos; size_t left = size - pos;
    if (fid == 22 || fid == 24) { return set_range(1, rest, left) && set_range(2, zeros, n[1] * (fid == 24 ? 6 : 1)); }
    return model_tail(fid,rest,left,dofs,work,n[1],scalars);
}
static int fixed_inputs(size_t fid, const double *a, size_t size, double *scalars) {
    static const int widths[43][9] = {
        [0] = {0,0,0,0,-1},
        [1] = {0,0,0,2,2,-1},
        [2] = {0,0,2,2,-1},
        [3] = {0,0,0,0,0,-1},
        [4] = {0,6,0,-1},
        [5] = {0,0,2,2,-1},
        [6] = {0,2,2,-1},
        [7] = {0,0,-1},
        [8] = {0,0,0,0,-1},
        [9] = {0,0,0,-1},
        [10] = {0,0,0,-1},
        [11] = {0,0,0,0,0,-1},
        [12] = {0,0,-1},
        [13] = {0,0,0,-1},
        [14] = {0,0,0,0,0,0,0,-1},
        [15] = {6,0,0,0,0,-1},
        [16] = {6,0,0,0,0,0,-1},
        [18] = {0,-1},
        [25] = {6,0,0,0,0,-1},
        [26] = {6,0,0,0,0,0,0,-1},
        [27] = {6,0,0,0,0,-1},
        [28] = {6,0,0,0,0,0,0,-1},
        [29] = {6,0,0,0,0,0,0,-1},
        [30] = {6,0,0,4,0,0,-1},
        [31] = {0,0,-1},
        [32] = {0,2,2,-1},
        [37] = {0,0,0,0,0,0,-1},
        [38] = {0,0,0,0,0,2,2,-1},
        [39] = {0,0,0,0,0,0,-1},
        [40] = {0,0,0,0,0,6,-1},
    };
    size_t pos = 0; size_t slot = 0; size_t scalar = 0;
    for (size_t j = 0; j < 9 && widths[fid][j] >= 0; ++j) {
        size_t width = (size_t)widths[fid][j];
        if (width == 0) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; }
        else { if (size-pos < width || !set_range(slot++,a+pos,width)) { return 0; } pos += width; }
    } return pos == size;
}
static int inputs(size_t fid, const double *a, size_t size, double *scalars) {
    if (fid == 21 || fid == 22 || fid == 23 || fid == 24 || (fid >= 33 && fid <= 35) || fid >= 41) { return model_inputs(fid, a, size, scalars); }
    if (fid == 17) { size_t n = 0; return size > 0 && whole(a[0], &n) && n < size && set_range(0, a+1, n) && set_range(1, a+1+n, size-1-n); }
    if (fid == 36) {
        size_t w = 0; size_t d = 0; if (size < 3 || !whole(a[1], &w) || !whole(a[2], &d) || w+d > size-3) { return 0; } scalars[0] = a[0];
        return set_range(0,a+3,w) && set_range(1,a+3+w,d) && set_range(2,a+3+w+d,size-3-w-d);
    }
    return fixed_inputs(fid,a,size,scalars);
}
static int same_bits(double actual, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits,&actual,sizeof(actual_bits)); memcpy(&expected_bits,&expected,sizeof(expected_bits)); return actual_bits == expected_bits;
}
static int result_matches(const XLOPER12 *value, const double *want, size_t size, int status) {
    if (value == NULL) { return 0; }
    if (status != 0) { int kind = status & 255; return value->xltype == xltypeErr && value->val.err == (kind == 1 || kind == 3 ? xlerrNum : xlerrValue); }
    if (size == 0) { return value->xltype == xltypeNum; }
    if (value->xltype == xltypeNum) { return size == 1 && same_bits(value->val.num,want[0]); }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)size) { return 0; }
    for (size_t j = 0; j < size; ++j) { if (value->val.array.lparray[j].xltype != xltypeNum || !same_bits(value->val.array.lparray[j].val.num,want[j])) { return 0; } } return 1;
}
/* Given successful replay models, checks accept them and reject invalid input. */
static void replay_model_check(HMODULE dll, size_t fid, const double *scalars, XLOPER12 **ranges) {
    if (fid != 21 && fid != 23) { return; }
    const char *name = fid == 21 ? "truss_check" : "frame_check";
    const XLOPER12 *checked = invoke_udf(dll, name, scalars, ranges);
    check(checked != NULL && checked->xltype == xltypeNum && checked->val.num == 1);
    double saved = replay_cells[0][0].val.num;
    replay_cells[0][0].val.num = -1;
    numeric_error(invoke_udf(dll, name, scalars, ranges));
    replay_cells[0][0].val.num = saved;
    if (replay_cells[0][1].val.num == 0) { return; }
    /* The decoder accepts a negative modulus; the native check must reject it. */
    size_t material = (fid == 21 ? 4U : 5U) + 2 * (size_t)saved + 2;
    double modulus = replay_cells[0][material].val.num;
    replay_cells[0][material].val.num = -1;
    numeric_error(invoke_udf(dll, name, scalars, ranges));
    replay_cells[0][material].val.num = modulus;
}
static unsigned replay_record(HMODULE dll, char *line, unsigned *count, unsigned *skipped, unsigned *differences, unsigned *seen) {
    static double args[REPLAY_CAPACITY]; static double want[REPLAY_CAPACITY];
        char *fields[8] = {0}; char *context = NULL; size_t fields_count = 0;
        for (char *part = strtok_s(line,"\t\r\n",&context); part != NULL && fields_count < 8; part = strtok_s(NULL,"\t\r\n",&context)) { fields[fields_count++] = part; }
        
        if (fields_count != 8 || strcmp(fields[0],"R") != 0) { return 1; }
        if (strcmp(fields[1],"f64") != 0) { ++*skipped; return 0; }
        size_t fid = (size_t)strtoul(fields[2],NULL,10); size_t na = 0; size_t nw = 0; double scalars[8] = {0}; XLOPER12 *ranges[7];
        for (size_t j = 0; j < 7; ++j) { ranges[j] = &replay_ranges[j]; }
        if (fid >= 43 || fid == 19 || fid == 20) { ++*skipped; return 0; }
        int valid = parse_bits(fields[4],args,&na) && parse_bits(fields[5],want,&nw) && inputs(fid,args,na,scalars);
        if (valid != 0 && strcmp(fields[6], "0") == 0) { replay_model_check(dll, fid, scalars, ranges); }
        const XLOPER12 *value = valid != 0 ? invoke_udf(dll,function_names[fid],scalars,ranges) : NULL;
        int status = (int)strtol(fields[6],NULL,10); ++*count;
        if (!result_matches(value,want,nw,status)) { if (*differences < 10) { (void)fprintf(stderr,"Replay difference: %s %s\n",function_names[fid],fields[3]); } ++*differences; }
        else if (status == 0) { ++seen[fid]; }
    return 0;
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path,"r"); if (file == NULL) { (void)fprintf(stderr,"Missing results file: %s\n",path); return 1; }
    static char line[600000];
    unsigned differences = 0; unsigned count = 0; unsigned skipped = 0; unsigned total = 0; unsigned end_count = 0; unsigned ended = 0; unsigned seen[43] = {0};
    while (fgets(line,sizeof(line),file) != NULL) {
        if (strncmp(line,"END ",4) == 0) { end_count = (unsigned)strtoul(line+4,NULL,10); ++ended; continue; }
        ++total; if (ended != 0) { ++differences; }
        differences += replay_record(dll,line,&count,&skipped,&differences,seen);
    }
    int read_error = ferror(file); int close_error = fclose(file);
    if (read_error != 0 || close_error != 0 || ended != 1 || total != end_count) { ++differences; }
    for (size_t fid = 0; fid < 43; ++fid) { if (fid != 19 && fid != 20 && seen[fid] == 0) { (void)fprintf(stderr,"Missing C export coverage: rm_frame_%s\n",function_names[fid]); ++differences; } }
    (void)printf("XLL replay: %u f64 rows, %u skipped, %u differences\n",count,skipped,differences); return differences;
}
