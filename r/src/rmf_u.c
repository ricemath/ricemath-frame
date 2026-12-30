/* .Call wrapper over the _propagate functions of the C library (numbers with an uncertainty).
 * rmf_propagate(name, value, std_dev, corr, release, single) gives list(status, value, std_dev,
 * note, grad, field, reason, text). A negative status is a wrapper error: -1 wrong length,
 * -3 unknown function. corr is NULL (identity) or a matrix of n x n values by row. */
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include "ricemath_frame.h"
#include "ricemath_frame_uncertain.h"

typedef int32_t (*rmf_fn_d)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_frame_error_detail *);
typedef int32_t (*rmf_fn_dr)(const double *, const double *, const double *, int32_t, double *, double *, int32_t *, double *, rm_frame_error_detail *);
typedef int32_t (*rmf_fn_f)(const float *, const float *, const float *, float *, float *, int32_t *, float *, rm_frame_error_detail *);
typedef int32_t (*rmf_fn_fr)(const float *, const float *, const float *, int32_t, float *, float *, int32_t *, float *, rm_frame_error_detail *);

/* name, inputs, outputs, release (0 or 1) */
#define RMF_U_LIST(X) \
  X(frame_local_stiffness, 4, 36, 0) \
  X(frame_local_geometric_stiffness, 2, 36, 0) \
  X(released_local_stiffness, 4, 36, 1) \
  X(timoshenko_local_stiffness, 6, 36, 0) \
  X(spring_local_stiffness, 6, 36, 0) \
  X(inclined_rotation, 2, 9, 0) \
  X(fef_uniform, 2, 6, 0) \
  X(fef_partial_uniform, 4, 6, 0) \
  X(fef_point, 3, 6, 0) \
  X(fef_couple, 3, 6, 0) \
  X(fef_linear, 5, 6, 0) \
  X(fef_axial_uniform, 2, 6, 0) \
  X(fef_axial_point, 3, 6, 0) \
  X(fef_thermal, 7, 6, 0) \
  X(frame3d_local_stiffness, 7, 144, 0) \
  X(frame3d_amplify_p_delta_af, 3, 1, 0)

typedef struct {
  const char *name;
  size_t nin, nout;
  int release;
  void *fd, *ff;
} rmf_u_entry;

#define RMF_U_ROW(n, i, o, r) {#n, i, o, r, (void *)&rm_frame_##n##_propagate, (void *)&rm_frame_##n##_f32_propagate},
static const rmf_u_entry rmf_u_table[] = {RMF_U_LIST(RMF_U_ROW){NULL, 0, 0, 0, NULL, NULL}};

#define RMF_U_MAX_OUT 144
#define RMF_U_MAX_IN 7

static int rmf_u_run(const rmf_u_entry *e, int single, const double *v, const double *s, const double *c, int rel, double *ov, double *os, int32_t *on, double *og, rm_frame_error_detail *d) {
  size_t n = e->nin, m = e->nout, k;
  if (!single) {
    return e->release ? ((rmf_fn_dr)e->fd)(v, s, c, rel, ov, os, on, og, d) : ((rmf_fn_d)e->fd)(v, s, c, ov, os, on, og, d);
  } else {
    float fv[RMF_U_MAX_IN], fs[RMF_U_MAX_IN], fc[RMF_U_MAX_IN * RMF_U_MAX_IN], fov[RMF_U_MAX_OUT], fos[RMF_U_MAX_OUT], fog[RMF_U_MAX_OUT * RMF_U_MAX_IN];
    int st;
    for (k = 0; k < n; k++) {
      fv[k] = (float)v[k];
      fs[k] = (float)s[k];
    }
    if (c != NULL) {
      for (k = 0; k < n * n; k++) fc[k] = (float)c[k];
    }
    st = e->release ? ((rmf_fn_fr)e->ff)(fv, fs, c ? fc : NULL, rel, fov, fos, on, fog, d) : ((rmf_fn_f)e->ff)(fv, fs, c ? fc : NULL, fov, fos, on, fog, d);
    for (k = 0; k < m; k++) {
      ov[k] = (double)fov[k];
      os[k] = (double)fos[k];
    }
    for (k = 0; k < m * n; k++) og[k] = (double)fog[k];
    return st;
  }
}

