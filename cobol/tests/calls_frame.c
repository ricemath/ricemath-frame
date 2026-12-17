/* The C results of every function: tests/gen_tests.py puts the calls at the mark below. */
#include <stdio.h>
#include <string.h>

#include "ricemath_frame.h"

int rm_num(void *text, void *out);
int rm_numf(void *text, void *out);
int rm_dump(void *label, int rc, void *data, size_t n);
int rm_dump_text(void *label, void *text);

static double VD[401], VDO[3001];
static float VF[401], VFO[3001];
static size_t OUT_SIZE;
static rm_frame_error_detail detail;

static const double nodes[2][2] = {{0, 0}, {4, 0}};
static const float nodesf[2][2] = {{0, 0}, {4, 0}};
static const rm_frame_bar bar = {0, 1, 200000000, 0.01};
static const rm_frame_bar_f32 barf = {0, 1, 200000000.0f, 0.01f};
static const rm_frame_member member = {0, 1, 200000000, 0.01, 0.0001, 0};
static const rm_frame_member_f32 memberf = {0, 1, 200000000.0f, 0.01f, 0.0001f, 0};
static const rm_frame_support tsup[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}};
static const rm_frame_support_f32 tsupf[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}};
static const rm_frame_support fsup = {0, {1, 1, 1}, {0, 0, 0}};
static const rm_frame_support_f32 fsupf = {0, {1, 1, 1}, {0, 0, 0}};
static const rm_frame_nodal_load load = {1, {10, -10, 0}};
static const rm_frame_nodal_load_f32 loadf = {1, {10, -10, 0}};
static const rm_frame_member_load mload = {0, {0, 1, 1, 0, 1, -1}};
static const rm_frame_member_load_f32 mloadf = {0, {0, 1, 1, 0, 1, -1}};

static void reset(void) {
    memset(VD, 0, sizeof VD);
    memset(VF, 0, sizeof VF);
    for (int i = 0; i < 3001; i++) {
        VDO[i] = 91;
        VFO[i] = 91;
    }
    OUT_SIZE = 91;
    memset(&detail, 0, sizeof detail);
}

int main(void) {
    const rm_frame_truss M_TRUSS = {nodes, 2, &bar, 1, tsup, 2, &load, 1};
    const rm_frame_truss_f32 M_TRUSSF32 = {nodesf, 2, &barf, 1, tsupf, 2, &loadf, 1};
    const rm_frame_frame M_FRAME = {nodes, 2, &member, 1, &fsup, 1, &load, 1, &mload, 1};
    const rm_frame_frame_f32 M_FRAMEF32 = {nodesf, 2, &memberf, 1, &fsupf, 1, &loadf, 1, &mloadf, 1};
    int rc;

    rm_dump_text("version", (void *)rm_frame_version());
    rm_dump_text("kind_name", (void *)rm_frame_error_kind_name(513));
    rc = rm_frame_error_kind(513);
    rm_dump("kind", rc, &rc, sizeof rc);
@CALLS@
    reset();
    rc = rm_frame_fef_uniform(1, 1, NULL, &detail);
    rm_dump("null_out", rc, &detail, sizeof detail);
    return 0;
}
