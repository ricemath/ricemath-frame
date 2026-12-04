#include "xll_abi.h"
#include "ricemath_frame.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
static ExcelCallback12 callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 entries[36];
static XLOPER12 *finish(int32_t status, const double *out, int32_t count) {
    int32_t kind = rm_frame_error_kind(status);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_FRAME_INVALID_INPUT || kind == RM_FRAME_NO_VALUE ? xlerrNum : xlerrValue;
    if (status == RM_FRAME_OK) {
        for (int32_t i = 0; i < count; ++i) { entries[i].xltype = xltypeNum; entries[i].val.num = out[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = entries;
        result.val.array.rows = 1; result.val.array.columns = count;
    }
    return &result;
}
static int point(XLOPER12 *input, double out[2]) {
    XLOPER12 converted = {0}; XLOPER12 target = {.val.integer = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &target};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &converted) != xlretSuccess) { return 0; }
    int valid = 0;
    if ((converted.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && converted.val.array.lparray != NULL &&
        ((converted.val.array.rows == 1 && converted.val.array.columns == 2) ||
         (converted.val.array.rows == 2 && converted.val.array.columns == 1))) {
        valid = 1;
        for (size_t i = 0; i < 2; ++i) {
            const XLOPER12 *cell = &converted.val.array.lparray[i];
            if (cell->xltype != xltypeNum) { valid = 0; break; }
            out[i] = cell->val.num;
        }
    }
    XLOPER12 *release[] = {&converted};
    (void)callback(xlFree, 1, release, NULL);
    return valid;
}
#define ARGS_LOCAL double e, double a, double i, double l
#define ARGS_FRAME double e, double a, double i, XLOPER12 *start, XLOPER12 *end
#define ARGS_TRUSS double e, double a, XLOPER12 *start, XLOPER12 *end
#define ARGS_GEOMETRIC double n, double l
#define CALL_LOCAL(fn) fn(e, a, i, l, out, NULL)
#define CALL_FRAME(fn) (point(start, s) && point(end, t) ? fn(e, a, i, s, t, out, NULL) : RM_FRAME_INVALID_INPUT)
#define CALL_TRUSS(fn) (point(start, s) && point(end, t) ? fn(e, a, s, t, out, NULL) : RM_FRAME_INVALID_INPUT)
#define CALL_GEOMETRIC(fn) fn(n, l, out, NULL)
static XLOPER12 *local(int32_t (*fn)(double, double, double, double, double *, rm_frame_error_detail *), ARGS_LOCAL) {
    double out[36]; return finish(CALL_LOCAL(fn), out, 36);
}
static XLOPER12 *frame(int32_t (*fn)(double, double, double, const double *, const double *, double *, rm_frame_error_detail *), ARGS_FRAME) {
    double out[36]; double s[2]; double t[2]; return finish(CALL_FRAME(fn), out, 36);
}
static XLOPER12 *truss(int32_t (*fn)(double, double, const double *, const double *, double *, rm_frame_error_detail *), ARGS_TRUSS) {
    double out[16]; double s[2]; double t[2]; return finish(CALL_TRUSS(fn), out, 16);
}
static XLOPER12 *geometric(int32_t (*fn)(double, double, double *, rm_frame_error_detail *), ARGS_GEOMETRIC) {
    double out[36]; return finish(CALL_GEOMETRIC(fn), out, 36);
}
#define BODY_LOCAL(fn) return local(fn, e, a, i, l);
#define BODY_FRAME(fn) return frame(fn, e, a, i, start, end);
#define BODY_TRUSS(fn) return truss(fn, e, a, start, end);
#define BODY_GEOMETRIC(fn) return geometric(fn, n, l);
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ARGS_##shape); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(ARGS_##shape) { BODY_##shape(rm_frame_##name) }
#include "udf_list.h"
#undef UDF
#define TYPE_LOCAL "QBBBB$"
#define TYPE_FRAME "QBBBQQ$"
#define TYPE_TRUSS "QBBQQ$"
#define TYPE_GEOMETRIC "QBB$"
#define NAMES_LOCAL "e,a,i,l"
#define NAMES_FRAME "e,a,i,start,end"
#define NAMES_TRUSS "e,a,start,end"
#define NAMES_GEOMETRIC "n,l"
static int register_one(XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *arguments, const char *help) {
    const char *texts[] = {procedure, type, name, arguments, "", "ricemath frame", "", "", help};
    XCHAR strings[9][256] = {{0}};
    XLOPER12 values[9] = {0}; XLOPER12 *args[10] = {module}; XLOPER12 answer = {0};
    for (size_t i = 0; i < 9; ++i) {
        size_t length = strlen(texts[i]);
        if (length > 255) { return 0; }
        strings[i][0] = (XCHAR)length;
        for (size_t j = 0; j < length; ++j) { strings[i][j + 1] = (unsigned char)texts[i][j]; }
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
#define UDF(name, id, shape, help) if (!register_one(&module, "xll_" #name, TYPE_##shape, "FRAME." #id, NAMES_##shape, help)) { ok = 0; }
#include "udf_list.h"
#undef UDF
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