static SEXP rmf_u_vec(const double *p, size_t n) {
  SEXP x = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
  size_t i;
  for (i = 0; i < n; i++) REAL(x)[i] = p[i];
  UNPROTECT(1);
  return x;
}

SEXP rmf_propagate(SEXP name, SEXP value, SEXP std_dev, SEXP corr, SEXP release, SEXP single) {
  const rmf_u_entry *e;
  rm_frame_error_detail d;
  double ov[RMF_U_MAX_OUT], os[RMF_U_MAX_OUT], og[RMF_U_MAX_OUT * RMF_U_MAX_IN];
  int32_t on[RMF_U_MAX_OUT];
  SEXP ans, names, note;
  int status, rel;
  size_t i;
  const char *labels[] = {"status", "value", "std_dev", "note", "grad", "field", "reason", "text"};
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(value) != REALSXP || TYPEOF(std_dev) != REALSXP || TYPEOF(single) != LGLSXP || XLENGTH(single) != 1 || (corr != R_NilValue && TYPEOF(corr) != REALSXP) || TYPEOF(release) != INTSXP || XLENGTH(release) != 1) {
    error("rmf_propagate: bad argument types");
  }
  memset(&d, 0, sizeof d);
  memset(on, 0, sizeof on);
  for (e = rmf_u_table; e->name != NULL; e++) {
    if (strcmp(e->name, CHAR(STRING_ELT(name, 0))) == 0) break;
  }
  ans = PROTECT(allocVector(VECSXP, 8));
  names = PROTECT(allocVector(STRSXP, 8));
  for (i = 0; i < 8; i++) SET_STRING_ELT(names, (R_xlen_t)i, mkChar(labels[i]));
  setAttrib(ans, R_NamesSymbol, names);
  rel = INTEGER(release)[0];
  if (e->name == NULL) {
    status = -3;
  } else if ((size_t)XLENGTH(value) != e->nin || (size_t)XLENGTH(std_dev) != e->nin || (corr != R_NilValue && (size_t)XLENGTH(corr) != e->nin * e->nin)) {
    status = -1;
  } else {
    memset(ov, 0, sizeof ov);
    memset(os, 0, sizeof os);
    memset(og, 0, sizeof og);
    status = rmf_u_run(e, LOGICAL(single)[0], REAL(value), REAL(std_dev), corr == R_NilValue ? NULL : REAL(corr), rel, ov, os, on, og, &d);
  }
  d.field[sizeof d.field - 1] = '\0';
  d.reason[sizeof d.reason - 1] = '\0';
  SET_VECTOR_ELT(ans, 0, ScalarInteger(status));
  if (status == 0) {
    note = PROTECT(allocVector(INTSXP, (R_xlen_t)e->nout));
    for (i = 0; i < e->nout; i++) INTEGER(note)[i] = on[i];
    SET_VECTOR_ELT(ans, 1, rmf_u_vec(ov, e->nout));
    SET_VECTOR_ELT(ans, 2, rmf_u_vec(os, e->nout));
    SET_VECTOR_ELT(ans, 3, note);
    SET_VECTOR_ELT(ans, 4, rmf_u_vec(og, e->nout * e->nin));
    UNPROTECT(1);
  }
  SET_VECTOR_ELT(ans, 5, mkString(status > 0 ? d.field : ""));
  SET_VECTOR_ELT(ans, 6, mkString(status > 0 ? d.reason : ""));
  UNPROTECT(2);
  return ans;
}

SEXP rmf_note_text(SEXP note) {
  const char *s;
  if (TYPEOF(note) != INTSXP || XLENGTH(note) != 1) error("rmf_note_text: bad argument");
  s = rm_frame_note_text(INTEGER(note)[0]);
  return mkString(s == NULL ? "" : s);
}
