/* Included by xll.c: the uncertain forms. One row for each output: value, std_dev, note. */
#include "ricemath_frame_uncertain.h"
#define U_OUTPUTS 144
#define U_ERROR_KIND_NA 9
static _Thread_local double u_value[U_OUTPUTS], u_std[U_OUTPUTS], u_grad[1024];
static _Thread_local int32_t u_note[U_OUTPUTS];
static _Thread_local XCHAR u_text[U_OUTPUTS][256];
typedef int32_t (*UAdapter)(const double *v, const double *s, int32_t rel, double *ov, double *os, int32_t *on, double *g, rm_frame_error_detail *d);
static XLOPER12 *u_error(int32_t status) {
    int32_t kind = rm_frame_error_kind(status);
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (kind == RM_FRAME_INVALID_INPUT || kind == RM_FRAME_NO_VALUE || kind == RM_FRAME_BAD_STD_DEV || kind == RM_FRAME_BAD_CORRELATION) { result.val.err = xlerrNum; }
    if (kind == U_ERROR_KIND_NA) { result.val.err = xlerrNA; }
    return &result;
}
static void put_text(XLOPER12 *cell, XCHAR *store, const char *text) {
    size_t length_text = strlen(text);
    if (length_text > 255) { length_text = 255; }
    store[0] = (XCHAR)length_text;
    for (size_t j = 0; j < length_text; ++j) { store[j + 1] = (unsigned char)text[j]; }
    cell->xltype = xltypeStr; cell->val.str = store;
}
static void u_row(size_t k, size_t n, const char *const *names) {
    XLOPER12 *row = &entries[3 * k];
    int32_t kind = u_note[k] & 255; size_t at = (size_t)(u_note[k] >> 8);
    char text[256] = "";
    if (kind == RM_FRAME_NOTE_UNAVAILABLE) {
        row[0].xltype = xltypeErr; row[0].val.err = xlerrNA; row[1].xltype = xltypeErr; row[1].val.err = xlerrNA;
        (void)snprintf(text, sizeof(text), "%s", rm_frame_note_text(u_note[k]));
    } else {
        row[0].xltype = xltypeNum; row[0].val.num = u_value[k]; row[1].xltype = xltypeNum; row[1].val.num = u_std[k];
        if (kind == 1 && at >= 1 && at <= n) { (void)snprintf(text, sizeof(text), "near_limit: input %s: the nominal value plus or minus 2 std_dev leaves its range", names[at - 1]); }
    }
    put_text(&row[2], u_text[k], text);
}
static XLOPER12 *u_run(UAdapter fn, const char *const *names, const double *v, const double *s, double rel_in, int has_rel, size_t m, size_t n) {
    int32_t rel = 0;
    if (has_rel != 0 && release_value(rel_in, &rel) == 0) { return finish(RM_FRAME_INVALID_INPUT, out, 0); }
    int32_t status = fn(v, s, rel, u_value, u_std, u_note, u_grad, NULL);
    if (status != 0) { return u_error(status); }
    for (size_t k = 0; k < m; ++k) { u_row(k, n, names); }
    result.xltype = xltypeMulti; result.val.array.lparray = entries; result.val.array.rows = (int32_t)m; result.val.array.columns = 3;
    return &result;
}
#include "udf_u_impl.h"
