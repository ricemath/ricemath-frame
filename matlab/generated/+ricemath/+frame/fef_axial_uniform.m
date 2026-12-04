function out = fef_axial_uniform(n, l)
  % FEF_AXIAL_UNIFORM  Call the C export rm_frame_fef_axial_uniform.
  %   out = ricemath.frame.fef_axial_uniform(n, l)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   n: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('fef_axial_uniform', n, l);
end
