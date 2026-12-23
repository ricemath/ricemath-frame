/* MEX gateway over the ricemath-frame C library: one translation unit.
 * Commands: 'version', 'functions', 'call' (name, arguments); single input calls _f32. */
#include "mex.h"
#include "ricemath_frame.h"
#include "ricemath_frame_mex_table.h"
#include "ricemath_frame_mex_uncertain.h"
#include <stdbool.h>
#include <math.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>
#define RM_MAX_DIMS 16U
#define RM_BAD "ricemath:frame:invalid_input"
static void rm_finish(int32_t code, const rm_frame_error_detail *detail, mxArray **err)
{
  if (code == 0) { return; }
  const char *names[] = {"status", "kind_name", "argument", "field", "reason"};
  *err = mxCreateStructMatrix(1, 1, 5, names);
  mxSetField(*err, 0, "status", mxCreateDoubleScalar((double)code));
  mxSetField(*err, 0, "kind_name", mxCreateString(rm_frame_error_kind_name(code)));
  mxSetField(*err, 0, "argument", mxCreateDoubleScalar((double)((uint32_t)code >> 8) - 1.0));
  mxSetField(*err, 0, "field", mxCreateString(detail->field));
  mxSetField(*err, 0, "reason", mxCreateString(detail->reason));
  const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
  const uint64_t integers[] = {detail->expected, detail->found, detail->index};
  const double values[] = {detail->expected_value, detail->found_value};
  for (size_t k = 0; k < 5U; k++) {
    if ((detail->set & (1U << k)) != 0U) {
      mxArray *value = mxCreateNumericMatrix(1, 1, k < 3U ? mxUINT64_CLASS : mxDOUBLE_CLASS,
                                             mxREAL);
      if (k < 3U) { *(uint64_t *)mxGetData(value) = integers[k]; }
      else { *(double *)mxGetData(value) = values[k - 3U]; }
      (void)mxAddField(*err, numeric[k]);
      mxSetField(*err, 0, numeric[k], value);
    }
  }
}
static void rm_vector(const mxArray *arg)
{
  if ((!mxIsSingle(arg) && !mxIsDouble(arg)) || mxIsComplex(arg) || mxIsSparse(arg) ||
      (mxGetNumberOfDimensions(arg) > 2U) ||
      ((mxGetM(arg) > 1U) && (mxGetN(arg) > 1U))) {
    mexErrMsgIdAndTxt(RM_BAD, "slice arguments must be real dense vectors");
  }
}
static double rm_value(const mxArray *arg, size_t pos)
{
  return mxIsSingle(arg) ? (double)((const float *)mxGetData(arg))[pos]
                        : ((const double *)mxGetData(arg))[pos];
}
static double rm_next(const mxArray *arg, size_t *pos)
{
  if (*pos >= mxGetNumberOfElements(arg)) {
    mexErrMsgIdAndTxt(RM_BAD, "short model record");
  }
  const double value = rm_value(arg, *pos);
  (*pos)++;
  return value;
}
static size_t rm_count(double value)
{
  if (!isfinite(value) || (value < 0.0) || (value >= (double)SIZE_MAX) ||
      (value > 9007199254740991.0)) {
    mexErrMsgIdAndTxt(RM_BAD, "count or index is outside the integer range");
  }
  const size_t count = (size_t)value;
  if ((double)count != value) {
    mexErrMsgIdAndTxt(RM_BAD, "count or index must be an integer");
  }
  return count;
}
static size_t rm_next_count(const mxArray *arg, size_t *pos)
{
  return rm_count(rm_next(arg, pos));
}
static int32_t rm_flag(const mxArray *arg, size_t *pos)
{
  const size_t value = rm_next_count(arg, pos);
  if (value > (size_t)INT32_MAX) {
    mexErrMsgIdAndTxt(RM_BAD, "flag is outside the integer range");
  }
  return (int32_t)value;
}
static double rm_scalar(const mxArray *arg)
{
  rm_vector(arg);
  if (mxGetNumberOfElements(arg) != 1U) {
    mexErrMsgIdAndTxt(RM_BAD, "expected one scalar");
  }
  return rm_value(arg, 0U);
}
static size_t rm_scalar_count(const mxArray *arg)
{
  return rm_count(rm_scalar(arg));
}
static mxArray *rm_result(size_t length, bool single)
{
  /* C requires a non-null pointer even for an empty result. */
  mxArray *result = mxCreateNumericMatrix((mwSize)(length + 1U), 1,
                                          single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
  mxSetM(result, (mwSize)length);
  return result;
}
#include "ricemath_frame_mex_dynamic.h"
static void rm_check(const mxArray *arg, bool single, size_t size, size_t n)
{
  const bool same = single ? mxIsSingle(arg) : mxIsDouble(arg);
  if (!same || mxIsComplex(arg) || mxIsSparse(arg)) {
    mexErrMsgIdAndTxt(RM_BAD, "arguments must be real and all double or all single");
  }
  if ((size > 1U) && (((n % size) != 0U) || ((size_t)mxGetDimensions(arg)[0] != size))) {
    mexErrMsgIdAndTxt(RM_BAD, "an array argument needs %u values in its first dimension",
                      (unsigned)size);
  }
}
/* Checks classes and sizes; fills counts and dims[1..]; returns the element count. */
static size_t rm_plan(const rm_mex_entry *entry, const mxArray *const *args, size_t *counts,
                      mwSize *dims, size_t *nd)
{
  size_t total = 1U;
  for (size_t k = 0; k < entry->n_args; k++) {
    const size_t size = entry->sizes[k];
    const size_t n = mxGetNumberOfElements(args[k]);
    rm_check(args[k], mxIsSingle(args[0]), size, n);
    counts[k] = n / size;
    if (counts[k] == 1U) {
      continue;
    }
    if (*nd == 0U) {
      const size_t skip = (size > 1U) ? 1U : 0U;
      *nd = (size_t)mxGetNumberOfDimensions(args[k]) - skip;
      if (*nd > (RM_MAX_DIMS - 1U)) {
        mexErrMsgIdAndTxt(RM_BAD, "too many dimensions");
      }
      (void)memcpy(&dims[1], &mxGetDimensions(args[k])[skip], *nd * sizeof(mwSize));
      total = counts[k];
    } else if (counts[k] != total) {
      mexErrMsgIdAndTxt(RM_BAD, "argument sizes do not broadcast");
    }
  }
  return total;
}
static bool rm_element(const rm_mex_entry *entry, const mxArray *const *args, const size_t *counts,
                       size_t element, const mxArray *result, mxArray **err)
{
  double in[32] = {0};
  double out[RM_MEX_MAX_OUT] = {0};
  rm_frame_error_detail detail;
  const bool single = mxIsSingle(result);
  size_t pos = 0U;
  for (size_t k = 0; k < entry->n_args; k++) {
    const size_t size = entry->sizes[k];
    const size_t base = (counts[k] == 1U) ? 0U : (element * size);
    for (size_t j = 0; j < size; j++) {
      const double value = single ? (double)((const float *)mxGetData(args[k]))[base + j]
                                  : ((const double *)mxGetData(args[k]))[base + j];
      if ((((entry->integral >> k) & 1U) != 0U) && (value != (double)(int32_t)value)) {
        mexErrMsgIdAndTxt(RM_BAD, "argument %u must be an integer", (unsigned)(k + 1U));
      }
      in[pos + j] = value;
    }
    pos += size;
  }
  (void)memset(&detail, 0, sizeof detail);
  const int32_t code = (single ? entry->f32 : entry->f64)(in, out, &detail);
  if (code != 0) {
    rm_finish(code, &detail, err);
    return false;
  }
  for (size_t j = 0; j < entry->out_len; j++) {
    const size_t at = (element * entry->out_len) + j;
    if (single) {
      ((float *)mxGetData(result))[at] = (float)out[j];
    } else {
      ((double *)mxGetData(result))[at] = out[j];
    }
  }
  return true;
}
static mxArray *rm_call(int nrhs, const mxArray *const *prhs, mxArray **err)
{
  char name[64];
  size_t counts[RM_MEX_MAX_ARGS];
  mwSize dims[RM_MAX_DIMS];
  size_t nd = 0U;
  if ((nrhs < 2) || (mxGetString(prhs[1], name, sizeof name) != 0)) {
    mexErrMsgIdAndTxt(RM_BAD, "call needs a function name");
  }
  mxArray *dynamic = rm_dynamic(name, (size_t)nrhs - 2U, &prhs[2], err);
  if (dynamic != NULL) {
    return dynamic;
  }
  const rm_mex_entry *entry = NULL;
  for (size_t k = 0; k < RM_MEX_COUNT; k++) {
    entry = (strcmp(RM_MEX_TABLE[k].name, name) == 0) ? &RM_MEX_TABLE[k] : entry;
  }
  if (entry == NULL) {
    mexErrMsgIdAndTxt(RM_BAD, "unknown function '%s'", name);
    return NULL;
  }
  if ((size_t)nrhs != (entry->n_args + 2U)) {
    mexErrMsgIdAndTxt(RM_BAD, "%s needs %u arguments", name, (unsigned)entry->n_args);
  }
  const mxArray *const *args = &prhs[2];
  dims[0] = (mwSize)entry->out_len;
  dims[1] = 1;
  const size_t total = rm_plan(entry, args, counts, dims, &nd);
  const mxClassID cls = mxIsSingle(args[0]) ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
  mxArray *result = mxCreateNumericArray((mwSize)((nd > 0U) ? (nd + 1U) : 2U), dims, cls, mxREAL);
  for (size_t element = 0; element < total; element++) {
    if (!rm_element(entry, args, counts, element, result, err)) { break; }
  }
  return result;
}
static mxArray *rm_matrix(const double *data, size_t rows, size_t cols, bool by_row)
{
  mxArray *matrix = mxCreateDoubleMatrix((mwSize)rows, (mwSize)cols, mxREAL);
  double *dst = mxGetPr(matrix);
  for (size_t r = 0; r < rows; r++) {
    for (size_t c = 0; c < cols; c++) {
      dst[(c * rows) + r] = by_row ? data[(r * cols) + c] : data[r];
    }
  }
  return matrix;
}
/* ucall(name, values, std_dev): values has the inputs and then the release code, if any. */
static mxArray *rm_ucall(int nrhs, const mxArray *const *prhs, mxArray **err)
{
  char name[64];
  if ((nrhs != 4) || (mxGetString(prhs[1], name, sizeof name) != 0)) {
    mexErrMsgIdAndTxt(RM_BAD, "ucall needs a function name, values and std_dev");
  }
  const rm_mex_u_entry *entry = NULL;
  for (size_t k = 0; k < RM_MEX_U_COUNT; k++) {
    entry = (strcmp(RM_MEX_U_TABLE[k].name, name) == 0) ? &RM_MEX_U_TABLE[k] : entry;
  }
  if (entry == NULL) {
    mexErrMsgIdAndTxt(RM_BAD, "no uncertain form for '%s'", name);
    return NULL;
  }
  rm_vector(prhs[2]);
  rm_vector(prhs[3]);
  if ((mxGetNumberOfElements(prhs[2]) != (entry->n_in + entry->release)) ||
      (mxGetNumberOfElements(prhs[3]) != (entry->n_in + entry->release))) {
    mexErrMsgIdAndTxt(RM_BAD, "%s needs %u arguments", name,
                      (unsigned)(entry->n_in + entry->release));
  }
  double value[RM_MEX_U_MAX_IN + 1U] = {0};
  double sdev[RM_MEX_U_MAX_IN] = {0};
  for (size_t k = 0; k < (entry->n_in + entry->release); k++) {
    value[k] = rm_value(prhs[2], k);
  }
  for (size_t k = 0; k < entry->n_in; k++) {
    sdev[k] = rm_value(prhs[3], k);
  }
  double ov[RM_MEX_U_MAX_OUT] = {0};
  double os[RM_MEX_U_MAX_OUT] = {0};
  double od[RM_MEX_U_MAX_OUT] = {0};
  double og[RM_MEX_U_MAX_OUT * RM_MEX_U_MAX_IN] = {0};
  int32_t on[RM_MEX_U_MAX_OUT] = {0};
  rm_frame_error_detail detail;
  (void)memset(&detail, 0, sizeof detail);
  const int32_t release = (entry->release != 0U) ? (int32_t)value[entry->n_in] : 0;
  const int32_t code = entry->f(value, sdev, release, ov, os, on, og, &detail);
  const char *names[] = {"value", "std_dev", "note", "gradient", "inputs"};
  mxArray *result = mxCreateStructMatrix(1, 1, 5, names);
  if (code != 0) {
    rm_finish(code, &detail, err);
    return result;
  }
  for (size_t k = 0; k < entry->n_out; k++) {
    od[k] = (double)on[k];
  }
  mxSetField(result, 0, "value", rm_matrix(ov, entry->n_out, 1U, false));
  mxSetField(result, 0, "std_dev", rm_matrix(os, entry->n_out, 1U, false));
  mxSetField(result, 0, "note", rm_matrix(od, entry->n_out, 1U, false));
  mxSetField(result, 0, "gradient", rm_matrix(og, entry->n_out, entry->n_in, true));
  mxSetField(result, 0, "inputs", mxCreateString(entry->inputs));
  return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
  char command[16];
  if ((nlhs > 2) || (nrhs < 1) || (mxGetString(prhs[0], command, sizeof command) != 0)) {
    mexErrMsgIdAndTxt(RM_BAD, "usage: ricemath_frame_mex(command, ...)");
  }
  if (strcmp(command, "version") == 0) {
    plhs[0] = mxCreateString(rm_frame_version());
  } else if (strcmp(command, "functions") == 0) {
    plhs[0] = mxCreateCellMatrix((mwSize)(RM_MEX_COUNT + RM_DYNAMIC_COUNT), 1);
    for (size_t k = 0; k < RM_MEX_COUNT; k++) {
      mxSetCell(plhs[0], (mwIndex)k, mxCreateString(RM_MEX_TABLE[k].name));
    }
    for (size_t k = 0; k < RM_DYNAMIC_COUNT; k++) {
      mxSetCell(plhs[0], (mwIndex)(RM_MEX_COUNT + k), mxCreateString(RM_DYNAMIC_NAMES[k]));
    }
  } else if (strcmp(command, "ucall") == 0) {
    mxArray *err = NULL;
    plhs[0] = rm_ucall(nrhs, prhs, &err);
    if (err != NULL) {
      mxDestroyArray(plhs[0]);
      plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if (nlhs > 1) { plhs[1] = err != NULL ? err : mxCreateDoubleMatrix(0, 0, mxREAL); }
    else if (err != NULL) { mxDestroyArray(err); }
  } else if (strcmp(command, "call") == 0) {
    mxArray *err = NULL;
    plhs[0] = rm_call(nrhs, prhs, &err);
    if (err != NULL) {
      mxDestroyArray(plhs[0]);
      plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if (nlhs > 1) { plhs[1] = err != NULL ? err : mxCreateDoubleMatrix(0, 0, mxREAL); }
    else if (err != NULL) { mxDestroyArray(err); }
  } else {
    mexErrMsgIdAndTxt(RM_BAD, "unknown command '%s'", command);
  }
}
