function [out, err] = fef_partial_uniform(w, a, b, l)
  % FEF_PARTIAL_UNIFORM  Call the C export rm_frame_fef_partial_uniform.
  %   out = ricemath.frame.fef_partial_uniform(w, a, b, l)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   w: value in consistent caller units; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   b: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('fef_partial_uniform', w, a, b, l);
  else
    [out, err] = ricemath_frame_call('fef_partial_uniform', w, a, b, l);
  end
end
