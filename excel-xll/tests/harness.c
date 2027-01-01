/* Given the registered add-in, exercise its public Windows boundary. */
#include "xll_abi.h"
#include "ricemath_frame.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
static unsigned failures, frees, coercions;
static const char *const names[] = {
#define UDF(name, id, shape, help) "FRAME." #id,
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, m, rel, type, args, help) "FRAME." #id,
#include "udf_u.h"
#undef UDFU
};
static unsigned registered[sizeof(names) / sizeof(names[0])];
static const char *const procedures[] = {
#define UDF(name, id, shape, help) "xll_" #name,
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, m, rel, type, args, help) "xll_" #name "_u",
#include "udf_u.h"
#undef UDFU
};
static const char *const helps[] = {
#define UDF(name, id, shape, help) help,
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, m, rel, type, args, help) help,
#include "udf_u.h"
#undef UDFU
};
#define SHAPE(name, shape, params, forward, type, arguments) static const char shape##_type[] = type;
#include "udf_list.h"
#undef SHAPE
static const char *const types[] = {
#define UDF(name, id, shape, help) shape##_type,
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, n, m, rel, type, args, help) type,
#include "udf_u.h"
#undef UDFU
};
static void check(int ok) { if (ok == 0) { ++failures; } }
static int equal(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR filename[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0) { result->xltype = xltypeStr; result->val.str = filename; }
    else if (function == xlFree && count == 1) { ++frees; }
    else if (function == xlCoerce && count == 2) { ++coercions; *result = *args[0]; }
    else if (function == xlfRegister && count == 10) {
        unsigned matches = 0;
        for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
            if (equal(args[3], names[i]) != 0) {
                ++registered[i]; ++matches;
                check(equal(args[1], procedures[i])); check(equal(args[2], types[i])); check(equal(args[6], "ricemath frame"));
                check(equal(args[9], helps[i]));
            }
        }
        check(matches == 1); result->xltype = xltypeNum; result->val.num = 1;
    } else { ++failures; return 1; }
    return xlretSuccess;
}
static void compare(const XLOPER12 *actual, const double *expected, size_t size) {
    check(actual != NULL);
    if (actual == NULL || actual->xltype != xltypeMulti) { check(0); return; }
    check(actual->val.array.rows == 1 && actual->val.array.columns == (int)size);
    if (actual->val.array.rows != 1 || actual->val.array.columns != (int)size) { return; }
    for (size_t i = 0; i < size; ++i) {
        check(actual->val.array.lparray[i].xltype == xltypeNum);
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        _Static_assert(sizeof(double) == sizeof(uint64_t), "double bits");
        memcpy(&actual_bits, &actual->val.array.lparray[i].val.num, sizeof(actual_bits));
        memcpy(&expected_bits, &expected[i], sizeof(expected_bits)); check(actual_bits == expected_bits);
    }
}
static void numeric_error(const XLOPER12 *result) { check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum); }
static int load_symbol(HMODULE dll, const char *name, void *destination, size_t size) {
    FARPROC address = GetProcAddress(dll, name);
    if (address == NULL || size != sizeof(address)) { return 0; }
    memcpy(destination, (const void *)&address, size); return 1;
}
#include "replay.h"
#include "docs.h"
#include "x44.h"
#include "frame3d.h"
#include "udf_u_check.h"
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    typedef XLOPER12 *(WINAPI *Local)(double, double, double, double);
    typedef XLOPER12 *(WINAPI *Frame)(double, double, double, XLOPER12 *, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Truss)(double, double, XLOPER12 *, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Geometric)(double, double);
    Lifecycle open = NULL; Lifecycle close = NULL;
    Local local = NULL; Frame frame = NULL; Truss truss = NULL; Geometric geometric = NULL;
#define LOAD(variable, symbol) if (!load_symbol(dll, symbol, (void *)&(variable), sizeof(variable))) { return 1; }
    LOAD(open, "xlAutoOpen"); LOAD(close, "xlAutoClose");
    LOAD(local, "xll_frame_local_stiffness"); LOAD(frame, "xll_frame_global_stiffness");
    LOAD(truss, "xll_truss_global_stiffness"); LOAD(geometric, "xll_frame_local_geometric_stiffness");
#undef LOAD
    check(open() == 1);
    check(argc >= 3 && replay(dll, argv[2]) == 0);
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) { check(registered[i] == 1); }
    const double version_scalars[8] = {0}; XLOPER12 *version_ranges[7] = {0};
    check(equal(invoke_udf(dll, "version", version_scalars, version_ranges), rm_frame_version()));
    check(docs_check(dll));
    check(frame3d_check(dll));
    check(argc >= 5 && u_reference(dll, argv[4]));
    check(u_warning(dll));
    double out[36]; double start[2] = {0, 0}; double end[2] = {3, 4};
    XLOPER12 cells[4] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}, {.val.num = 4, .xltype = xltypeNum}};
    XLOPER12 a = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 b = {.val.array = {cells + 2, 2, 1}, .xltype = xltypeMulti};
    check(rm_frame_frame_local_stiffness(20, 2, 3, 5, out, NULL) == 0); compare(local(20, 2, 3, 5), out, 36); numeric_error(local(-1, 2, 3, 5));
    check(rm_frame_frame_global_stiffness(20, 2, 3, start, end, out, NULL) == 0); compare(frame(20, 2, 3, &a, &b), out, 36); numeric_error(frame(-1, 2, 3, &a, &b));
    check(rm_frame_truss_global_stiffness(20, 2, start, end, out, NULL) == 0); compare(truss(20, 2, &a, &b), out, 16); numeric_error(truss(-1, 2, &a, &b));
    check(rm_frame_frame_local_geometric_stiffness(2, 5, out, NULL) == 0); compare(geometric(2, 5), out, 36); numeric_error(geometric(2, 0));
    check(inclined_band(dll));
    a.val.array.columns = 0; numeric_error(truss(20, 2, &a, &b));
    XLOPER12 bad_cells[2] = {{.xltype = xltypeStr}, {.xltype = xltypeNum}};
    XLOPER12 bad = {.val.array = {bad_cells, 1, 2}, .xltype = xltypeMulti}; numeric_error(truss(20, 2, &bad, &b));
    check(coercions > 0 && frees == coercions + 1); check(close() == 1);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: 68 registrations and UDF checks, %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
