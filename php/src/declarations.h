/* DO NOT EDIT. python3 -I tools/gen_php.py writes this file. */
/* Declarations for FFI. No preprocessor lines. */
/* Each type is listed one time. */
typedef unsigned long size_t;
typedef int int32_t;
typedef long long int64_t;
typedef unsigned int uint32_t;
typedef unsigned long long uint64_t;
typedef struct { int32_t code; uint32_t set; uint64_t expected; uint64_t found; uint64_t index; double expected_value; double found_value; char field[32]; char reason[128]; } rm_frame_error_detail;
typedef struct { size_t start; size_t end; double e; double area; } rm_frame_bar; typedef struct { size_t start; size_t end; float e; float area; } rm_frame_bar_f32;
typedef struct { size_t start; size_t end; double e; double area; double inertia; int32_t release; } rm_frame_member; typedef struct { size_t start; size_t end; float e; float area; float inertia; int32_t release; } rm_frame_member_f32;
typedef struct { size_t node; int32_t fix[3]; double spring[3]; } rm_frame_support; typedef struct { size_t node; int32_t fix[3]; float spring[3]; } rm_frame_support_f32;
typedef struct { size_t node; double force[3]; } rm_frame_nodal_load; typedef struct { size_t node; float force[3]; } rm_frame_nodal_load_f32;
typedef struct { size_t member; double fef[6]; } rm_frame_member_load; typedef struct { size_t member; float fef[6]; } rm_frame_member_load_f32;
typedef struct { const double (*nodes)[2]; size_t n_nodes; const rm_frame_bar *bars; size_t n_bars; const rm_frame_support *supports; size_t n_supports; const rm_frame_nodal_load *loads; size_t n_loads; } rm_frame_truss; typedef struct { const float (*nodes)[2]; size_t n_nodes; const rm_frame_bar_f32 *bars; size_t n_bars; const rm_frame_support_f32 *supports; size_t n_supports; const rm_frame_nodal_load_f32 *loads; size_t n_loads; } rm_frame_truss_f32;
typedef struct { const double (*nodes)[2]; size_t n_nodes; const rm_frame_member *members; size_t n_members; const rm_frame_support *supports; size_t n_supports; const rm_frame_nodal_load *loads; size_t n_loads; const rm_frame_member_load *member_loads; size_t n_member_loads; } rm_frame_frame; typedef struct { const float (*nodes)[2]; size_t n_nodes; const rm_frame_member_f32 *members; size_t n_members; const rm_frame_support_f32 *supports; size_t n_supports; const rm_frame_nodal_load_f32 *loads; size_t n_loads; const rm_frame_member_load_f32 *member_loads; size_t n_member_loads; } rm_frame_frame_f32;

int32_t rm_frame_error_kind(int32_t code);
const char *rm_frame_error_kind_name(int32_t code);
const char *rm_frame_version(void);

