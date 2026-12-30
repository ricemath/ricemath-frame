/* Given the uncertain header, when a C99 program calls the plain, _u and _propagate forms,
 * then the values agree, note and errors behave, and a second header with the same guarded
 * types does not clash. The same file compiles as C++ (see tools/gate.sh). */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "second_measured.h"
#include "ricemath_frame_uncertain.h"

/* A check adds 1 to the failure count and prints the line; there is no branch in the caller. */
static int note_fail(int ok, int line, const char *text)
{
    if (ok) {
        return 0;
    }
    fprintf(stderr, "line %d: %s\n", line, text);
    return 1;
}

#define CHECK(c) failures += note_fail((c) ? 1 : 0, __LINE__, #c)

static int same_bits(double a, double b)
{
    uint64_t x;
    uint64_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int check_values(void)
{
    int failures = 0;
    double plain[6];
    rm_measured_out out[6];
    rm_measured w = { -10.0, 0.5 };
    rm_measured l = { 4.0, 0.0 };
    int k;

    CHECK(sizeof(rm_measured) == 2 * sizeof(double));
    CHECK(sizeof(rm_measured_out) == 24);
    CHECK(sizeof(rm_measured_out_f32) == 12);
    CHECK(rm_frame_fef_uniform(w.value, l.value, plain, NULL) == 0);
    CHECK(rm_frame_fef_uniform_u(w, l, out, NULL) == 0);
    for (k = 0; k < 6; k++) {
        CHECK(same_bits(out[k].value, plain[k]));
        CHECK(out[k].note == 0);
    }
    CHECK(fabs(out[1].std_dev - 1.0) < 1e-12);
    return failures;
}

static int check_notes_and_errors(void)
{
    int failures = 0;
    rm_measured_out out[6];
    rm_measured w = { -10.0, 0.5 };
    rm_measured l = { 4.0, 0.0 };
    rm_measured far_end = { 1.0, 0.6 };
    rm_measured bad = { 1.0, -1.0 };
    rm_frame_error_detail detail;
    int32_t status;

    /* near_limit: status 0 and a note that names input 2. */
    status = rm_frame_fef_uniform_u(w, far_end, out, NULL);
    CHECK(status == 0);
    CHECK(out[0].note == RM_FRAME_NOTE_NEAR_LIMIT + 256 * 2);
    CHECK(strncmp(rm_frame_note_text(out[0].note), "near_limit", 10) == 0);

    /* An error writes nothing. */
    out[0].value = 7.0;
    out[0].note = 9;
    status = rm_frame_fef_uniform_u(w, bad, out, &detail);
    CHECK(status == RM_FRAME_BAD_STD_DEV + 256 * 2);
    CHECK(out[0].value == 7.0 && out[0].note == 9);
    CHECK(detail.code == status);
    CHECK(rm_frame_fef_uniform_u(w, l, NULL, NULL) == RM_FRAME_NULL_POINTER + 256 * 3);
    return failures;
}

static int check_array_form(void)
{
    int failures = 0;
    const double value[2] = { -10.0, 4.0 };
    const double std_dev[2] = { 0.5, 0.0 };
    double ov[6];
    double os[6];
    double grad[12];
    int32_t on[6];
    int32_t status = rm_frame_fef_uniform_propagate(value, std_dev, NULL, ov, os, on, grad, NULL);

    CHECK(status == 0);
    CHECK(fabs(grad[2] + 2.0) < 1e-12 && fabs(grad[3] - 5.0) < 1e-12);
    CHECK(fabs(os[1] - 1.0) < 1e-12);
    return failures;
}

int main(void)
{
    if (check_values() + check_notes_and_errors() + check_array_form() != 0) {
        return 1;
    }
    puts("uncertain smoke ok");
    return 0;
}
