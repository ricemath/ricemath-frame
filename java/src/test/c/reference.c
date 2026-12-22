#include "ricemath_frame.h"
#include <stdio.h>
#include <stdlib.h>
int main(void) {
rm_frame_error_detail detail;
{
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_local_stiffness(200.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame_local_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("frame_local_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_local_stiffness_f32(200.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame_local_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_local_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[2] = {0.0, 0.0};
double end[2] = {4.0, 0.0};
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_global_stiffness(200.0, 1.0, 3.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "frame_global_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("frame_global_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[2] = {0.0, 0.0};
float end[2] = {4.0, 0.0};
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_global_stiffness_f32(200.0, 1.0, 3.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "frame_global_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_global_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[2] = {0.0, 0.0};
double end[2] = {4.0, 0.0};
double out[16] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0};
int status = rm_frame_truss_global_stiffness(200.0, 1.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "truss_global_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("truss_global_stiffness");
for (size_t i = 0; i < 16; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[2] = {0.0, 0.0};
float end[2] = {4.0, 0.0};
float out[16] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0};
int status = rm_frame_truss_global_stiffness_f32(200.0, 1.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "truss_global_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("truss_global_stiffness_f32");
for (size_t i = 0; i < 16; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_released_local_stiffness(200.0, 1.0, 3.0, 4.0, 2, out, &detail);
if (status != 0) { fprintf(stderr, "released_local_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("released_local_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_released_local_stiffness_f32(200.0, 1.0, 3.0, 4.0, 2, out, &detail);
if (status != 0) { fprintf(stderr, "released_local_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("released_local_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double fef[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_released_fixed_end(4.0, fef, 2, out, &detail);
if (status != 0) { fprintf(stderr, "released_fixed_end: %d %s\n", status, detail.reason); return 1; }
printf("released_fixed_end");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float fef[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_released_fixed_end_f32(4.0, fef, 2, out, &detail);
if (status != 0) { fprintf(stderr, "released_fixed_end_f32: %d %s\n", status, detail.reason); return 1; }
printf("released_fixed_end_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[2] = {0.0, 0.0};
double end[2] = {4.0, 0.0};
double out[2] = {1.0, 2.0};
int status = rm_frame_local_load(1.0, 1.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "local_load: %d %s\n", status, detail.reason); return 1; }
printf("local_load");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[2] = {0.0, 0.0};
float end[2] = {4.0, 0.0};
float out[2] = {1.0, 2.0};
int status = rm_frame_local_load_f32(1.0, 1.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "local_load_f32: %d %s\n", status, detail.reason); return 1; }
printf("local_load_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[2] = {0.0, 0.0};
double end[2] = {4.0, 0.0};
double out[2] = {1.0, 2.0};
int status = rm_frame_projected_load(1.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "projected_load: %d %s\n", status, detail.reason); return 1; }
printf("projected_load");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[2] = {0.0, 0.0};
float end[2] = {4.0, 0.0};
float out[2] = {1.0, 2.0};
int status = rm_frame_projected_load_f32(1.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "projected_load_f32: %d %s\n", status, detail.reason); return 1; }
printf("projected_load_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_uniform(-2.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_uniform: %d %s\n", status, detail.reason); return 1; }
printf("fef_uniform");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_uniform_f32(-2.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_uniform_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_uniform_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_partial_uniform(-2.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_partial_uniform: %d %s\n", status, detail.reason); return 1; }
printf("fef_partial_uniform");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_partial_uniform_f32(-2.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_partial_uniform_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_partial_uniform_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_point(1.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_point: %d %s\n", status, detail.reason); return 1; }
printf("fef_point");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_point_f32(1.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_point_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_point_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_couple(1.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_couple: %d %s\n", status, detail.reason); return 1; }
printf("fef_couple");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_couple_f32(1.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_couple_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_couple_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_linear(-2.0, -3.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_linear: %d %s\n", status, detail.reason); return 1; }
printf("fef_linear");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_linear_f32(-2.0, -3.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_linear_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_linear_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_axial_uniform(2.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_axial_uniform: %d %s\n", status, detail.reason); return 1; }
printf("fef_axial_uniform");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_axial_uniform_f32(2.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_axial_uniform_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_axial_uniform_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_axial_point(1.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_axial_point: %d %s\n", status, detail.reason); return 1; }
printf("fef_axial_point");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_axial_point_f32(1.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_axial_point_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_axial_point_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_thermal(200.0, 1.0, 3.0, 0.001, 3.0, 2.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_thermal: %d %s\n", status, detail.reason); return 1; }
printf("fef_thermal");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_fef_thermal_f32(200.0, 1.0, 3.0, 0.001f, 3.0, 2.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "fef_thermal_f32: %d %s\n", status, detail.reason); return 1; }
printf("fef_thermal_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces(q, -2.0, 2.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces: %d %s\n", status, detail.reason); return 1; }
printf("section_forces");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
float out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_f32(q, -2.0, 2.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_f32");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double d[6] = {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection(d, 200.0, 3.0, -2.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float d[6] = {0.0, 0.0, 0.0, 0.1f, 0.2f, 0.3f};
float out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_f32(d, 200.0, 3.0, -2.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_point(q, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_point: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_point");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
float out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_point_f32(q, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_point_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_point_f32");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_linear(q, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_linear: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_linear");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
float out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_linear_f32(q, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_linear_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_linear_f32");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_couple(q, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_couple: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_couple");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float q[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
float out[3] = {1.0, 2.0, 3.0};
int status = rm_frame_section_forces_couple_f32(q, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_forces_couple_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_forces_couple_f32");
for (size_t i = 0; i < 3; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double d[6] = {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_point(d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_point: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_point");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float d[6] = {0.0, 0.0, 0.0, 0.1f, 0.2f, 0.3f};
float out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_point_f32(d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_point_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_point_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double d[6] = {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_couple(d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_couple: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_couple");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float d[6] = {0.0, 0.0, 0.0, 0.1f, 0.2f, 0.3f};
float out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_couple_f32(d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_couple_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_couple_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double d[6] = {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double load[4] = {-1.0, -2.0, 1.0, 3.0};
double out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_linear(d, 200.0, 3.0, load, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_linear: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_linear");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float d[6] = {0.0, 0.0, 0.0, 0.1f, 0.2f, 0.3f};
float load[4] = {-1.0, -2.0, 1.0, 3.0};
float out[2] = {1.0, 2.0};
int status = rm_frame_section_deflection_linear_f32(d, 200.0, 3.0, load, 4.0, 2.0, out, &detail);
if (status != 0) { fprintf(stderr, "section_deflection_linear_f32: %d %s\n", status, detail.reason); return 1; }
printf("section_deflection_linear_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double a[4] = {4.0, 1.0, 1.0, 3.0};
double b[2] = {1.0, 2.0};
int status = rm_frame_ldlt_solve(a, 4, b, 2, &detail);
if (status != 0) { fprintf(stderr, "ldlt_solve: %d %s\n", status, detail.reason); return 1; }
printf("ldlt_solve");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)a[i]);
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)b[i]);
printf("\n");
}
{
float a[4] = {4.0, 1.0, 1.0, 3.0};
float b[2] = {1.0, 2.0};
int status = rm_frame_ldlt_solve_f32(a, 4, b, 2, &detail);
if (status != 0) { fprintf(stderr, "ldlt_solve_f32: %d %s\n", status, detail.reason); return 1; }
printf("ldlt_solve_f32");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)a[i]);
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)b[i]);
printf("\n");
}
{
double start[3] = {0.0, 0.0, 0.0};
double end[3] = {4.0, 0.0, 0.0};
double up[3] = {0.0, 0.0, 1.0};
double out[9] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0};
int status = rm_frame_frame3d_rotation(start, end, up, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_rotation: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_rotation");
for (size_t i = 0; i < 9; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[144] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 39.0, 40.0, 41.0, 42.0, 43.0, 44.0, 45.0, 46.0, 47.0, 48.0, 49.0, 50.0, 51.0, 52.0, 53.0, 54.0, 55.0, 56.0, 57.0, 58.0, 59.0, 60.0, 61.0, 62.0, 63.0, 64.0, 65.0, 66.0, 67.0, 68.0, 69.0, 70.0, 71.0, 72.0, 73.0, 74.0, 75.0, 76.0, 77.0, 78.0, 79.0, 80.0, 81.0, 82.0, 83.0, 84.0, 85.0, 86.0, 87.0, 88.0, 89.0, 90.0, 91.0, 92.0, 93.0, 94.0, 95.0, 96.0, 97.0, 98.0, 99.0, 100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0, 107.0, 108.0, 109.0, 110.0, 111.0, 112.0, 113.0, 114.0, 115.0, 116.0, 117.0, 118.0, 119.0, 120.0, 121.0, 122.0, 123.0, 124.0, 125.0, 126.0, 127.0, 128.0, 129.0, 130.0, 131.0, 132.0, 133.0, 134.0, 135.0, 136.0, 137.0, 138.0, 139.0, 140.0, 141.0, 142.0, 143.0, 144.0};
int status = rm_frame_frame3d_local_stiffness(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_local_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_local_stiffness");
for (size_t i = 0; i < 144; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[3] = {0.0, 0.0, 0.0};
double end[3] = {4.0, 0.0, 0.0};
double up[3] = {0.0, 0.0, 1.0};
double out[144] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 39.0, 40.0, 41.0, 42.0, 43.0, 44.0, 45.0, 46.0, 47.0, 48.0, 49.0, 50.0, 51.0, 52.0, 53.0, 54.0, 55.0, 56.0, 57.0, 58.0, 59.0, 60.0, 61.0, 62.0, 63.0, 64.0, 65.0, 66.0, 67.0, 68.0, 69.0, 70.0, 71.0, 72.0, 73.0, 74.0, 75.0, 76.0, 77.0, 78.0, 79.0, 80.0, 81.0, 82.0, 83.0, 84.0, 85.0, 86.0, 87.0, 88.0, 89.0, 90.0, 91.0, 92.0, 93.0, 94.0, 95.0, 96.0, 97.0, 98.0, 99.0, 100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0, 107.0, 108.0, 109.0, 110.0, 111.0, 112.0, 113.0, 114.0, 115.0, 116.0, 117.0, 118.0, 119.0, 120.0, 121.0, 122.0, 123.0, 124.0, 125.0, 126.0, 127.0, 128.0, 129.0, 130.0, 131.0, 132.0, 133.0, 134.0, 135.0, 136.0, 137.0, 138.0, 139.0, 140.0, 141.0, 142.0, 143.0, 144.0};
int status = rm_frame_frame3d_global_stiffness(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, start, end, up, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_global_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_global_stiffness");
for (size_t i = 0; i < 144; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[1] = {0.0};
int status = rm_frame_frame3d_amplify_p_delta_af(2.0, 1.0, 10.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_amplify_p_delta_af: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_amplify_p_delta_af");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double cases[4] = {1.0, 2.0, 3.0, 4.0};
double factors[2] = {2.0, 3.0};
double out[2] = {0.0, 0.0};
int status = rm_frame_frame3d_combine(cases, factors, 2, 2, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_combine: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_combine");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[3] = {0.0, 0.0, 0.0};
float end[3] = {4.0, 0.0, 0.0};
float up[3] = {0.0, 0.0, 1.0};
float out[9] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0};
int status = rm_frame_frame3d_rotation_f32(start, end, up, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_rotation_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_rotation_f32");
for (size_t i = 0; i < 9; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[144] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 39.0, 40.0, 41.0, 42.0, 43.0, 44.0, 45.0, 46.0, 47.0, 48.0, 49.0, 50.0, 51.0, 52.0, 53.0, 54.0, 55.0, 56.0, 57.0, 58.0, 59.0, 60.0, 61.0, 62.0, 63.0, 64.0, 65.0, 66.0, 67.0, 68.0, 69.0, 70.0, 71.0, 72.0, 73.0, 74.0, 75.0, 76.0, 77.0, 78.0, 79.0, 80.0, 81.0, 82.0, 83.0, 84.0, 85.0, 86.0, 87.0, 88.0, 89.0, 90.0, 91.0, 92.0, 93.0, 94.0, 95.0, 96.0, 97.0, 98.0, 99.0, 100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0, 107.0, 108.0, 109.0, 110.0, 111.0, 112.0, 113.0, 114.0, 115.0, 116.0, 117.0, 118.0, 119.0, 120.0, 121.0, 122.0, 123.0, 124.0, 125.0, 126.0, 127.0, 128.0, 129.0, 130.0, 131.0, 132.0, 133.0, 134.0, 135.0, 136.0, 137.0, 138.0, 139.0, 140.0, 141.0, 142.0, 143.0, 144.0};
int status = rm_frame_frame3d_local_stiffness_f32(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_local_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_local_stiffness_f32");
for (size_t i = 0; i < 144; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[3] = {0.0, 0.0, 0.0};
float end[3] = {4.0, 0.0, 0.0};
float up[3] = {0.0, 0.0, 1.0};
float out[144] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 39.0, 40.0, 41.0, 42.0, 43.0, 44.0, 45.0, 46.0, 47.0, 48.0, 49.0, 50.0, 51.0, 52.0, 53.0, 54.0, 55.0, 56.0, 57.0, 58.0, 59.0, 60.0, 61.0, 62.0, 63.0, 64.0, 65.0, 66.0, 67.0, 68.0, 69.0, 70.0, 71.0, 72.0, 73.0, 74.0, 75.0, 76.0, 77.0, 78.0, 79.0, 80.0, 81.0, 82.0, 83.0, 84.0, 85.0, 86.0, 87.0, 88.0, 89.0, 90.0, 91.0, 92.0, 93.0, 94.0, 95.0, 96.0, 97.0, 98.0, 99.0, 100.0, 101.0, 102.0, 103.0, 104.0, 105.0, 106.0, 107.0, 108.0, 109.0, 110.0, 111.0, 112.0, 113.0, 114.0, 115.0, 116.0, 117.0, 118.0, 119.0, 120.0, 121.0, 122.0, 123.0, 124.0, 125.0, 126.0, 127.0, 128.0, 129.0, 130.0, 131.0, 132.0, 133.0, 134.0, 135.0, 136.0, 137.0, 138.0, 139.0, 140.0, 141.0, 142.0, 143.0, 144.0};
int status = rm_frame_frame3d_global_stiffness_f32(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, start, end, up, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_global_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_global_stiffness_f32");
for (size_t i = 0; i < 144; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[1] = {0.0};
int status = rm_frame_frame3d_amplify_p_delta_af_f32(2.0, 1.0, 10.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_amplify_p_delta_af_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_amplify_p_delta_af_f32");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float cases[4] = {1.0, 2.0, 3.0, 4.0};
float factors[2] = {2.0, 3.0};
float out[2] = {0.0, 0.0};
int status = rm_frame_frame3d_combine_f32(cases, factors, 2, 2, out, &detail);
if (status != 0) { fprintf(stderr, "frame3d_combine_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame3d_combine_f32");
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[9] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0};
int status = rm_frame_inclined_rotation(0.6, 0.8, out, &detail);
if (status != 0) { fprintf(stderr, "inclined_rotation: %d %s\n", status, detail.reason); return 1; }
printf("inclined_rotation");
for (size_t i = 0; i < 9; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double k[36] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0};
double f[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_inclined_restrain(k, 36, f, 6, 1, 0.6, 0.8, &detail);
if (status != 0) { fprintf(stderr, "inclined_restrain: %d %s\n", status, detail.reason); return 1; }
printf("inclined_restrain");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)k[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)f[i]);
printf("\n");
}
{
double v[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_inclined_restore(v, 6, 1, 0.6, 0.8, &detail);
if (status != 0) { fprintf(stderr, "inclined_restore: %d %s\n", status, detail.reason); return 1; }
printf("inclined_restore");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)v[i]);
printf("\n");
}
{
double a[4] = {4.0, 1.0, 1.0, 3.0};
size_t out[1] = {0};
int status = rm_frame_half_bandwidth(a, 4, 2, out, &detail);
if (status != 0) { fprintf(stderr, "half_bandwidth: %d %s\n", status, detail.reason); return 1; }
printf("half_bandwidth");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double a[4] = {4.0, 1.0, 1.0, 3.0};
double band[4] = {4.0, 0.0, 3.0, 1.0};
int status = rm_frame_band_from_dense(a, 4, 2, 1, band, 4, &detail);
if (status != 0) { fprintf(stderr, "band_from_dense: %d %s\n", status, detail.reason); return 1; }
printf("band_from_dense");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)band[i]);
printf("\n");
}
{
double band[4] = {4.0, 0.0, 3.0, 1.0};
double b[2] = {1.0, 2.0};
int status = rm_frame_band_ldlt_solve(band, 4, 1, b, 2, &detail);
if (status != 0) { fprintf(stderr, "band_ldlt_solve: %d %s\n", status, detail.reason); return 1; }
printf("band_ldlt_solve");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)band[i]);
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)b[i]);
printf("\n");
}
{
float out[9] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0};
int status = rm_frame_inclined_rotation_f32(0.6f, 0.8f, out, &detail);
if (status != 0) { fprintf(stderr, "inclined_rotation_f32: %d %s\n", status, detail.reason); return 1; }
printf("inclined_rotation_f32");
for (size_t i = 0; i < 9; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float k[36] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0};
float f[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_inclined_restrain_f32(k, 36, f, 6, 1, 0.6f, 0.8f, &detail);
if (status != 0) { fprintf(stderr, "inclined_restrain_f32: %d %s\n", status, detail.reason); return 1; }
printf("inclined_restrain_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)k[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)f[i]);
printf("\n");
}
{
float v[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_inclined_restore_f32(v, 6, 1, 0.6f, 0.8f, &detail);
if (status != 0) { fprintf(stderr, "inclined_restore_f32: %d %s\n", status, detail.reason); return 1; }
printf("inclined_restore_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)v[i]);
printf("\n");
}
{
float a[4] = {4.0, 1.0, 1.0, 3.0};
size_t out[1] = {0};
int status = rm_frame_half_bandwidth_f32(a, 4, 2, out, &detail);
if (status != 0) { fprintf(stderr, "half_bandwidth_f32: %d %s\n", status, detail.reason); return 1; }
printf("half_bandwidth_f32");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float a[4] = {4.0, 1.0, 1.0, 3.0};
float band[4] = {4.0, 0.0, 3.0, 1.0};
int status = rm_frame_band_from_dense_f32(a, 4, 2, 1, band, 4, &detail);
if (status != 0) { fprintf(stderr, "band_from_dense_f32: %d %s\n", status, detail.reason); return 1; }
printf("band_from_dense_f32");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)band[i]);
printf("\n");
}
{
float band[4] = {4.0, 0.0, 3.0, 1.0};
float b[2] = {1.0, 2.0};
int status = rm_frame_band_ldlt_solve_f32(band, 4, 1, b, 2, &detail);
if (status != 0) { fprintf(stderr, "band_ldlt_solve_f32: %d %s\n", status, detail.reason); return 1; }
printf("band_ldlt_solve_f32");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)band[i]);
for (size_t i = 0; i < 2; i++) printf("\t%.17g", (double)b[i]);
printf("\n");
}
{
size_t out[1] = {0};
int status = rm_frame_work_len(2, out, &detail);
if (status != 0) { fprintf(stderr, "work_len: %d %s\n", status, detail.reason); return 1; }
printf("work_len");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_local_geometric_stiffness(2.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame_local_geometric_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("frame_local_geometric_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_local_geometric_stiffness_f32(2.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "frame_local_geometric_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_local_geometric_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[2] = {0.0, 0.0};
double end[2] = {4.0, 0.0};
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_global_geometric_stiffness(2.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "frame_global_geometric_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("frame_global_geometric_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[2] = {0.0, 0.0};
float end[2] = {4.0, 0.0};
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_frame_global_geometric_stiffness_f32(2.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "frame_global_geometric_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_global_geometric_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_timoshenko_local_stiffness(200.0, 80.0, 1.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "timoshenko_local_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("timoshenko_local_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_timoshenko_local_stiffness_f32(200.0, 80.0, 1.0, 1.0, 3.0, 4.0, out, &detail);
if (status != 0) { fprintf(stderr, "timoshenko_local_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("timoshenko_local_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double start[2] = {0.0, 0.0};
double end[2] = {4.0, 0.0};
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_timoshenko_global_stiffness(200.0, 80.0, 1.0, 1.0, 3.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "timoshenko_global_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("timoshenko_global_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float start[2] = {0.0, 0.0};
float end[2] = {4.0, 0.0};
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_timoshenko_global_stiffness_f32(200.0, 80.0, 1.0, 1.0, 3.0, start, end, out, &detail);
if (status != 0) { fprintf(stderr, "timoshenko_global_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("timoshenko_global_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_spring_local_stiffness(200.0, 1.0, 3.0, 4.0, 2.0, 3.0, out, &detail);
if (status != 0) { fprintf(stderr, "spring_local_stiffness: %d %s\n", status, detail.reason); return 1; }
printf("spring_local_stiffness");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float out[36] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0};
int status = rm_frame_spring_local_stiffness_f32(200.0, 1.0, 3.0, 4.0, 2.0, 3.0, out, &detail);
if (status != 0) { fprintf(stderr, "spring_local_stiffness_f32: %d %s\n", status, detail.reason); return 1; }
printf("spring_local_stiffness_f32");
for (size_t i = 0; i < 36; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
double fef[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_spring_fixed_end(200.0, 3.0, 4.0, 2.0, 3.0, fef, out, &detail);
if (status != 0) { fprintf(stderr, "spring_fixed_end: %d %s\n", status, detail.reason); return 1; }
printf("spring_fixed_end");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
float fef[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
float out[6] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
int status = rm_frame_spring_fixed_end_f32(200.0, 3.0, 4.0, 2.0, 3.0, fef, out, &detail);
if (status != 0) { fprintf(stderr, "spring_fixed_end_f32: %d %s\n", status, detail.reason); return 1; }
printf("spring_fixed_end_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
size_t out[1] = {0};
int status = rm_frame_check_slices(3, 12, 3, 3, out, &detail);
if (status != 0) { fprintf(stderr, "check_slices: %d %s\n", status, detail.reason); return 1; }
printf("check_slices");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
size_t out[1] = {0};
int status = rm_frame_check_slices_f32(3, 12, 3, 3, out, &detail);
if (status != 0) { fprintf(stderr, "check_slices_f32: %d %s\n", status, detail.reason); return 1; }
printf("check_slices_f32");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_support supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar bar = {0,1,200,2};
rm_frame_truss model = {nodes,2,&bar,1,supports,2,&load,1};
int status = rm_frame_truss_check(&model, &detail);
if (status != 0) { fprintf(stderr, "truss_check: %d %s\n", status, detail.reason); return 1; }
printf("truss_check");
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_member member = {0,1,200,2,3,0};
rm_frame_member_load ml = {0, {0,1,0,0,1,0}};
rm_frame_frame model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
int status = rm_frame_frame_check(&model, &detail);
if (status != 0) { fprintf(stderr, "frame_check: %d %s\n", status, detail.reason); return 1; }
printf("frame_check");
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_support supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar bar = {0,1,200,2};
rm_frame_truss model = {nodes,2,&bar,1,supports,2,&load,1};
double work[20] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double disp[4] = {0.0, 0.0, 0.0, 0.0};
double react[4] = {0.0, 0.0, 0.0, 0.0};
int status = rm_frame_truss_solve(&model, work, 20, disp, 4, react, 4, &detail);
if (status != 0) { fprintf(stderr, "truss_solve: %d %s\n", status, detail.reason); return 1; }
printf("truss_solve");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_support supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar bar = {0,1,200,2};
rm_frame_truss model = {nodes,2,&bar,1,supports,2,&load,1};
double disp[4] = {0.0, 0.0, 0.0, 0.0};
double out[1] = {0.0};
int status = rm_frame_bar_forces(&model, disp, 4, out, 1, &detail);
if (status != 0) { fprintf(stderr, "bar_forces: %d %s\n", status, detail.reason); return 1; }
printf("bar_forces");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_member member = {0,1,200,2,3,0};
rm_frame_member_load ml = {0, {0,1,0,0,1,0}};
rm_frame_frame model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
double work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_frame_solve(&model, work, 42, disp, 6, react, 6, &detail);
if (status != 0) { fprintf(stderr, "frame_solve: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_member member = {0,1,200,2,3,0};
rm_frame_member_load ml = {0, {0,1,0,0,1,0}};
rm_frame_frame model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
double disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double out[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_member_end_forces(&model, disp, 6, (double (*)[6])out, 1, &detail);
if (status != 0) { fprintf(stderr, "member_end_forces: %d %s\n", status, detail.reason); return 1; }
printf("member_end_forces");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_member member = {0,1,200,2,3,0};
rm_frame_member_load ml = {0, {0,1,0,0,1,0}};
rm_frame_frame model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
double axial[1] = {0.0};
double work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_frame_solve_with_axial(&model, axial, 1, work, 42, disp, 6, react, 6, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_with_axial: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_with_axial");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_member member = {0,1,200,2,3,0};
rm_frame_member_load ml = {0, {0,1,0,0,1,0}};
rm_frame_frame model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
double prescribed[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_frame_solve_prescribed(&model, prescribed, 6, work, 42, disp, 6, react, 6, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_prescribed: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_prescribed");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_support supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar bar = {0,1,200,2};
rm_frame_truss model = {nodes,2,&bar,1,supports,2,&load,1};
double strain[1] = {0.01f};
double prescribed[4] = {0.0, 0.0, 0.0, 0.0};
double work[20] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double disp[4] = {0.0, 0.0, 0.0, 0.0};
double react[4] = {0.0, 0.0, 0.0, 0.0};
int status = rm_frame_truss_solve_imposed(&model, strain, 1, prescribed, 4, work, 20, disp, 4, react, 4, &detail);
if (status != 0) { fprintf(stderr, "truss_solve_imposed: %d %s\n", status, detail.reason); return 1; }
printf("truss_solve_imposed");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_support supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar bar = {0,1,200,2};
rm_frame_truss model = {nodes,2,&bar,1,supports,2,&load,1};
double strain[1] = {0.01f};
double disp[4] = {0.0, 0.0, 0.0, 0.0};
double out[1] = {0.0};
int status = rm_frame_bar_forces_imposed(&model, strain, 1, disp, 4, out, 1, &detail);
if (status != 0) { fprintf(stderr, "bar_forces_imposed: %d %s\n", status, detail.reason); return 1; }
printf("bar_forces_imposed");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_support_f32 supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar_f32 bar = {0,1,200,2};
rm_frame_truss_f32 model = {nodes,2,&bar,1,supports,2,&load,1};
int status = rm_frame_truss_check_f32(&model, &detail);
if (status != 0) { fprintf(stderr, "truss_check_f32: %d %s\n", status, detail.reason); return 1; }
printf("truss_check_f32");
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_member_f32 member = {0,1,200,2,3,0};
rm_frame_member_load_f32 ml = {0, {0,1,0,0,1,0}};
rm_frame_frame_f32 model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
int status = rm_frame_frame_check_f32(&model, &detail);
if (status != 0) { fprintf(stderr, "frame_check_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_check_f32");
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_support_f32 supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar_f32 bar = {0,1,200,2};
rm_frame_truss_f32 model = {nodes,2,&bar,1,supports,2,&load,1};
float work[20] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float disp[4] = {0.0, 0.0, 0.0, 0.0};
float react[4] = {0.0, 0.0, 0.0, 0.0};
int status = rm_frame_truss_solve_f32(&model, work, 20, disp, 4, react, 4, &detail);
if (status != 0) { fprintf(stderr, "truss_solve_f32: %d %s\n", status, detail.reason); return 1; }
printf("truss_solve_f32");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_support_f32 supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar_f32 bar = {0,1,200,2};
rm_frame_truss_f32 model = {nodes,2,&bar,1,supports,2,&load,1};
float disp[4] = {0.0, 0.0, 0.0, 0.0};
float out[1] = {0.0};
int status = rm_frame_bar_forces_f32(&model, disp, 4, out, 1, &detail);
if (status != 0) { fprintf(stderr, "bar_forces_f32: %d %s\n", status, detail.reason); return 1; }
printf("bar_forces_f32");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_member_f32 member = {0,1,200,2,3,0};
rm_frame_member_load_f32 ml = {0, {0,1,0,0,1,0}};
rm_frame_frame_f32 model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
float work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_frame_solve_f32(&model, work, 42, disp, 6, react, 6, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_member_f32 member = {0,1,200,2,3,0};
rm_frame_member_load_f32 ml = {0, {0,1,0,0,1,0}};
rm_frame_frame_f32 model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
float disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float out[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_member_end_forces_f32(&model, disp, 6, (float (*)[6])out, 1, &detail);
if (status != 0) { fprintf(stderr, "member_end_forces_f32: %d %s\n", status, detail.reason); return 1; }
printf("member_end_forces_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_member_f32 member = {0,1,200,2,3,0};
rm_frame_member_load_f32 ml = {0, {0,1,0,0,1,0}};
rm_frame_frame_f32 model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
float axial[1] = {0.0};
float work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_frame_solve_with_axial_f32(&model, axial, 1, work, 42, disp, 6, react, 6, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_with_axial_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_with_axial_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_member_f32 member = {0,1,200,2,3,0};
rm_frame_member_load_f32 ml = {0, {0,1,0,0,1,0}};
rm_frame_frame_f32 model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
float prescribed[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
int status = rm_frame_frame_solve_prescribed_f32(&model, prescribed, 6, work, 42, disp, 6, react, 6, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_prescribed_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_prescribed_f32");
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_support_f32 supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar_f32 bar = {0,1,200,2};
rm_frame_truss_f32 model = {nodes,2,&bar,1,supports,2,&load,1};
float strain[1] = {0.01f};
float prescribed[4] = {0.0, 0.0, 0.0, 0.0};
float work[20] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float disp[4] = {0.0, 0.0, 0.0, 0.0};
float react[4] = {0.0, 0.0, 0.0, 0.0};
int status = rm_frame_truss_solve_imposed_f32(&model, strain, 1, prescribed, 4, work, 20, disp, 4, react, 4, &detail);
if (status != 0) { fprintf(stderr, "truss_solve_imposed_f32: %d %s\n", status, detail.reason); return 1; }
printf("truss_solve_imposed_f32");
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 4; i++) printf("\t%.17g", (double)react[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,0}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_support_f32 supports[2] = {support, {1, {0,1,0}, {0,0,0}}};
rm_frame_bar_f32 bar = {0,1,200,2};
rm_frame_truss_f32 model = {nodes,2,&bar,1,supports,2,&load,1};
float strain[1] = {0.01f};
float disp[4] = {0.0, 0.0, 0.0, 0.0};
float out[1] = {0.0};
int status = rm_frame_bar_forces_imposed_f32(&model, strain, 1, disp, 4, out, 1, &detail);
if (status != 0) { fprintf(stderr, "bar_forces_imposed_f32: %d %s\n", status, detail.reason); return 1; }
printf("bar_forces_imposed_f32");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)out[i]);
printf("\n");
}
{
const double nodes[2][2] = {{0,0},{4,0}};
rm_frame_support support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load load = {1, {-1,-2,0}};
rm_frame_member member = {0,1,200,2,3,0};
rm_frame_member_load ml = {0, {0,1,0,0,1,0}};
rm_frame_frame model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
double axial[1] = {0.0};
double work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
size_t iterations[1] = {0};
int status = rm_frame_frame_solve_p_delta(&model, 20, 0.001, axial, 1, work, 42, disp, 6, react, 6, iterations, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_p_delta: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_p_delta");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)axial[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)iterations[i]);
printf("\n");
}
{
const float nodes[2][2] = {{0,0},{4,0}};
rm_frame_support_f32 support = {0, {1,1,1}, {0,0,0}};
rm_frame_nodal_load_f32 load = {1, {-1,-2,0}};
rm_frame_member_f32 member = {0,1,200,2,3,0};
rm_frame_member_load_f32 ml = {0, {0,1,0,0,1,0}};
rm_frame_frame_f32 model = {nodes,2,&member,1,&support,1,&load,1,&ml,1};
float axial[1] = {0.0};
float work[42] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float disp[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
float react[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
size_t iterations[1] = {0};
int status = rm_frame_frame_solve_p_delta_f32(&model, 20, 0.001f, axial, 1, work, 42, disp, 6, react, 6, iterations, &detail);
if (status != 0) { fprintf(stderr, "frame_solve_p_delta_f32: %d %s\n", status, detail.reason); return 1; }
printf("frame_solve_p_delta_f32");
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)axial[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)disp[i]);
for (size_t i = 0; i < 6; i++) printf("\t%.17g", (double)react[i]);
for (size_t i = 0; i < 1; i++) printf("\t%.17g", (double)iterations[i]);
printf("\n");
}
return 0;
}
