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
#define RM_BAD "ricemath:frame:invalid_input"

static const rm_mex_entry *rm_find(const char *name)
{
  const rm_mex_entry *found = NULL;
  for (size_t k = 0; (k < RM_MEX_COUNT) && (found == NULL); k++) {
    found = (strcmp(RM_MEX_TABLE[k].name, name) == 0) ? &RM_MEX_TABLE[k] : NULL;
  }
  return found;
}

/* Checks classes and sizes; fills counts and dims[1..]; returns the element count. */
static size_t rm_plan(const rm_mex_entry *entry, const mxArray *const *args, size_t *counts,
                      mwSize *dims, size_t *nd)
{
  size_t total = 1U;
  bool have = false;
  *nd = 0U;
  for (size_t k = 0; k < entry->n_args; k++) {
    const size_t size = entry->sizes[k];
    const size_t n = (size_t)mxGetNumberOfElements(args[k]);
    const bool same = mxIsSingle(args[0]) ? mxIsSingle(args[k]) : mxIsDouble(args[k]);
    if (!same || mxIsComplex(args[k])) {
      mexErrMsgIdAndTxt(RM_BAD, "arguments must be real and all double or all single");
    }
    if ((size > 1U) && (((n % size) != 0U) || ((size_t)mxGetDimensions(args[k])[0] != size))) {
      mexErrMsgIdAndTxt(RM_BAD, "an array argument needs %u values in its first dimension",
                        (unsigned)size);
    }
    counts[k] = n / size;
    if (counts[k] == 1U) {
      continue;
    }
    if (!have) {
      const size_t skip = (size > 1U) ? 1U : 0U;
      *nd = (size_t)mxGetNumberOfDimensions(args[k]) - skip;
      if (*nd > (RM_MAX_DIMS - 1U)) {
        mexErrMsgIdAndTxt(RM_BAD, "too many dimensions");
      }
      (void)memcpy(&dims[1], &mxGetDimensions(args[k])[skip], *nd * sizeof(mwSize));
      total = counts[k];
      have = true;
    } else if (counts[k] != total) {
      mexErrMsgIdAndTxt(RM_BAD, "argument sizes do not broadcast");
    }
  }
  return total;
}

static void rm_element(const rm_mex_entry *entry, const mxArray *const *args, const size_t *counts,
                       size_t element, mxArray *result)
{
  double in[32];
  double out[36];
  rm_frame_error_detail detail;
  const bool single = mxIsSingle(result);
  size_t pos = 0U;
  for (size_t k = 0; k < entry->n_args; k++) {
    const size_t size = entry->sizes[k];
    const size_t base = (counts[k] == 1U) ? 0U : (element * size);
    for (size_t j = 0; j < size; j++) {
      const float *fd = (const float *)mxGetData(args[k]);
      const double *dd = (const double *)mxGetData(args[k]);
      const double value = single ? (double)fd[base + j] : dd[base + j];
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
    char id[96];
    const char *kind = rm_frame_error_kind_name(code);
    (void)snprintf(id, sizeof id, "ricemath:frame:%s", kind);
    mexErrMsgIdAndTxt(id, "%s: field '%s': %s", kind, detail.field, detail.reason);
  }
  for (size_t j = 0; j < entry->out_len; j++) {
    const size_t at = (element * entry->out_len) + j;
    float *fd = (float *)mxGetData(result);
    double *dd = (double *)mxGetData(result);
    if (single) {
      fd[at] = (float)out[j];
    } else {
      dd[at] = out[j];
    }
  }
}

static mxArray *rm_call(int nrhs, const mxArray *const *prhs)
{
  char name[64];
  size_t counts[RM_MEX_MAX_ARGS];
  mwSize dims[RM_MAX_DIMS];
  size_t nd = 0U;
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
  dims[0] = (mwSize)entry->out_len;
  dims[1] = 1;
  const size_t total = rm_plan(entry, args, counts, dims, &nd);
  const mxClassID cls = mxIsSingle(args[0]) ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
  mxArray *result = mxCreateNumericArray((mwSize)((nd > 0U) ? (nd + 1U) : 2U), dims, cls, mxREAL);
  for (size_t element = 0; element < total; element++) {
    rm_element(entry, args, counts, element, result);
  }
  return result;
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
    plhs[0] = mxCreateCellMatrix((mwSize)RM_MEX_COUNT, 1);
    for (size_t k = 0; k < RM_MEX_COUNT; k++) {
      mxSetCell(plhs[0], (mwIndex)k, mxCreateString(RM_MEX_TABLE[k].name));
    }
  } else if (strcmp(command, "call") == 0) {
    plhs[0] = rm_call(nrhs, prhs);
  } else {
    mexErrMsgIdAndTxt(RM_BAD, "unknown command '%s'", command);
  }
}
