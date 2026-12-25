/* Included by harness.c. Given tests/data/uncertain_reference.tsv, when the _U UDFs run, then value
   and std_dev agree with it, and the value has the bits of the plain function. */
#include <math.h>
#include <stdlib.h>
#include "ricemath_frame_uncertain.h"
#define UMAX_IN 16
#define UMAX_OUT 144
typedef XLOPER12 *(*UCall)(FARPROC address, const double *x, const double *s);
typedef int32_t (*UPlain)(const double *x, double *out);
#include "udf_u_calls.h"
static int u_same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0;
    memcpy(&x, &a, sizeof(x)); memcpy(&y, &b, sizeof(y));
    return x == y;
}
static int u_text_is(const XLOPER12 *cell, const char *prefix) {
    size_t length_prefix = strlen(prefix);
    if (cell->xltype != xltypeStr || cell->val.str[0] < length_prefix) { return 0; }
    for (size_t j = 0; j < length_prefix; ++j) { if (cell->val.str[j + 1] != (unsigned char)prefix[j]) { return 0; } }
    return 1;
}
static int u_shape_ok(const XLOPER12 *r, size_t m) {
    return r != NULL && r->xltype == xltypeMulti && r->val.array.rows == (int32_t)m && r->val.array.columns == 3;
}
static void u_rows(const XLOPER12 *r, size_t index, const double *x, const double *s, const double *grad) {
    size_t n = utable[index].n; size_t m = utable[index].m; double plain[UMAX_OUT] = {0};
    check(utable[index].plain(x, plain) == 0 && u_shape_ok(r, m));
    if (!u_shape_ok(r, m)) { return; }
    for (size_t k = 0; k < m; ++k) {
        const XLOPER12 *row = &r->val.array.lparray[3 * k];
        double variance = 0;
        for (size_t i = 0; i < n; ++i) { variance += grad[k * n + i] * s[i] * grad[k * n + i] * s[i]; }
        check(row[0].xltype == xltypeNum && u_same_bits(row[0].val.num, plain[k]));
        check(row[1].xltype == xltypeNum && fabs(row[1].val.num - sqrt(variance)) <= 1e-9 * sqrt(variance));
        check(row[2].xltype == xltypeStr && row[2].val.str[0] == 0);
    }
}
static void u_group(HMODULE dll, size_t index, const double *x, const double *grad) {
    char symbol[96]; double s[UMAX_IN] = {0}; double zero[UMAX_IN] = {0};
    (void)snprintf(symbol, sizeof(symbol), "xll_%s_u", utable[index].name);
    FARPROC address = GetProcAddress(dll, symbol);
    check(address != NULL);
    if (address == NULL) { return; }
    for (size_t i = 0; i < utable[index].n; ++i) { s[i] = fabs(x[i]) * 1e-6; }
    u_rows(utable[index].call(address, x, s), index, x, s, grad);
    const XLOPER12 *exact = utable[index].call(address, x, zero);
    check(u_shape_ok(exact, utable[index].m) && exact->val.array.lparray[1].val.num == 0);
    s[0] = -1; numeric_error(utable[index].call(address, x, s));
    s[0] = NAN; numeric_error(utable[index].call(address, x, s));
}
static int u_find(const char *name) {
    for (size_t j = 0; j < sizeof(utable) / sizeof(utable[0]); ++j) { if (strcmp(utable[j].name, name) == 0) { return (int)j; } }
    return -1;
}
static size_t u_inputs(const char *text, double *x) {
    size_t count = 0; char *end = NULL;
    while (*text != '\0' && count < UMAX_IN) { x[count++] = strtod(text, &end); text = *end == ',' ? end + 1 : end; }
    return count;
}
/* One reference line has five tab fields: name, inputs, output, input, derivative. */
static int u_split(const char *line, char *name, char *list, unsigned *out, unsigned *in, double *derivative) {
    const char *tab1 = strchr(line, '\t'); const char *tab2 = tab1 == NULL ? NULL : strchr(tab1 + 1, '\t'); char *end = NULL;
    if (tab2 == NULL || (size_t)(tab1 - line) >= 64 || (size_t)(tab2 - tab1 - 1) >= 256) { return 0; }
    (void)memcpy(name, line, (size_t)(tab1 - line)); name[tab1 - line] = '\0';
    (void)memcpy(list, tab1 + 1, (size_t)(tab2 - tab1 - 1)); list[tab2 - tab1 - 1] = '\0';
    *out = (unsigned)strtoul(tab2 + 1, &end, 10); if (*end != '\t') { return 0; }
    *in = (unsigned)strtoul(end + 1, &end, 10); if (*end != '\t') { return 0; }
    *derivative = strtod(end + 1, &end);
    return end != NULL;
}
/* The reference lines of one function and one input list are together. */
static int u_reference(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); char line[512]; char name[64]; char list[256]; char previous[320] = "";
    double x[UMAX_IN]; static double grad[UMAX_OUT * UMAX_IN]; int index = -1; unsigned groups = 0;
    if (file == NULL) { return 0; }
    while (fgets(line, sizeof(line), file) != NULL) {
        unsigned out = 0; unsigned in = 0; double derivative = 0;
        if (line[0] == '#' || u_split(line, name, list, &out, &in, &derivative) == 0) { continue; }
        char key[320]; (void)snprintf(key, sizeof(key), "%s %s", name, list);
        if (strcmp(key, previous) != 0) {
            if (index >= 0) { u_group(dll, (size_t)index, x, grad); ++groups; }
            memset(grad, 0, sizeof(grad)); (void)snprintf(previous, sizeof(previous), "%s", key);
            index = u_find(name); (void)u_inputs(list, x); check(index >= 0);
        }
        if (out < UMAX_OUT && in < UMAX_IN && index >= 0) { grad[out * utable[index].n + in] = derivative; }
    }
    if (index >= 0) { u_group(dll, (size_t)index, x, grad); ++groups; }
    (void)fclose(file);
    return groups >= 16;
}
/* A range edge within 2 std_dev gives the near_limit text; a bad release code is refused. */
static int u_warning(HMODULE dll) {
    unsigned before = failures; const double x[2] = {-10, 4}; const double s[2] = {0, 3};
    FARPROC address = GetProcAddress(dll, "xll_fef_uniform_u");
    int index = u_find("fef_uniform"); check(address != NULL && index >= 0);
    if (address == NULL || index < 0) { return 0; }
    const XLOPER12 *r = utable[index].call(address, x, s);
    check(u_shape_ok(r, 6) && u_text_is(&r->val.array.lparray[2], "near_limit: input l"));
    const double rel[9] = {200, 1, 2, 4, 9, 0, 0, 0, 0};
    address = GetProcAddress(dll, "xll_released_local_stiffness_u"); index = u_find("released_local_stiffness");
    check(address != NULL && index >= 0);
    if (address != NULL && index >= 0) { numeric_error(utable[index].call(address, rel, rel + 5)); }
    return failures == before;
}
