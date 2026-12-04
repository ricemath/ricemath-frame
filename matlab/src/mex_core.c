/* MEX gateway over the ricemath-frame C library: one translation unit.
 * Commands: 'version', 'functions', 'call' (name, then the arguments of the function).
 * All arguments of a call have one class, double or single; single calls the _f32 export. */
#include "mex.h"
#include "ricemath_frame.h"
#include "ricemath_frame_mex_table.h"

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#define RM_MAX_DIMS 16U
#define RM_MAX_FLAT 32U
#define RM_MAX_OUT 36U
#define RM_BAD "ricemath:frame:invalid_input"

typedef struct {
  size_t ndims;
  mwSize dims[RM_MAX_DIMS];
} rm_shape;

static void rm_throw(int32_t code, const rm_frame_error_detail *detail)
{
  char id[96];
  const char *kind = rm_frame_error_kind_name(code);
  (void)snprintf(id, sizeof id, "ricemath:frame:%s", kind);
  mexErrMsgIdAndTxt(id, "%s: field '%s': %s", kind, detail->field, detail->reason);
}

static const rm_mex_entry *rm_find(const char *name)
{
  const rm_mex_entry *found = NULL;
  for (size_t k = 0; (k < RM_MEX_COUNT) && (found == NULL); k++) {
    if (strcmp(RM_MEX_TABLE[k].name, name) == 0) {
      found = &RM_MEX_TABLE[k];
    }
  }
  return found;
}

static size_t rm_count(const mxArray *arg, size_t size)
{
  const size_t n = (size_t)mxGetNumberOfElements(arg);
  if ((size > 1U) && (((n % size) != 0U) || ((size_t)mxGetDimensions(arg)[0] != size))) {
    mexErrMsgIdAndTxt(RM_BAD, "an array argument needs %u values in its first dimension",
                      (unsigned)size);
  }
  return n / size;
}

static void rm_take_shape(rm_shape *shape, const mxArray *arg, size_t size)
{
  const size_t skip = (size > 1U) ? 1U : 0U;
  const size_t nd = (size_t)mxGetNumberOfDimensions(arg) - skip;
  const mwSize *dims = mxGetDimensions(arg);
  if (nd > (RM_MAX_DIMS - 1U)) {
    mexErrMsgIdAndTxt(RM_BAD, "too many dimensions");
  }
  shape->ndims = nd;
  for (size_t d = 0; d < nd; d++) {
    shape->dims[d] = dims[d + skip];
  }
}

/* Checks the classes, fills counts and shape; returns the number of elements. */
static size_t rm_plan(const rm_mex_entry *entry, const mxArray *const *args, size_t *counts,
                      rm_shape *shape)
{
  const bool single = mxIsSingle(args[0]);
  size_t total = 1U;
  bool have = false;
  shape->ndims = 1U;
  shape->dims[0] = 1;
  for (size_t k = 0; k < entry->n_args; k++) {
    const bool same = single ? mxIsSingle(args[k]) : mxIsDouble(args[k]);
    if (!same || mxIsComplex(args[k])) {
      mexErrMsgIdAndTxt(RM_BAD, "arguments must be real and all double or all single");
    }
    counts[k] = rm_count(args[k], entry->sizes[k]);
    if (counts[k] == 1U) {
      continue;
    }
    if (!have) {
      total = counts[k];
      rm_take_shape(shape, args[k], entry->sizes[k]);
      have = true;
    } else if (counts[k] != total) {
      mexErrMsgIdAndTxt(RM_BAD, "argument sizes do not broadcast");
    }
  }
  return total;
}

static double rm_read(const mxArray *arg, size_t index)
{
  if (mxIsSingle(arg)) {
    const float *data = (const float *)mxGetData(arg);
    return (double)data[index];
  }
  const double *data = (const double *)mxGetData(arg);
  return data[index];
}

