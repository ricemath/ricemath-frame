/* .Call wrappers over the C library of capi/ (header ricemath_frame.h). */
#include <math.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_frame.h"

#define RMF_BAD_LENGTH (-1)
#define RMF_BAD_VALUE (-2)
#define RMF_UNKNOWN (-3)
/* work_len counts degrees of freedom and has no single-precision form. */
#define rm_frame_work_len_f32 rm_frame_work_len

static int rmf_count(double v, size_t *out) {
  if (!(v >= 0.0 && v <= 1e9 && v == floor(v))) return 0;
  *out = (size_t)v;
  return 1;
}

#define T double
#define SUF
#include "impl.h"
#undef T
#undef SUF
#define T float
#define SUF _f32
#include "impl.h"
#undef T
#undef SUF

/* rmf_call(fn, values, single): list(status, out, field, reason). A negative status is a
 * wrapper error: -1 wrong number of values, -2 bad count or index, -3 unknown function. */
SEXP rmf_call(SEXP fn, SEXP values, SEXP single) {
  rm_frame_error_detail d;
  double *res = NULL;
  size_t nout = 0, i;
  int status;
  SEXP out, ans, names;
  if (TYPEOF(fn) != INTSXP || XLENGTH(fn) != 1 || TYPEOF(values) != REALSXP || TYPEOF(single) != LGLSXP || XLENGTH(single) != 1) {
    error("rmf_call: bad argument types");
  }
  memset(&d, 0, sizeof d);
  if (LOGICAL(single)[0]) {
    status = dispatch_f32(INTEGER(fn)[0], REAL(values), (size_t)XLENGTH(values), &res, &nout, &d);
  } else {
    status = dispatch(INTEGER(fn)[0], REAL(values), (size_t)XLENGTH(values), &res, &nout, &d);
  }
  if (status != 0 || res == NULL) nout = 0;
  out = PROTECT(allocVector(REALSXP, (R_xlen_t)nout));
  for (i = 0; i < nout; i++) REAL(out)[i] = res[i];
  ans = PROTECT(allocVector(VECSXP, 4));
  names = PROTECT(allocVector(STRSXP, 4));
  SET_STRING_ELT(names, 0, mkChar("status"));
  SET_STRING_ELT(names, 1, mkChar("out"));
  SET_STRING_ELT(names, 2, mkChar("field"));
  SET_STRING_ELT(names, 3, mkChar("reason"));
  setAttrib(ans, R_NamesSymbol, names);
  SET_VECTOR_ELT(ans, 0, ScalarInteger(status));
  SET_VECTOR_ELT(ans, 1, out);
  d.field[sizeof d.field - 1] = '\0';
  d.reason[sizeof d.reason - 1] = '\0';
  SET_VECTOR_ELT(ans, 2, mkString(status > 0 ? d.field : ""));
  SET_VECTOR_ELT(ans, 3, mkString(status > 0 ? d.reason : ""));
  UNPROTECT(3);
  return ans;
}

SEXP rmf_error_kind(SEXP code) {
  if (TYPEOF(code) != INTSXP || XLENGTH(code) != 1) error("rmf_error_kind: bad argument");
  return ScalarInteger(rm_frame_error_kind(INTEGER(code)[0]));
}

SEXP rmf_error_kind_name(SEXP code) {
  const char *s;
  if (TYPEOF(code) != INTSXP || XLENGTH(code) != 1) error("rmf_error_kind_name: bad argument");
  s = rm_frame_error_kind_name(INTEGER(code)[0]);
  return mkString(s == NULL ? "" : s);
}

SEXP rmf_version(void) {
  const char *s = rm_frame_version();
  return mkString(s == NULL ? "" : s);
}

SEXP rmf_propagate(SEXP name, SEXP value, SEXP std_dev, SEXP corr, SEXP release, SEXP single);
SEXP rmf_note_text(SEXP note);

static const R_CallMethodDef call_methods[] = {
    {"rmf_propagate", (DL_FUNC)&rmf_propagate, 6},
    {"rmf_note_text", (DL_FUNC)&rmf_note_text, 1},
    {"rmf_call", (DL_FUNC)&rmf_call, 3},
    {"rmf_error_kind", (DL_FUNC)&rmf_error_kind, 1},
    {"rmf_error_kind_name", (DL_FUNC)&rmf_error_kind_name, 1},
    {"rmf_version", (DL_FUNC)&rmf_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathframe(DllInfo *dll) {
  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
