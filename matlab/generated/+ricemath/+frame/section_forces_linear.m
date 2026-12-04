function out = section_forces_linear(q, w1, w2, a, b, l, x)
  % SECTION_FORCES_LINEAR  Call the C export rm_frame_section_forces_linear.
  %   out = ricemath.frame.section_forces_linear(q, w1, w2, a, b, l, x)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   q: value in consistent caller units; 6 value per element.
  %   w1: value in consistent caller units; one value per element.
  %   w2: value in consistent caller units; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   b: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  %   x: value in consistent caller units; one value per element.
  % Output: out has 3 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('section_forces_linear', q, w1, w2, a, b, l, x);
end
