/* ABI and mechanics smoke checks, using test numbers in consistent units. */
#include "ricemath_frame.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned checks;
static int failed;
static void check(const char *label, int condition) {
    ++checks;
    if (!condition) { (void)printf("FAIL: %s\n", label); failed = 1; }
}
#define CALL(name, ...) check(#name, name(__VA_ARGS__, NULL) == RM_FRAME_OK)
#define JOIN_(a, b) a##b
#define JOIN(a, b) JOIN_(a, b)
#define TYPE(name, S) JOIN(rm_frame_##name, S)
#define FN(name, S) JOIN(rm_frame_##name, S)
/* One body instantiates both precisions, including their model layouts. */
#define PRECISION(S, T, LIT, TOL, BAR, MEMBER, SUPPORT, NODAL, LOAD, AREA, RELEASE, SPRING) \
static void JOIN(smoke, S)(void) { \
    const T start[2] = {0, 0}; const T end[2] = {3, 4}; \
    const T q[6] = {0, 20, 10, 0, 20, -10}; \
    const T d[6] = {0, 0, LIT(0.001), 0, 0, -LIT(0.001)}; \
    T out[36] = {0}; T pair[2] = {0}; T forces[3] = {0}; \
    const T e = LIT(2e8); const T a = LIT(0.004); const T inertia = LIT(1e-5); \
    if (sizeof(void *) == 8) { \
        check("bar size", sizeof(TYPE(bar, S)) == (BAR)); \
        check("bar e", offsetof(TYPE(bar, S), e) == 16); \
        check("bar area", offsetof(TYPE(bar, S), area) == (AREA)); \
        check("member size", sizeof(TYPE(member, S)) == (MEMBER)); \
        check("member release", offsetof(TYPE(member, S), release) == (RELEASE)); \
        check("release width", sizeof(((TYPE(member, S) *)0)->release) == sizeof(int32_t)); \
        check("support size", sizeof(TYPE(support, S)) == (SUPPORT)); \
        check("support fix", offsetof(TYPE(support, S), fix) == 8); \
        check("support spring", offsetof(TYPE(support, S), spring) == (SPRING)); \
        check("nodal size", sizeof(TYPE(nodal_load, S)) == (NODAL)); \
        check("nodal force", offsetof(TYPE(nodal_load, S), force) == 8); \
        check("member load size", sizeof(TYPE(member_load, S)) == (LOAD)); \
        check("member load fef", offsetof(TYPE(member_load, S), fef) == 8); \
        check("truss size", sizeof(TYPE(truss, S)) == 64); \
        check("frame size", sizeof(TYPE(frame, S)) == 80); \
    } \
    CALL(FN(frame_local_stiffness, S), e, a, inertia, 4, out); \
    for (size_t i = 0; i < 6; ++i) { for (size_t j = 0; j < 6; ++j) { \
        check("symmetric stiffness", out[i * 6 + j] == out[j * 6 + i]); \
    } } \
    CALL(FN(frame_global_stiffness, S), e, a, inertia, start, end, out); \
    CALL(FN(truss_global_stiffness, S), e, a, start, end, out); \
    for (int32_t r = 0; r < 4; ++r) { \
        CALL(FN(released_local_stiffness, S), e, a, inertia, 4, r, out); \
        CALL(FN(released_fixed_end, S), 4, q, r, out); \
    } \
    CALL(FN(local_load, S), 1, -2, start, end, pair); \
    CALL(FN(projected_load, S), -2, start, end, pair); \
    CALL(FN(fef_uniform, S), 10, 4, out); \
    const double expected[6] = {0, -20, -40.0 / 3.0, 0, -20, 40.0 / 3.0}; \
    for (size_t i = 0; i < 6; ++i) { \
        check("uniform signed forces", fabs((double)out[i] - expected[i]) <= (TOL) * fmax(1, fabs(expected[i]))); \
    } \
    CALL(FN(fef_partial_uniform, S), 10, 1, 3, 4, out); \
    CALL(FN(fef_point, S), 20, 1, 4, out); \
    CALL(FN(fef_couple, S), 8, 1, 4, out); \
    CALL(FN(fef_linear, S), 5, 15, 1, 3, 4, out); \
    CALL(FN(fef_axial_uniform, S), 3, 4, out); \
    CALL(FN(fef_axial_point, S), 20, 1, 4, out); \
    CALL(FN(fef_thermal, S), e, a, inertia, LIT(1.2e-5), 30, 10, LIT(0.3), out); \
    CALL(FN(section_forces, S), q, 10, 3, 4, LIT(1.5), forces); \
    CALL(FN(section_deflection, S), d, e, inertia, 10, 4, LIT(1.5), pair); \
    T matrix[4] = {4, 2, 2, 3}; T rhs[2] = {6, 5}; \
    CALL(FN(ldlt_solve, S), matrix, 4, rhs, 2); \
    for (size_t i = 0; i < 6; ++i) { out[i] = 17; } \
    check("invalid length 513", FN(fef_uniform, S)(10, 0, out, NULL) == 513); \
    for (size_t i = 0; i < 6; ++i) { check("error preserves output", out[i] == 17); } \
} \
static void JOIN(models, S)(void) { \
    const T e = LIT(2e8); const T a = LIT(0.004); T forces[3] = {0}; \
    const T nodes[3][2] = {{0, 0}, {4, 0}, {2, 3}}; \
    const TYPE(bar, S) bars[3] = {{0, 1, e, a}, {1, 2, e, a}, {0, 2, e, a}}; \
    const TYPE(support, S) supports[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}}; \
    const TYPE(nodal_load, S) loads[1] = {{2, {10, -20, 0}}}; \
    TYPE(truss, S) tr = {nodes, 3, bars, 3, supports, 2, loads, 1}; \
    T work[156] = {0}; T disp[12] = {0}; T react[12] = {0}; T recovered[3][6] = {{0}}; \
    CALL(FN(truss_check, S), &tr); \
    CALL(FN(truss_solve, S), &tr, work, 42, disp, 6, react, 6); \
    check("truss x equilibrium", fabs((double)react[0] + (double)react[2] + (double)react[4] + 10) < 20 * (TOL)); \
    check("truss y equilibrium", fabs((double)react[1] + (double)react[3] + (double)react[5] - 20) < 20 * (TOL)); \
    CALL(FN(bar_forces, S), &tr, disp, 6, forces, 3); \
    tr.supports = NULL; tr.n_supports = 0; \
    check("unsupported truss 2", FN(truss_solve, S)(&tr, work, 42, disp, 6, react, 6, NULL) == 2); \
    check("null model 260", FN(truss_check, S)(NULL, NULL) == 260); \
    const T portal[4][2] = {{0, 0}, {0, 3}, {4, 3}, {4, 0}}; \
    const TYPE(member, S) members[3] = {{0, 1, e, LIT(0.01), LIT(1e-4), 0}, \
        {1, 2, e, LIT(0.01), LIT(1e-4), 1}, {2, 3, e, LIT(0.01), LIT(1e-4), 0}}; \
    const TYPE(support, S) bases[2] = {{0, {1, 1, 1}, {0, 0, 0}}, {3, {1, 1, 1}, {0, 0, 0}}}; \
    const TYPE(nodal_load, S) lateral[1] = {{1, {5, 0, 0}}}; \
    TYPE(member_load, S) ml[1] = {{1, {0}}}; \
    CALL(FN(fef_uniform, S), -10, 4, ml[0].fef); \
    const TYPE(frame, S) fr = {portal, 4, members, 3, bases, 2, lateral, 1, ml, 1}; \
    CALL(FN(frame_check, S), &fr); \
    CALL(FN(frame_solve, S), &fr, work, 156, disp, 12, react, 12); \
    CALL(FN(member_end_forces, S), &fr, disp, 12, recovered, 3); \
    for (size_t i = 0; i < 12; ++i) { check("finite frame displacement", isfinite(disp[i])); \
        check("finite frame reaction", isfinite(react[i])); } \
    for (size_t i = 0; i < 3; ++i) { for (size_t j = 0; j < 6; ++j) { \
        check("finite member forces", isfinite(recovered[i][j])); } } \
}
#define DOUBLE(x) x
#define SINGLE(x) x##F
PRECISION(, double, DOUBLE, 1e-12, 32, 48, 48, 32, 56, 24, 40, 24)
PRECISION(_f32, float, SINGLE, 1e-5, 24, 32, 32, 24, 32, 20, 28, 20)

int main(void) {
    smoke(); smoke_f32(); models(); models_f32();
    size_t length = 0;
    CALL(rm_frame_work_len, 6, &length);
    check("work length 42", length == 42);
    check("invalid kind", rm_frame_error_kind(513) == RM_FRAME_INVALID_INPUT);
    const char *const names[] = {"ok", "invalid_input", "unstable", "no_value", "null_pointer", "panic", "unknown_error"};
    for (int32_t i = 0; i <= 6; ++i) {
        check("kind name", strcmp(rm_frame_error_kind_name(i), names[i]) == 0);
    }
    check("unknown kind", strcmp(rm_frame_error_kind_name(99), "unknown") == 0);
    check("version", strlen(rm_frame_version()) > 0);
    (void)printf("%u checks\n", checks);
    return failed;
}
