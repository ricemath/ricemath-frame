function out = fef_partial_uniform(w, a, b, l)
  % FEF_PARTIAL_UNIFORM  Row-major C export rm_frame_fef_partial_uniform for MATLAB and Octave.
  %   out = ricemath.frame.fef_partial_uniform(w, a, b, l)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   w: value in consistent caller units; scalar per element.
  %   a: value in consistent caller units; scalar per element.
  %   b: value in consistent caller units; scalar per element.
  %   l: member length, length; scalar per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('fef_partial_uniform', w, a, b, l);
end
