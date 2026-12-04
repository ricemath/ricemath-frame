function out = section_forces_linear(q, w1, w2, a, b, l, x)
  % SECTION_FORCES_LINEAR  Row-major C export rm_frame_section_forces_linear for MATLAB and Octave.
  %   out = ricemath.frame.section_forces_linear(q, w1, w2, a, b, l, x)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   q: value in consistent caller units; 6 values per element.
  %   w1: value in consistent caller units; scalar per element.
  %   w2: value in consistent caller units; scalar per element.
  %   a: value in consistent caller units; scalar per element.
  %   b: value in consistent caller units; scalar per element.
  %   l: member length, length; scalar per element.
  %   x: value in consistent caller units; scalar per element.
  % Output: out has 3 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('section_forces_linear', q, w1, w2, a, b, l, x);
end