static void rm_write(mxArray *result, size_t index, double value)
{
  if (mxIsSingle(result)) {
    float *data = (float *)mxGetData(result);
    data[index] = (float)value;
  } else {
    double *data = (double *)mxGetData(result);
    data[index] = value;
  }
}

static void rm_element(const rm_mex_entry *entry, const mxArray *const *args, const size_t *counts,
                       size_t element, mxArray *result)
{
  double in[RM_MAX_FLAT];
  double out[RM_MAX_OUT];
  rm_frame_error_detail detail;
  size_t pos = 0U;
  for (size_t k = 0; k < entry->n_args; k++) {
    const size_t size = entry->sizes[k];
    const size_t base = (counts[k] == 1U) ? 0U : (element * size);
    for (size_t j = 0; j < size; j++) {
      const double value = rm_read(args[k], base + j);
      if ((((entry->integral >> k) & 1U) != 0U) && (value != (double)(int32_t)value)) {
        mexErrMsgIdAndTxt(RM_BAD, "argument %u must be an integer", (unsigned)(k + 1U));
      }
      in[pos + j] = value;
    }
    pos += size;
  }
  (void)memset(&detail, 0, sizeof detail);
  const rm_mex_fn call = mxIsSingle(result) ? entry->f32 : entry->f64;
  const int32_t code = call(in, out, &detail);
  if (code != 0) {
    rm_throw(code, &detail);
  }
  for (size_t j = 0; j < entry->out_len; j++) {
    rm_write(result, (element * entry->out_len) + j, out[j]);
  }
}

static mxArray *rm_call(int nrhs, const mxArray *const *prhs)
{
  char name[64];
  size_t counts[RM_MEX_MAX_ARGS];
  rm_shape shape;
  if ((nrhs < 2) || (mxGetString(prhs[1], name, sizeof name) != 0)) {
    mexErrMsgIdAndTxt(RM_BAD, "call needs a function name");
  }
  const rm_mex_entry *entry = rm_find(name);
  if (entry == NULL) {
    mexErrMsgIdAndTxt(RM_BAD, "unknown function '%s'", name);
  }
  if ((size_t)nrhs != (entry->n_args + 2U)) {
    mexErrMsgIdAndTxt(RM_BAD, "%s needs %u arguments", name, (unsigned)entry->n_args);
  }
  const mxArray *const *args = &prhs[2];
  const size_t total = rm_plan(entry, args, counts, &shape);
  mwSize dims[RM_MAX_DIMS];
  dims[0] = (mwSize)entry->out_len;
  for (size_t d = 0; d < shape.ndims; d++) {
    dims[d + 1U] = shape.dims[d];
  }
  const mxClassID cls = mxIsSingle(args[0]) ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
  mxArray *result = mxCreateNumericArray((mwSize)(shape.ndims + 1U), dims, cls, mxREAL);
  for (size_t element = 0; element < total; element++) {
    rm_element(entry, args, counts, element, result);
  }
  return result;
}

static mxArray *rm_functions(void)
{
  mxArray *list = mxCreateCellMatrix((mwSize)RM_MEX_COUNT, 1);
  for (size_t k = 0; k < RM_MEX_COUNT; k++) {
    mxSetCell(list, (mwIndex)k, mxCreateString(RM_MEX_TABLE[k].name));
  }
  return list;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
  char command[16];
  if ((nlhs > 1) || (nrhs < 1) || (mxGetString(prhs[0], command, sizeof command) != 0)) {
    mexErrMsgIdAndTxt(RM_BAD, "usage: ricemath_frame_mex(command, ...)");
  }
  if (strcmp(command, "version") == 0) {
    plhs[0] = mxCreateString(rm_frame_version());
  } else if (strcmp(command, "functions") == 0) {
    plhs[0] = rm_functions();
  } else if (strcmp(command, "call") == 0) {
    plhs[0] = rm_call(nrhs, prhs);
  } else {
    mexErrMsgIdAndTxt(RM_BAD, "unknown command '%s'", command);
  }
}
