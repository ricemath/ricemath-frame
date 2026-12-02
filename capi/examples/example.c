/* Test numbers in consistent units; displacements, reactions and member forces. */
#include "ricemath_frame.h"
#include <stdio.h>
#include <stdlib.h>

static void print_values(const char *label, const double *values, size_t count) {
    (void)printf("%s", label);
    for (size_t i = 0; i < count; ++i) { (void)printf(" %.15g", values[i]); }
    (void)printf("\n");
}

int main(void) {
    const double nodes[3][2] = {{0, 0}, {4, 0}, {2, 3}};
    const rm_frame_bar bars[3] = {{0, 1, 2e8, 0.004}, {1, 2, 2e8, 0.004}, {0, 2, 2e8, 0.004}};
    const rm_frame_support supports[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}};
    const rm_frame_nodal_load loads[1] = {{2, {10, -20, 0}}};
    rm_frame_truss model = {nodes, 3, bars, 3, supports, 2, loads, 1};
    double disp[6] = {0}; double react[6] = {0}; double forces[3] = {0};
    double fef[6] = {0}; float fef32[6] = {0};
    rm_frame_error_detail detail;
    size_t work_len = 0;
    if (rm_frame_work_len(6, &work_len, &detail) != RM_FRAME_OK) { return 1; }
    double *work = calloc(work_len, sizeof(*work));
    if (work == NULL) { return 1; }
    int32_t code = rm_frame_truss_solve(&model, work, work_len, disp, 6, react, 6, &detail);
    if (code != RM_FRAME_OK) { free(work); return 1; }
    print_values("disp", disp, 6);
    print_values("react", react, 6);
    if (rm_frame_bar_forces(&model, disp, 6, forces, 3, &detail) != RM_FRAME_OK) { free(work); return 1; }
    print_values("bar forces", forces, 3);
    if (rm_frame_fef_uniform(10, 4, fef, &detail) != RM_FRAME_OK ||
        rm_frame_fef_uniform_f32(10.0F, 4.0F, fef32, &detail) != RM_FRAME_OK) { free(work); return 1; }
    print_values("fef_uniform", fef, 6);
    (void)printf("fef_uniform_f32");
    for (size_t i = 0; i < 6; ++i) { (void)printf(" %.6g", (double)fef32[i]); }
    (void)printf("\n");
    model.supports = NULL; model.n_supports = 0;
    code = rm_frame_truss_solve(&model, work, work_len, disp, 6, react, 6, &detail);
    (void)printf("unsupported %d %d %s index %llu\n", (int)code,
        (int)rm_frame_error_kind(code), rm_frame_error_kind_name(code), (unsigned long long)detail.index);
    free(work);
    return 0;
}
