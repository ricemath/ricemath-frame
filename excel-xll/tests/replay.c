/* Included by harness.c: replay the native records through loaded UDF pointers. */
#include <stdlib.h>
#include <inttypes.h>
#define REPLAY_CAPACITY 16384
#define EXPAND(...) __VA_ARGS__
#define SHAPE(shape, params, forward, prototype, body, type, arguments, invoke) \
    static XLOPER12 *replay_##shape(FARPROC address, const double *scalars, XLOPER12 **ranges) { \
        XLOPER12 *(WINAPI *fn) params = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); \
        (void)scalars; (void)ranges; return fn invoke; }
#include "udf_list.h"
#undef SHAPE
static const char *const function_names[] = {"frame_local_stiffness","frame_global_stiffness","truss_global_stiffness","released_local_stiffness","released_fixed_end","local_load","projected_load","fef_uniform","fef_partial_uniform","fef_point","fef_couple","fef_linear","fef_axial_uniform","fef_axial_point","fef_thermal","section_forces","section_deflection","ldlt_solve","work_len","truss_check","frame_check","truss_solve","bar_forces","frame_solve","member_end_forces","section_forces_point","section_forces_linear","section_forces_couple","section_deflection_point","section_deflection_couple","section_deflection_linear","frame_local_geometric_stiffness","frame_global_geometric_stiffness","frame_solve_with_axial","frame_solve_p_delta","frame_solve_prescribed","check_slices","timoshenko_local_stiffness","timoshenko_global_stiffness","spring_local_stiffness","spring_fixed_end","truss_solve_imposed","bar_forces_imposed"};
static XLOPER12 *invoke_udf(HMODULE dll, const char *name, const double *scalars, XLOPER12 **ranges) {
#define UDF(name_, id, shape, help) if (strcmp(name, #name_) == 0) { FARPROC address = GetProcAddress(dll, "xll_" #name_); return address == NULL ? NULL : replay_##shape(address, scalars, ranges); }
#include "udf_list.h"
#undef UDF
    return NULL;
}
static int parse_bits(char *text, double *values, size_t *count) {
    *count = 0; if (strcmp(text, "-") == 0) { return 1; }
    char *context = NULL;
    for (char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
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
static int model_inputs(size_t fid, const double *a, size_t size, double *scalars) {
    int truss = fid == 21 || fid == 22 || fid == 41 || fid == 42;
    size_t n[5] = {0}, head = truss != 0 ? 4 : 5;
    if (size < head) { return 0; }
    for (size_t j = 0; j < head; ++j) { if (!whole(a[j], &n[j])) { return 0; } }
    size_t pos = head + 2*n[0] + (truss != 0 ? 4 : 6)*n[1] + 7*n[2] + 4*n[3] + 7*n[4];
    size_t dofs = n[0] * (truss != 0 ? 2 : 3), work = dofs * (dofs + 1);
    if (pos > size || work > REPLAY_CAPACITY || !set_range(0, a, pos)) { return 0; }
    const double *rest = a + pos; size_t left = size - pos;
    if (fid == 22 || fid == 24) { return set_range(1, rest, left) && set_range(2, zeros, n[1] * (fid == 24 ? 6 : 1)); }
    size_t slot = 1;
    if (fid == 41 || fid == 42) {
        size_t strain = 0; if (left == 0 || !whole(rest[0], &strain) || strain >= left) { return 0; }
        if (!set_range(slot++, rest + 1, strain)) { return 0; } rest += strain + 1; left -= strain + 1;
        if (!set_range(slot++, rest, left)) { return 0; }
        if (fid == 42) { return set_range(slot, zeros, n[1]); }
    } else if (fid == 33 || fid == 35) { if (!set_range(slot++, rest, left)) { return 0; } }
    else if (fid == 34) { if (left != 2) { return 0; } scalars[0] = rest[0]; scalars[1] = rest[1]; if (!set_range(slot++, zeros, n[1])) { return 0; } }
    return set_range(slot, zeros, work) && set_range(slot+1, zeros, dofs) && set_range(slot+2, zeros, dofs);
}
static int inputs(size_t fid, const double *a, size_t size, double *scalars) {
    if (fid == 21 || fid == 22 || fid == 23 || fid == 24 || (fid >= 33 && fid <= 35) || fid >= 41) { return model_inputs(fid, a, size, scalars); }
    if (fid == 17) { size_t n = 0; return size > 0 && whole(a[0], &n) && n < size && set_range(0, a+1, n) && set_range(1, a+1+n, size-1-n); }
    if (fid == 36) {
        size_t w = 0, d = 0; if (size < 3 || !whole(a[1], &w) || !whole(a[2], &d) || w+d > size-3) { return 0; } scalars[0] = a[0];
        return set_range(0,a+3,w) && set_range(1,a+3+w,d) && set_range(2,a+3+w+d,size-3-w-d);
    }
    size_t pos = 0, slot = 0, scalar = 0;
    if (fid == 0) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 1) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; return pos == size; }
    if (fid == 2) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; return pos == size; }
    if (fid == 3) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 4) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 5) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; return pos == size; }
    if (fid == 6) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; return pos == size; }
    if (fid == 7) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 8) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 9) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 10) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 11) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 12) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 13) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 14) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 15) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 16) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 18) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 25) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 26) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 27) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 28) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 29) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 30) { if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 4 || !set_range(slot++,a+pos,4)) { return 0; } pos += 4; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 31) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 32) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; return pos == size; }
    if (fid == 37) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 38) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; if (size-pos < 2 || !set_range(slot++,a+pos,2)) { return 0; } pos += 2; return pos == size; }
    if (fid == 39) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; return pos == size; }
    if (fid == 40) { if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (pos == size) { return 0; } scalars[scalar++] = a[pos++]; if (size-pos < 6 || !set_range(slot++,a+pos,6)) { return 0; } pos += 6; return pos == size; }
    return 0;
}
static int matches(const XLOPER12 *value, const double *want, size_t size, int status) {
    if (value == NULL) { return 0; }
    if (status != 0) { int kind = status & 255; return value->xltype == xltypeErr && value->val.err == (kind == 1 || kind == 3 ? xlerrNum : xlerrValue); }
    if (size == 0) { return value->xltype == xltypeNum; }
    if (value->xltype == xltypeNum) { return size == 1 && memcmp(&value->val.num,want,sizeof(double)) == 0; }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)size) { return 0; }
    for (size_t j = 0; j < size; ++j) { if (value->val.array.lparray[j].xltype != xltypeNum || memcmp(&value->val.array.lparray[j].val.num,want+j,sizeof(double)) != 0) { return 0; } } return 1;
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path,"r"); if (file == NULL) { (void)fprintf(stderr,"Missing results file: %s\n",path); return 1; }
    static char line[600000]; static double args[REPLAY_CAPACITY], want[REPLAY_CAPACITY];
    unsigned differences = 0, count = 0, skipped = 0, total = 0, end_count = 0, ended = 0, seen[43] = {0};
    while (fgets(line,sizeof(line),file) != NULL) {
        if (sscanf(line,"END %u",&end_count) == 1) { ++ended; continue; }
        char *fields[8] = {0}, *context = NULL; size_t fields_count = 0;
        for (char *part = strtok_s(line,"\t\r\n",&context); part != NULL && fields_count < 8; part = strtok_s(NULL,"\t\r\n",&context)) { fields[fields_count++] = part; }
        ++total;
        if (ended != 0 || fields_count != 8 || strcmp(fields[0],"R") != 0) { ++differences; continue; }
        if (strcmp(fields[1],"f64") != 0) { ++skipped; continue; }
        size_t fid = (size_t)strtoul(fields[2],NULL,10), na = 0, nw = 0; double scalars[8] = {0}; XLOPER12 *ranges[7];
        for (size_t j = 0; j < 7; ++j) { ranges[j] = &replay_ranges[j]; }
        if (fid >= 43 || fid == 19 || fid == 20) { ++skipped; continue; }
        int valid = parse_bits(fields[4],args,&na) && parse_bits(fields[5],want,&nw) && inputs(fid,args,na,scalars);
        XLOPER12 *value = valid != 0 ? invoke_udf(dll,function_names[fid],scalars,ranges) : NULL;
        int status = (int)strtol(fields[6],NULL,10); ++count;
        if (!matches(value,want,nw,status)) { if (differences < 10) { (void)fprintf(stderr,"Replay difference: %s %s\n",function_names[fid],fields[3]); } ++differences; }
        else if (status == 0) { ++seen[fid]; }
    }
    if (ferror(file) != 0 || fclose(file) != 0 || ended != 1 || total != end_count) { ++differences; }
    for (size_t fid = 0; fid < 43; ++fid) { if (fid != 19 && fid != 20 && seen[fid] == 0) { (void)fprintf(stderr,"Missing C export coverage: rm_frame_%s\n",function_names[fid]); ++differences; } }
    (void)printf("XLL replay: %u f64 rows, %u skipped, %u differences\n",count,skipped,differences); return differences;
}
