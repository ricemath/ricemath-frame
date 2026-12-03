/* ABI and mechanics smoke checks, using test numbers in consistent units. */
#include "ricemath_frame.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static unsigned checks; static int failed;
static void check(const char *label, int condition) {
    ++checks;
    if (!condition) { (void)printf("FAIL: %s\n", label); failed = 1; }
}
#define CALL(name, ...) check(#name, name(__VA_ARGS__, NULL) == RM_FRAME_OK)
#define JOIN_(a, b) a##b
#define JOIN(a, b) JOIN_(a, b)
#define FN(name, S) JOIN(rm_frame_##name, S)
/* One body instantiates both precisions, including their model layouts. */
#define PRECISION(S, T, LIT, TOL, BAR, MEMBER, SUPPORT, NODAL, LOAD, AREA, RELEASE, SPRING) \
static void JOIN(smoke, S)(void) { \
    const T start[2] = {0, 0}; const T end[2] = {3, 4}; const T q[6] = {0, 20, 10, 0, 20, -10}; const T d[6] = {0, 0, LIT(0.001), 0, 0, -LIT(0.001)}; \
    T out[36] = {0}; T pair[2] = {0}; T forces[3] = {0}; \
    const T e = LIT(2e8); const T a = LIT(0.004); const T inertia = LIT(1e-5); if (sizeof(void *) == 8) { \
        const size_t actual[] = {sizeof(FN(bar, S)), offsetof(FN(bar, S), e), offsetof(FN(bar, S), area), sizeof(FN(member, S)), offsetof(FN(member, S), release), sizeof(((FN(member, S) *)0)->release), sizeof(FN(support, S)), offsetof(FN(support, S), fix), offsetof(FN(support, S), spring), sizeof(FN(nodal_load, S)), offsetof(FN(nodal_load, S), force), sizeof(FN(member_load, S)), offsetof(FN(member_load, S), fef), sizeof(FN(truss, S)), sizeof(FN(frame, S))}; \
        const size_t expected_layout[] = {(BAR), 16, (AREA), (MEMBER), (RELEASE), sizeof(int32_t), (SUPPORT), 8, (SPRING), (NODAL), 8, (LOAD), 8, 64, 80}; \
        const char *const labels[] = {"bar size", "bar e", "bar area", "member size", "member release", "release width", "support size", "support fix", "support spring", "nodal size", "nodal force", "member load size", "member load fef", "truss size", "frame size"}; \
        for (size_t k = 0; k < sizeof(actual) / sizeof(actual[0]); ++k) { check(labels[k], actual[k] == expected_layout[k]); } \
    } \
    CALL(FN(frame_local_stiffness, S), e, a, inertia, 4, out); \
    for (size_t i = 0; i < 36; ++i) { check("symmetric stiffness", out[i] == out[(i % 6) * 6 + i / 6]); } \
    CALL(FN(frame_global_stiffness, S), e, a, inertia, start, end, out); CALL(FN(truss_global_stiffness, S), e, a, start, end, out); \
    for (int32_t r = 0; r < 4; ++r) { \
        CALL(FN(released_local_stiffness, S), e, a, inertia, 4, r, out); CALL(FN(released_fixed_end, S), 4, q, r, out); \
    } \
    CALL(FN(local_load, S), 1, -2, start, end, pair); CALL(FN(projected_load, S), -2, start, end, pair); \
    CALL(FN(fef_uniform, S), 10, 4, out); const double expected[6] = {0, -20, -40.0 / 3.0, 0, -20, 40.0 / 3.0}; \
    for (size_t i = 0; i < 6; ++i) { check("uniform signed forces", fabs((double)out[i] - expected[i]) <= (TOL) * fmax(1, fabs(expected[i]))); } \
    CALL(FN(fef_partial_uniform, S), 10, 1, 3, 4, out); CALL(FN(fef_point, S), 20, 1, 4, out); CALL(FN(fef_couple, S), 8, 1, 4, out); \
    CALL(FN(fef_linear, S), 5, 15, 1, 3, 4, out); CALL(FN(fef_axial_uniform, S), 3, 4, out); CALL(FN(fef_axial_point, S), 20, 1, 4, out); \
    CALL(FN(fef_thermal, S), e, a, inertia, LIT(1.2e-5), 30, 10, LIT(0.3), out); CALL(FN(section_forces, S), q, 10, 3, 4, LIT(1.5), forces); \
    CALL(FN(section_deflection, S), d, e, inertia, 10, 4, LIT(1.5), pair); \
    CALL(FN(section_forces_point, S), q, 10, 1, 4, LIT(1.5), forces); CALL(FN(section_forces_linear, S), q, 5, 15, 1, 3, 4, LIT(1.5), forces); \
    CALL(FN(section_forces_couple, S), q, 10, 1, 4, LIT(1.5), forces); CALL(FN(section_deflection_point, S), d, e, inertia, 10, 1, 4, LIT(1.5), pair); \
    CALL(FN(section_deflection_couple, S), d, e, inertia, 10, 1, 4, LIT(1.5), pair); \
    const T load[4] = {5, 15, 1, 3}; CALL(FN(section_deflection_linear, S), d, e, inertia, load, 4, LIT(1.5), pair); \
    T matrix[4] = {4, 2, 2, 3}; T rhs[2] = {6, 5}; CALL(FN(ldlt_solve, S), matrix, 4, rhs, 2); \
    for (size_t i = 0; i < 6; ++i) { out[i] = 17; } check("invalid length 513", FN(fef_uniform, S)(10, 0, out, NULL) == 513); \
    for (size_t i = 0; i < 6; ++i) { check("error preserves output", out[i] == 17); } \
} \
static void JOIN(models, S)(void) { \
    const T e = LIT(2e8); const T a = LIT(0.004); T forces[3] = {0}; \
    const T nodes[3][2] = {{0, 0}, {4, 0}, {2, 3}}; const FN(bar, S) bars[3] = {{0, 1, e, a}, {1, 2, e, a}, {0, 2, e, a}}; \
    const FN(support, S) supports[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}}; \
    const FN(nodal_load, S) loads[1] = {{2, {10, -20, 0}}}; FN(truss, S) tr = {nodes, 3, bars, 3, supports, 2, loads, 1}; \
    T work[156] = {0}; T disp[12] = {0}; T react[12] = {0}; T recovered[3][6] = {{0}}; \
    CALL(FN(truss_check, S), &tr); CALL(FN(truss_solve, S), &tr, work, 42, disp, 6, react, 6); \
    check("truss x equilibrium", fabs((double)react[0] + (double)react[2] + (double)react[4] + 10) < 20 * (TOL)); \
    check("truss y equilibrium", fabs((double)react[1] + (double)react[3] + (double)react[5] - 20) < 20 * (TOL)); \
    const T zeros[12] = {0}; CALL(FN(truss_solve_imposed, S), &tr, zeros, 3, zeros, 6, work, 42, disp, 6, react, 6); \
    CALL(FN(bar_forces_imposed, S), &tr, zeros, 3, disp, 6, forces, 3); \
    CALL(FN(bar_forces, S), &tr, disp, 6, forces, 3); tr.supports = NULL; tr.n_supports = 0; \
    check("unsupported truss 2", FN(truss_solve, S)(&tr, work, 42, disp, 6, react, 6, NULL) == 2); \
    check("null model 260", FN(truss_check, S)(NULL, NULL) == 260); \
    const T portal[4][2] = {{0, 0}, {0, 3}, {4, 3}, {4, 0}}; const FN(member, S) members[3] = {{0, 1, e, LIT(0.01), LIT(1e-4), 0}, \
        {1, 2, e, LIT(0.01), LIT(1e-4), 1}, {2, 3, e, LIT(0.01), LIT(1e-4), 0}}; \
    const FN(support, S) bases[2] = {{0, {1, 1, 1}, {0, 0, 0}}, {3, {1, 1, 1}, {0, 0, 0}}}; \
    const FN(nodal_load, S) lateral[1] = {{1, {5, 0, 0}}}; FN(member_load, S) ml[1] = {{1, {0}}}; \
    CALL(FN(fef_uniform, S), -10, 4, ml[0].fef); \
    const FN(frame, S) fr = {portal, 4, members, 3, bases, 2, lateral, 1, ml, 1}; \
    CALL(FN(frame_check, S), &fr); CALL(FN(frame_solve, S), &fr, work, 156, disp, 12, react, 12); CALL(FN(member_end_forces, S), &fr, disp, 12, recovered, 3); \
    CALL(FN(frame_solve_with_axial, S), &fr, zeros, 3, work, 156, disp, 12, react, 12); CALL(FN(frame_solve_prescribed, S), &fr, zeros, 12, work, 156, disp, 12, react, 12); \
    T axial[3] = {0}; size_t iterations = 0; CALL(FN(frame_solve_p_delta, S), &fr, 20, (T)(TOL), axial, 3, work, 156, disp, 12, react, 12, &iterations); \
    check("p-delta iterations", iterations >= 1 && iterations <= 20); \
    for (size_t i = 0; i < 12; ++i) { check("finite frame displacement", isfinite(disp[i])); check("finite frame reaction", isfinite(react[i])); } \
    for (size_t i = 0; i < 18; ++i) { check("finite member forces", isfinite(recovered[i / 6][i % 6])); } \
}
#define DOUBLE(x) x
#define SINGLE(x) x##F
PRECISION(, double, DOUBLE, 1e-12, 32, 48, 48, 32, 56, 24, 40, 24)
PRECISION(_f32, float, SINGLE, 1e-5, 24, 32, 32, 24, 32, 20, 28, 20)
/* Given caller-owned detail, errors describe the call and success clears it. */
static void error_details(void) {
    const size_t actual[] = {sizeof(rm_frame_error_detail),
        offsetof(rm_frame_error_detail, code), offsetof(rm_frame_error_detail, set),
        offsetof(rm_frame_error_detail, expected), offsetof(rm_frame_error_detail, found),
        offsetof(rm_frame_error_detail, index), offsetof(rm_frame_error_detail, expected_value),
        offsetof(rm_frame_error_detail, found_value), offsetof(rm_frame_error_detail, field),
        offsetof(rm_frame_error_detail, reason)};
    const size_t expected[] = {208, 0, 4, 8, 16, 24, 32, 40, 48, 80};
    for (size_t i = 0; i < sizeof(actual) / sizeof(actual[0]); ++i) {
        check("detail layout", actual[i] == expected[i]);
    }
    rm_frame_error_detail detail; double out[6] = {0};
    check("detail invalid length", rm_frame_fef_uniform(10, 0, out, &detail) == 513);
    check("detail invalid fields", detail.code == 513 && detail.set == 0 &&
        strcmp(detail.field, "l") == 0 && detail.reason[0] != '\0');
    double a[4] = {1, 2, 2, 1}; double b[2] = {1, 1};
    check("detail unstable", rm_frame_ldlt_solve(a, 4, b, 2, &detail) == RM_FRAME_UNSTABLE);
    check("detail dof", detail.code == RM_FRAME_UNSTABLE &&
        detail.set == RM_FRAME_DETAIL_INDEX && detail.index == 1);
    check("detail success", rm_frame_fef_uniform(10, 4, out, &detail) == RM_FRAME_OK);
    const unsigned char *bytes = (const unsigned char *)&detail;
    for (size_t i = 0; i < sizeof(detail); ++i) { check("detail zero", bytes[i] == 0); }
}
/* Given valid inputs, the added exports return status 0 and a finite or exact result. */
static void added_exports(void) {
    double m[36];
    double v[6];
    double s[2] = {0, 0};
    double e[2] = {3, 4};
    double f[6] = {0};
    size_t n = 0;
    float mf[36];
    float vf[6];
    float sf[2] = {0, 0};
    float ef[2] = {3, 4};
    float ff[6] = {0};
    check("geometric local", rm_frame_frame_local_geometric_stiffness(1, 2, m, NULL) == 0);
    check("geometric local f32", rm_frame_frame_local_geometric_stiffness_f32(1, 2, mf, NULL) == 0);
    check("geometric global", rm_frame_frame_global_geometric_stiffness(1, s, e, m, NULL) == 0);
    check("geometric global f32", rm_frame_frame_global_geometric_stiffness_f32(1, sf, ef, mf, NULL) == 0);
    check("timoshenko local", rm_frame_timoshenko_local_stiffness(2e8, 8e7, 0.01, 0.005, 1e-4, 4, m, NULL) == 0);
    check("timoshenko local f32", rm_frame_timoshenko_local_stiffness_f32(2e8f, 8e7f, 0.01f, 0.005f, 1e-4f, 4, mf, NULL) == 0);
    check("timoshenko global", rm_frame_timoshenko_global_stiffness(2e8, 8e7, 0.01, 0.005, 1e-4, s, e, m, NULL) == 0);
    check("timoshenko global f32", rm_frame_timoshenko_global_stiffness_f32(2e8f, 8e7f, 0.01f, 0.005f, 1e-4f, sf, ef, mf, NULL) == 0);
    check("spring local", rm_frame_spring_local_stiffness(2e8, 0.01, 1e-4, 4, 100, 200, m, NULL) == 0);
    check("spring local f32", rm_frame_spring_local_stiffness_f32(2e8f, 0.01f, 1e-4f, 4, 100, 200, mf, NULL) == 0);
    check("spring fixed end", rm_frame_spring_fixed_end(2e8, 1e-4, 4, 100, 200, f, v, NULL) == 0);
    check("spring fixed end f32", rm_frame_spring_fixed_end_f32(2e8f, 1e-4f, 4, 100, 200, ff, vf, NULL) == 0);
    check("check slices", rm_frame_check_slices(6, 42, 6, 6, &n, NULL) == 0 && n == 6);
    check("check slices f32", rm_frame_check_slices_f32(6, 42, 6, 6, &n, NULL) == 0);
    check("check slices short work", rm_frame_check_slices(6, 41, 6, 6, &n, NULL) == 513);
}
int main(void) {
    error_details(); added_exports();
    smoke(); smoke_f32(); models(); models_f32();
    size_t length = 0; CALL(rm_frame_work_len, 6, &length);
    check("work length 42", length == 42);
    check("invalid kind", rm_frame_error_kind(513) == RM_FRAME_INVALID_INPUT);
    const char *const names[] = {"ok", "invalid_input", "unstable", "no_value", "null_pointer", "panic", "unknown_error"};
    for (int32_t i = 0; i <= 6; ++i) { check("kind name", strcmp(rm_frame_error_kind_name(i), names[i]) == 0); }
    check("unknown kind", strcmp(rm_frame_error_kind_name(99), "unknown") == 0); check("version", strlen(rm_frame_version()) > 0);
    (void)printf("%u checks\n", checks); return failed;
}
