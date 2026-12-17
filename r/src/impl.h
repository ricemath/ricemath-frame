/* Template: included twice by rmf.c, once for double (SUF empty) and once for float (SUF _f32).
 * Input is one flat vector of doubles in the layout of the fixture records. */
#define CAT2(a, b) a##b
#define CAT(a, b) CAT2(a, b)
#define F(name) CAT(rm_frame_##name, SUF)
#define TY(name) CAT(name, SUF)
#define DISP CAT(dispatch, SUF)

#define FIX(idx, len, outn, call) \
  case idx: \
    if (n != (len)) return RMF_BAD_LENGTH; \
    *nout = (outn); \
    return call;

static int DISP(int fn, const double *raw, size_t n, double *res, size_t *nout, rm_frame_error_detail *d) {
  T *a = (T *)R_alloc(n + 1, sizeof(T));
  T o[144];
  size_t i;
  int r;
  for (i = 0; i < n; i++) a[i] = (T)raw[i];
  switch (fn) {
    FIX(0, 4, 36, F(frame_local_stiffness)(a[0], a[1], a[2], a[3], o, d))
    FIX(1, 7, 36, F(frame_global_stiffness)(a[0], a[1], a[2], a + 3, a + 5, o, d))
    FIX(2, 6, 16, F(truss_global_stiffness)(a[0], a[1], a + 2, a + 4, o, d))
    FIX(3, 5, 36, F(released_local_stiffness)(a[0], a[1], a[2], a[3], (int32_t)a[4], o, d))
    FIX(4, 8, 6, F(released_fixed_end)(a[0], a + 1, (int32_t)a[7], o, d))
    FIX(5, 6, 2, F(local_load)(a[0], a[1], a + 2, a + 4, o, d))
    FIX(6, 5, 2, F(projected_load)(a[0], a + 1, a + 3, o, d))
    FIX(7, 2, 6, F(fef_uniform)(a[0], a[1], o, d))
    FIX(8, 4, 6, F(fef_partial_uniform)(a[0], a[1], a[2], a[3], o, d))
    FIX(9, 3, 6, F(fef_point)(a[0], a[1], a[2], o, d))
    FIX(10, 3, 6, F(fef_couple)(a[0], a[1], a[2], o, d))
    FIX(11, 5, 6, F(fef_linear)(a[0], a[1], a[2], a[3], a[4], o, d))
    FIX(12, 2, 6, F(fef_axial_uniform)(a[0], a[1], o, d))
    FIX(13, 3, 6, F(fef_axial_point)(a[0], a[1], a[2], o, d))
    FIX(14, 7, 6, F(fef_thermal)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], o, d))
    FIX(15, 10, 3, F(section_forces)(a, a[6], a[7], a[8], a[9], o, d))
    FIX(16, 11, 2, F(section_deflection)(a, a[6], a[7], a[8], a[9], a[10], o, d))
    FIX(25, 10, 3, F(section_forces_point)(a, a[6], a[7], a[8], a[9], o, d))
    FIX(26, 13, 3, F(section_forces_linear)(a, a[6], a[7], a[8], a[9], a[10], a[11], a[12], o, d))
    FIX(27, 10, 3, F(section_forces_couple)(a, a[6], a[7], a[8], a[9], o, d))
    FIX(28, 12, 2, F(section_deflection_point)(a, a[6], a[7], a[8], a[9], a[10], a[11], o, d))
    FIX(29, 12, 2, F(section_deflection_couple)(a, a[6], a[7], a[8], a[9], a[10], a[11], o, d))
    FIX(30, 13, 2, F(section_deflection_linear)(a, a[6], a[7], a + 8, a[12], a[13 - 1], o, d))
    FIX(31, 2, 36, F(frame_local_geometric_stiffness)(a[0], a[1], o, d))
    FIX(32, 5, 36, F(frame_global_geometric_stiffness)(a[0], a + 1, a + 3, o, d))
    FIX(37, 6, 36, F(timoshenko_local_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], o, d))
    FIX(38, 9, 36, F(timoshenko_global_stiffness)(a[0], a[1], a[2], a[3], a[4], a + 5, a + 7, o, d))
    FIX(39, 6, 36, F(spring_local_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], o, d))
    FIX(40, 11, 6, F(spring_fixed_end)(a[0], a[1], a[2], a[3], a[4], a + 5, o, d))
    FIX(43, 9, 9, F(frame3d_rotation)(a, a + 3, a + 6, o, d))
    FIX(44, 7, 144, F(frame3d_local_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], o, d))
    FIX(45, 15, 144, F(frame3d_global_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], a + 6, a + 9, a + 12, o, d))
    FIX(46, 3, 1, F(frame3d_amplify_p_delta_af)(a[0], a[1], a[2], o, d))
    FIX(47, 2, 9, F(inclined_rotation)(a[0], a[1], o, d))
    default: break;
  }
  (void)r;
  return RMF_UNKNOWN;
}