int32_t rm_frame_frame_local_stiffness(double e, double a, double i, double l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_stiffness_f32(float e, float a, float i, float l, float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness(double e, double a, double i, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness_f32(float e, float a, float i, const float start[2], const float end[2], float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness(double e, double a, const double start[2], const double end[2], double out[16], rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness_f32(float e, float a, const float start[2], const float end[2], float out[16], rm_frame_error_detail *detail);

int32_t rm_frame_released_local_stiffness(double e, double a, double i, double l, int32_t release, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_released_local_stiffness_f32(float e, float a, float i, float l, int32_t release, float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end(double l, const double fef[6], int32_t release, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end_f32(float l, const float fef[6], int32_t release, float out[6], rm_frame_error_detail *detail);

int32_t rm_frame_local_load(double qx, double qy, const double start[2], const double end[2], double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_local_load_f32(float qx, float qy, const float start[2], const float end[2], float out[2], rm_frame_error_detail *detail);
int32_t rm_frame_projected_load(double qy, const double start[2], const double end[2], double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_projected_load_f32(float qy, const float start[2], const float end[2], float out[2], rm_frame_error_detail *detail);

int32_t rm_frame_fef_uniform(double w, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_uniform_f32(float w, float l, float out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform(double w, double a, double b, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform_f32(float w, float a, float b, float l, float out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_point(double p, double a, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_point_f32(float p, float a, float l, float out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple(double m, double a, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple_f32(float m, float a, float l, float out[6], rm_frame_error_detail *detail);

int32_t rm_frame_fef_linear(double w1, double w2, double a, double b, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_linear_f32(float w1, float w2, float a, float b, float l, float out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform(double n, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform_f32(float n, float l, float out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point(double p, double a, double l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point_f32(float p, float a, float l, float out[6], rm_frame_error_detail *detail);

int32_t rm_frame_fef_thermal(double e, double a, double i, double alpha, double dt, double dt_grad, double depth, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_thermal_f32(float e, float a, float i, float alpha, float dt, float dt_grad, float depth, float out[6], rm_frame_error_detail *detail);

int32_t rm_frame_section_forces(const double q[6], double w, double n, double l, double x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_f32(const float q[6], float w, float n, float l, float x, float out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection(const double d[6], double e, double i, double w, double l, double x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_f32(const float d[6], float e, float i, float w, float l, float x, float out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point(const double q[6], double p, double a, double l, double x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point_f32(const float q[6], float p, float a, float l, float x, float out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear(const double q[6], double w1, double w2, double a, double b, double l, double x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear_f32(const float q[6], float w1, float w2, float a, float b, float l, float x, float out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple(const double q[6], double m, double a, double l, double x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple_f32(const float q[6], float m, float a, float l, float x, float out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point(const double d[6], double e, double i, double p, double a, double l, double x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point_f32(const float d[6], float e, float i, float p, float a, float l, float x, float out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple(const double d[6], double e, double i, double m, double a, double l, double x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple_f32(const float d[6], float e, float i, float m, float a, float l, float x, float out[2], rm_frame_error_detail *detail);

int32_t rm_frame_section_deflection_linear(const double d[6], double e, double i, const double load[4], double l, double x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_linear_f32(const float d[6], float e, float i, const float load[4], float l, float x, float out[2], rm_frame_error_detail *detail);

int32_t rm_frame_ldlt_solve(double *a, size_t a_len, double *b, size_t n, rm_frame_error_detail *detail);
int32_t rm_frame_ldlt_solve_f32(float *a, size_t a_len, float *b, size_t n, rm_frame_error_detail *detail);

int32_t rm_frame_frame3d_rotation(const double start[3], const double end[3], const double up[3], double out[9], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness(double e, double g, double area, double iy, double iz, double j, double l, double out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_global_stiffness(double e, double g, double area, double iy, double iz, double j, const double start[3], const double end[3], const double up[3], double out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af(double first_order, double p, double p_cr, double *out, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_combine(const double *cases, const double *factors, size_t count, size_t len, double *out, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_rotation_f32(const float start[3], const float end[3], const float up[3], float out[9], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness_f32(float e, float g, float area, float iy, float iz, float j, float l, float out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_global_stiffness_f32(float e, float g, float area, float iy, float iz, float j, const float start[3], const float end[3], const float up[3], float out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af_f32(float first_order, float p, float p_cr, float *out, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_combine_f32(const float *cases, const float *factors, size_t count, size_t len, float *out, rm_frame_error_detail *detail);

int32_t rm_frame_inclined_rotation(double cos, double sin, double out[9], rm_frame_error_detail *detail);
int32_t rm_frame_inclined_restrain(double *k, size_t k_len, double *f, size_t n, size_t node, double cos, double sin, rm_frame_error_detail *detail);
int32_t rm_frame_inclined_restore(double *v, size_t n, size_t node, double cos, double sin, rm_frame_error_detail *detail);
int32_t rm_frame_half_bandwidth(const double *a, size_t a_len, size_t n, size_t *out, rm_frame_error_detail *detail);
int32_t rm_frame_band_from_dense(const double *a, size_t a_len, size_t n, size_t bw, double *band, size_t band_len, rm_frame_error_detail *detail);
int32_t rm_frame_band_ldlt_solve(double *band, size_t band_len, size_t bw, double *b, size_t n, rm_frame_error_detail *detail);
int32_t rm_frame_inclined_rotation_f32(float cos, float sin, float out[9], rm_frame_error_detail *detail);
int32_t rm_frame_inclined_restrain_f32(float *k, size_t k_len, float *f, size_t n, size_t node, float cos, float sin, rm_frame_error_detail *detail);
int32_t rm_frame_inclined_restore_f32(float *v, size_t n, size_t node, float cos, float sin, rm_frame_error_detail *detail);
int32_t rm_frame_half_bandwidth_f32(const float *a, size_t a_len, size_t n, size_t *out, rm_frame_error_detail *detail);
int32_t rm_frame_band_from_dense_f32(const float *a, size_t a_len, size_t n, size_t bw, float *band, size_t band_len, rm_frame_error_detail *detail);
int32_t rm_frame_band_ldlt_solve_f32(float *band, size_t band_len, size_t bw, float *b, size_t n, rm_frame_error_detail *detail);

int32_t rm_frame_work_len(size_t n, size_t *out, rm_frame_error_detail *detail);

int32_t rm_frame_frame_local_geometric_stiffness(double n, double l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_geometric_stiffness_f32(float n, float l, float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness(double n, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness_f32(float n, const float start[2], const float end[2], float out[36], rm_frame_error_detail *detail);

int32_t rm_frame_timoshenko_local_stiffness(double e, double g, double a, double a_shear, double i, double l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_local_stiffness_f32(float e, float g, float a, float a_shear, float i, float l, float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness(double e, double g, double a, double a_shear, double i, const double start[2], const double end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness_f32(float e, float g, float a, float a_shear, float i, const float start[2], const float end[2], float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness(double e, double a, double i, double l, double k1, double k2, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness_f32(float e, float a, float i, float l, float k1, float k2, float out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end(double e, double i, double l, double k1, double k2, const double fef[6], double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end_f32(float e, float i, float l, float k1, float k2, const float fef[6], float out[6], rm_frame_error_detail *detail);

int32_t rm_frame_check_slices(size_t n, size_t work, size_t disp, size_t react, size_t *out, rm_frame_error_detail *detail);
int32_t rm_frame_check_slices_f32(size_t n, size_t work, size_t disp, size_t react, size_t *out, rm_frame_error_detail *detail);

int32_t rm_frame_truss_check(const rm_frame_truss *model, rm_frame_error_detail *detail);
int32_t rm_frame_frame_check(const rm_frame_frame *model, rm_frame_error_detail *detail);
int32_t rm_frame_truss_solve(const rm_frame_truss *model, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_bar_forces(const rm_frame_truss *model, const double *disp, size_t disp_len, double *out, size_t out_len, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve(const rm_frame_frame *model, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_member_end_forces(const rm_frame_frame *model, const double *disp, size_t disp_len, double (*out)[6], size_t out_len, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve_with_axial(const rm_frame_frame *model, const double *axial, size_t axial_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve_prescribed(const rm_frame_frame *model, const double *prescribed, size_t prescribed_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_truss_solve_imposed(const rm_frame_truss *model, const double *strain, size_t strain_len, const double *prescribed, size_t prescribed_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_bar_forces_imposed(const rm_frame_truss *model, const double *strain, size_t strain_len, const double *disp, size_t disp_len, double *out, size_t out_len, rm_frame_error_detail *detail);
int32_t rm_frame_truss_check_f32(const rm_frame_truss_f32 *model, rm_frame_error_detail *detail);
int32_t rm_frame_frame_check_f32(const rm_frame_frame_f32 *model, rm_frame_error_detail *detail);
int32_t rm_frame_truss_solve_f32(const rm_frame_truss_f32 *model, float *work, size_t work_len, float *disp, size_t disp_len, float *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_bar_forces_f32(const rm_frame_truss_f32 *model, const float *disp, size_t disp_len, float *out, size_t out_len, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve_f32(const rm_frame_frame_f32 *model, float *work, size_t work_len, float *disp, size_t disp_len, float *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_member_end_forces_f32(const rm_frame_frame_f32 *model, const float *disp, size_t disp_len, float (*out)[6], size_t out_len, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve_with_axial_f32(const rm_frame_frame_f32 *model, const float *axial, size_t axial_len, float *work, size_t work_len, float *disp, size_t disp_len, float *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve_prescribed_f32(const rm_frame_frame_f32 *model, const float *prescribed, size_t prescribed_len, float *work, size_t work_len, float *disp, size_t disp_len, float *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_truss_solve_imposed_f32(const rm_frame_truss_f32 *model, const float *strain, size_t strain_len, const float *prescribed, size_t prescribed_len, float *work, size_t work_len, float *disp, size_t disp_len, float *react, size_t react_len, rm_frame_error_detail *detail);
int32_t rm_frame_bar_forces_imposed_f32(const rm_frame_truss_f32 *model, const float *strain, size_t strain_len, const float *disp, size_t disp_len, float *out, size_t out_len, rm_frame_error_detail *detail);

int32_t rm_frame_frame_solve_p_delta(const rm_frame_frame *model, size_t max_iter, double tol, double *axial, size_t axial_len, double *work, size_t work_len, double *disp, size_t disp_len, double *react, size_t react_len, size_t *iterations, rm_frame_error_detail *detail);
int32_t rm_frame_frame_solve_p_delta_f32(const rm_frame_frame_f32 *model, size_t max_iter, float tol, float *axial, size_t axial_len, float *work, size_t work_len, float *disp, size_t disp_len, float *react, size_t react_len, size_t *iterations, rm_frame_error_detail *detail);

typedef struct { int64_t num; int64_t den; } rm_ratio;
int32_t rm_frame_section_forces_ratio(const rm_ratio q[6], rm_ratio w, rm_ratio n, rm_ratio l, rm_ratio x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_i64(const int64_t q[6], int64_t w, int64_t n, int64_t l, int64_t x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_ratio(const rm_ratio d[6], rm_ratio e, rm_ratio i, rm_ratio w, rm_ratio l, rm_ratio x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_i64(const int64_t d[6], int64_t e, int64_t i, int64_t w, int64_t l, int64_t x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point_ratio(const rm_ratio q[6], rm_ratio p, rm_ratio a, rm_ratio l, rm_ratio x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point_i64(const int64_t q[6], int64_t p, int64_t a, int64_t l, int64_t x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear_ratio(const rm_ratio q[6], rm_ratio w1, rm_ratio w2, rm_ratio a, rm_ratio b, rm_ratio l, rm_ratio x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear_i64(const int64_t q[6], int64_t w1, int64_t w2, int64_t a, int64_t b, int64_t l, int64_t x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple_ratio(const rm_ratio q[6], rm_ratio m, rm_ratio a, rm_ratio l, rm_ratio x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple_i64(const int64_t q[6], int64_t m, int64_t a, int64_t l, int64_t x, double out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point_ratio(const rm_ratio d[6], rm_ratio e, rm_ratio i, rm_ratio p, rm_ratio a, rm_ratio l, rm_ratio x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point_i64(const int64_t d[6], int64_t e, int64_t i, int64_t p, int64_t a, int64_t l, int64_t x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple_ratio(const rm_ratio d[6], rm_ratio e, rm_ratio i, rm_ratio m, rm_ratio a, rm_ratio l, rm_ratio x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple_i64(const int64_t d[6], int64_t e, int64_t i, int64_t m, int64_t a, int64_t l, int64_t x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_linear_ratio(const rm_ratio d[6], rm_ratio e, rm_ratio i, const rm_ratio load[4], rm_ratio l, rm_ratio x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_linear_i64(const int64_t d[6], int64_t e, int64_t i, const int64_t load[4], int64_t l, int64_t x, double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_stiffness_ratio(rm_ratio e, rm_ratio a, rm_ratio i, rm_ratio l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_stiffness_i64(int64_t e, int64_t a, int64_t i, int64_t l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness_ratio(rm_ratio e, rm_ratio a, rm_ratio i, const rm_ratio start[2], const rm_ratio end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness_i64(int64_t e, int64_t a, int64_t i, const int64_t start[2], const int64_t end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness_ratio(rm_ratio e, rm_ratio a, const rm_ratio start[2], const rm_ratio end[2], double out[16], rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness_i64(int64_t e, int64_t a, const int64_t start[2], const int64_t end[2], double out[16], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_geometric_stiffness_ratio(rm_ratio n, rm_ratio l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_geometric_stiffness_i64(int64_t n, int64_t l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness_ratio(rm_ratio n, const rm_ratio start[2], const rm_ratio end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness_i64(int64_t n, const int64_t start[2], const int64_t end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_fef_uniform_ratio(rm_ratio w, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_uniform_i64(int64_t w, int64_t l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform_ratio(rm_ratio w, rm_ratio a, rm_ratio b, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform_i64(int64_t w, int64_t a, int64_t b, int64_t l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_point_ratio(rm_ratio p, rm_ratio a, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_point_i64(int64_t p, int64_t a, int64_t l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple_ratio(rm_ratio m, rm_ratio a, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple_i64(int64_t m, int64_t a, int64_t l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness_ratio(rm_ratio e, rm_ratio g, rm_ratio area, rm_ratio iy, rm_ratio iz, rm_ratio j, rm_ratio l, double out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness_i64(int64_t e, int64_t g, int64_t area, int64_t iy, int64_t iz, int64_t j, int64_t l, double out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af_ratio(rm_ratio first_order, rm_ratio p, rm_ratio p_cr, rm_ratio *out, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af_i64(int64_t first_order, int64_t p, int64_t p_cr, rm_ratio *out, rm_frame_error_detail *detail);
int32_t rm_frame_inclined_rotation_ratio(rm_ratio cos, rm_ratio sin, double out[9], rm_frame_error_detail *detail);
int32_t rm_frame_inclined_rotation_i64(int64_t cos, int64_t sin, double out[9], rm_frame_error_detail *detail);
int32_t rm_frame_local_load_ratio(rm_ratio qx, rm_ratio qy, const rm_ratio start[2], const rm_ratio end[2], double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_local_load_i64(int64_t qx, int64_t qy, const int64_t start[2], const int64_t end[2], double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_projected_load_ratio(rm_ratio qy, const rm_ratio start[2], const rm_ratio end[2], double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_projected_load_i64(int64_t qy, const int64_t start[2], const int64_t end[2], double out[2], rm_frame_error_detail *detail);
int32_t rm_frame_released_local_stiffness_ratio(rm_ratio e, rm_ratio a, rm_ratio i, rm_ratio l, int32_t release, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_released_local_stiffness_i64(int64_t e, int64_t a, int64_t i, int64_t l, int32_t release, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_local_stiffness_ratio(rm_ratio e, rm_ratio g, rm_ratio a, rm_ratio a_shear, rm_ratio i, rm_ratio l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_local_stiffness_i64(int64_t e, int64_t g, int64_t a, int64_t a_shear, int64_t i, int64_t l, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness_ratio(rm_ratio e, rm_ratio g, rm_ratio a, rm_ratio a_shear, rm_ratio i, const rm_ratio start[2], const rm_ratio end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness_i64(int64_t e, int64_t g, int64_t a, int64_t a_shear, int64_t i, const int64_t start[2], const int64_t end[2], double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end_ratio(rm_ratio l, const rm_ratio fef[6], int32_t release, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end_i64(int64_t l, const int64_t fef[6], int32_t release, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness_ratio(rm_ratio e, rm_ratio a, rm_ratio i, rm_ratio l, rm_ratio k1, rm_ratio k2, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness_i64(int64_t e, int64_t a, int64_t i, int64_t l, int64_t k1, int64_t k2, double out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end_ratio(rm_ratio e, rm_ratio i, rm_ratio l, rm_ratio k1, rm_ratio k2, const rm_ratio fef[6], double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end_i64(int64_t e, int64_t i, int64_t l, int64_t k1, int64_t k2, const int64_t fef[6], double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_thermal_ratio(rm_ratio e, rm_ratio a, rm_ratio i, rm_ratio alpha, rm_ratio dt, rm_ratio dt_grad, rm_ratio depth, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_thermal_i64(int64_t e, int64_t a, int64_t i, int64_t alpha, int64_t dt, int64_t dt_grad, int64_t depth, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_linear_ratio(rm_ratio w1, rm_ratio w2, rm_ratio a, rm_ratio b, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_linear_i64(int64_t w1, int64_t w2, int64_t a, int64_t b, int64_t l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform_ratio(rm_ratio n, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform_i64(int64_t n, int64_t l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point_ratio(rm_ratio p, rm_ratio a, rm_ratio l, double out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point_i64(int64_t p, int64_t a, int64_t l, double out[6], rm_frame_error_detail *detail);
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;



typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;







const char *rm_frame_note_text(int32_t note);

int32_t rm_frame_frame_local_stiffness_u(rm_measured e, rm_measured a, rm_measured i, rm_measured l, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 a, rm_measured_f32 i, rm_measured_f32 l, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_frame_local_geometric_stiffness_u(rm_measured n, rm_measured l, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_geometric_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_geometric_stiffness_f32_u(rm_measured_f32 n, rm_measured_f32 l, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_local_geometric_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_released_local_stiffness_u(rm_measured e, rm_measured a, rm_measured i, rm_measured l, int32_t release, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_released_local_stiffness_propagate(const double *value, const double *std_dev, const double *corr, int32_t release, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_released_local_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 a, rm_measured_f32 i, rm_measured_f32 l, int32_t release, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_released_local_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, int32_t release, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_timoshenko_local_stiffness_u(rm_measured e, rm_measured g, rm_measured a, rm_measured a_shear, rm_measured i, rm_measured l, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_local_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_local_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 a, rm_measured_f32 a_shear, rm_measured_f32 i, rm_measured_f32 l, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_local_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_spring_local_stiffness_u(rm_measured e, rm_measured a, rm_measured i, rm_measured l, rm_measured k1, rm_measured k2, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 a, rm_measured_f32 i, rm_measured_f32 l, rm_measured_f32 k1, rm_measured_f32 k2, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_spring_local_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_inclined_rotation_u(rm_measured cos, rm_measured sin, rm_measured_out out[9], rm_frame_error_detail *detail);
int32_t rm_frame_inclined_rotation_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_inclined_rotation_f32_u(rm_measured_f32 cos, rm_measured_f32 sin, rm_measured_out_f32 out[9], rm_frame_error_detail *detail);
int32_t rm_frame_inclined_rotation_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_uniform_u(rm_measured w, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_uniform_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_uniform_f32_u(rm_measured_f32 w, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_uniform_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_partial_uniform_u(rm_measured w, rm_measured a, rm_measured b, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform_f32_u(rm_measured_f32 w, rm_measured_f32 a, rm_measured_f32 b, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_partial_uniform_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_point_u(rm_measured p, rm_measured a, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_point_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_point_f32_u(rm_measured_f32 p, rm_measured_f32 a, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_point_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_couple_u(rm_measured m, rm_measured a, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple_f32_u(rm_measured_f32 m, rm_measured_f32 a, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_couple_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_linear_u(rm_measured w1, rm_measured w2, rm_measured a, rm_measured b, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_linear_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_linear_f32_u(rm_measured_f32 w1, rm_measured_f32 w2, rm_measured_f32 a, rm_measured_f32 b, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_linear_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_axial_uniform_u(rm_measured n, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform_f32_u(rm_measured_f32 n, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_uniform_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_axial_point_u(rm_measured p, rm_measured a, rm_measured l, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point_f32_u(rm_measured_f32 p, rm_measured_f32 a, rm_measured_f32 l, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_axial_point_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_fef_thermal_u(rm_measured e, rm_measured a, rm_measured i, rm_measured alpha, rm_measured dt, rm_measured dt_grad, rm_measured depth, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_thermal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_fef_thermal_f32_u(rm_measured_f32 e, rm_measured_f32 a, rm_measured_f32 i, rm_measured_f32 alpha, rm_measured_f32 dt, rm_measured_f32 dt_grad, rm_measured_f32 depth, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_fef_thermal_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_frame3d_local_stiffness_u(rm_measured e, rm_measured g, rm_measured area, rm_measured iy, rm_measured iz, rm_measured j, rm_measured l, rm_measured_out out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 area, rm_measured_f32 iy, rm_measured_f32 iz, rm_measured_f32 j, rm_measured_f32 l, rm_measured_out_f32 out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_local_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_frame3d_amplify_p_delta_af_u(rm_measured first_order, rm_measured p, rm_measured p_cr, rm_measured_out *out, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af_f32_u(rm_measured_f32 first_order, rm_measured_f32 p, rm_measured_f32 p_cr, rm_measured_out_f32 *out, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_amplify_p_delta_af_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_frame_global_stiffness_u(rm_measured e, rm_measured a, rm_measured i, rm_measured s0, rm_measured s1, rm_measured t0, rm_measured t1, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 a, rm_measured_f32 i, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_truss_global_stiffness_u(rm_measured e, rm_measured a, rm_measured s0, rm_measured s1, rm_measured t0, rm_measured t1, rm_measured_out out[16], rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 a, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_out_f32 out[16], rm_frame_error_detail *detail);
int32_t rm_frame_truss_global_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_frame_global_geometric_stiffness_u(rm_measured n, rm_measured s0, rm_measured s1, rm_measured t0, rm_measured t1, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness_f32_u(rm_measured_f32 n, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_frame_global_geometric_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_frame3d_global_stiffness_u(rm_measured e, rm_measured g, rm_measured area, rm_measured iy, rm_measured iz, rm_measured j, rm_measured s0, rm_measured s1, rm_measured s2, rm_measured t0, rm_measured t1, rm_measured t2, rm_measured u0, rm_measured u1, rm_measured u2, rm_measured_out out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_global_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_global_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 area, rm_measured_f32 iy, rm_measured_f32 iz, rm_measured_f32 j, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 s2, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_f32 t2, rm_measured_f32 u0, rm_measured_f32 u1, rm_measured_f32 u2, rm_measured_out_f32 out[144], rm_frame_error_detail *detail);
int32_t rm_frame_frame3d_global_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_local_load_u(rm_measured qx, rm_measured qy, rm_measured s0, rm_measured s1, rm_measured t0, rm_measured t1, rm_measured_out out[2], rm_frame_error_detail *detail);
int32_t rm_frame_local_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_local_load_f32_u(rm_measured_f32 qx, rm_measured_f32 qy, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_out_f32 out[2], rm_frame_error_detail *detail);
int32_t rm_frame_local_load_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_projected_load_u(rm_measured qy, rm_measured s0, rm_measured s1, rm_measured t0, rm_measured t1, rm_measured_out out[2], rm_frame_error_detail *detail);
int32_t rm_frame_projected_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_projected_load_f32_u(rm_measured_f32 qy, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_out_f32 out[2], rm_frame_error_detail *detail);
int32_t rm_frame_projected_load_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_timoshenko_global_stiffness_u(rm_measured e, rm_measured g, rm_measured a, rm_measured a_shear, rm_measured i, rm_measured s0, rm_measured s1, rm_measured t0, rm_measured t1, rm_measured_out out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 a, rm_measured_f32 a_shear, rm_measured_f32 i, rm_measured_f32 s0, rm_measured_f32 s1, rm_measured_f32 t0, rm_measured_f32 t1, rm_measured_out_f32 out[36], rm_frame_error_detail *detail);
int32_t rm_frame_timoshenko_global_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_released_fixed_end_u(rm_measured l, rm_measured f0, rm_measured f1, rm_measured f2, rm_measured f3, rm_measured f4, rm_measured f5, int32_t release, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end_propagate(const double *value, const double *std_dev, const double *corr, int32_t release, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end_f32_u(rm_measured_f32 l, rm_measured_f32 f0, rm_measured_f32 f1, rm_measured_f32 f2, rm_measured_f32 f3, rm_measured_f32 f4, rm_measured_f32 f5, int32_t release, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_released_fixed_end_f32_propagate(const float *value, const float *std_dev, const float *corr, int32_t release, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_spring_fixed_end_u(rm_measured e, rm_measured i, rm_measured l, rm_measured k1, rm_measured k2, rm_measured f0, rm_measured f1, rm_measured f2, rm_measured f3, rm_measured f4, rm_measured f5, rm_measured_out out[6], rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end_f32_u(rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 l, rm_measured_f32 k1, rm_measured_f32 k2, rm_measured_f32 f0, rm_measured_f32 f1, rm_measured_f32 f2, rm_measured_f32 f3, rm_measured_f32 f4, rm_measured_f32 f5, rm_measured_out_f32 out[6], rm_frame_error_detail *detail);
int32_t rm_frame_spring_fixed_end_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_forces_u(rm_measured q0, rm_measured q1, rm_measured q2, rm_measured q3, rm_measured q4, rm_measured q5, rm_measured w, rm_measured n, rm_measured l, rm_measured x, rm_measured_out out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_f32_u(rm_measured_f32 q0, rm_measured_f32 q1, rm_measured_f32 q2, rm_measured_f32 q3, rm_measured_f32 q4, rm_measured_f32 q5, rm_measured_f32 w, rm_measured_f32 n, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_deflection_u(rm_measured d0, rm_measured d1, rm_measured d2, rm_measured d3, rm_measured d4, rm_measured d5, rm_measured e, rm_measured i, rm_measured w, rm_measured l, rm_measured x, rm_measured_out out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_f32_u(rm_measured_f32 d0, rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 d3, rm_measured_f32 d4, rm_measured_f32 d5, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 w, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_forces_point_u(rm_measured q0, rm_measured q1, rm_measured q2, rm_measured q3, rm_measured q4, rm_measured q5, rm_measured p, rm_measured a, rm_measured l, rm_measured x, rm_measured_out out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point_f32_u(rm_measured_f32 q0, rm_measured_f32 q1, rm_measured_f32 q2, rm_measured_f32 q3, rm_measured_f32 q4, rm_measured_f32 q5, rm_measured_f32 p, rm_measured_f32 a, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_point_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_forces_couple_u(rm_measured q0, rm_measured q1, rm_measured q2, rm_measured q3, rm_measured q4, rm_measured q5, rm_measured m, rm_measured a, rm_measured l, rm_measured x, rm_measured_out out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple_f32_u(rm_measured_f32 q0, rm_measured_f32 q1, rm_measured_f32 q2, rm_measured_f32 q3, rm_measured_f32 q4, rm_measured_f32 q5, rm_measured_f32 m, rm_measured_f32 a, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_couple_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_forces_linear_u(rm_measured q0, rm_measured q1, rm_measured q2, rm_measured q3, rm_measured q4, rm_measured q5, rm_measured w1, rm_measured w2, rm_measured a, rm_measured b, rm_measured l, rm_measured x, rm_measured_out out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear_f32_u(rm_measured_f32 q0, rm_measured_f32 q1, rm_measured_f32 q2, rm_measured_f32 q3, rm_measured_f32 q4, rm_measured_f32 q5, rm_measured_f32 w1, rm_measured_f32 w2, rm_measured_f32 a, rm_measured_f32 b, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[3], rm_frame_error_detail *detail);
int32_t rm_frame_section_forces_linear_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_deflection_point_u(rm_measured d0, rm_measured d1, rm_measured d2, rm_measured d3, rm_measured d4, rm_measured d5, rm_measured e, rm_measured i, rm_measured p, rm_measured a, rm_measured l, rm_measured x, rm_measured_out out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point_f32_u(rm_measured_f32 d0, rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 d3, rm_measured_f32 d4, rm_measured_f32 d5, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 p, rm_measured_f32 a, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_point_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_deflection_couple_u(rm_measured d0, rm_measured d1, rm_measured d2, rm_measured d3, rm_measured d4, rm_measured d5, rm_measured e, rm_measured i, rm_measured m, rm_measured a, rm_measured l, rm_measured x, rm_measured_out out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple_f32_u(rm_measured_f32 d0, rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 d3, rm_measured_f32 d4, rm_measured_f32 d5, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 m, rm_measured_f32 a, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_couple_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);

int32_t rm_frame_section_deflection_linear_u(rm_measured d0, rm_measured d1, rm_measured d2, rm_measured d3, rm_measured d4, rm_measured d5, rm_measured e, rm_measured i, rm_measured w1, rm_measured w2, rm_measured a, rm_measured b, rm_measured l, rm_measured x, rm_measured_out out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_linear_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_linear_f32_u(rm_measured_f32 d0, rm_measured_f32 d1, rm_measured_f32 d2, rm_measured_f32 d3, rm_measured_f32 d4, rm_measured_f32 d5, rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 w1, rm_measured_f32 w2, rm_measured_f32 a, rm_measured_f32 b, rm_measured_f32 l, rm_measured_f32 x, rm_measured_out_f32 out[2], rm_frame_error_detail *detail);
int32_t rm_frame_section_deflection_linear_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_frame_error_detail *detail);
