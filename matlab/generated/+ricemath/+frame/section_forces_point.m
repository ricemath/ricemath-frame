function out = section_forces_point(q, p, a, l, x)
  % SECTION_FORCES_POINT  Call the C export rm_frame_section_forces_point.
  %   out = ricemath.frame.section_forces_point(q, p, a, l, x)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   q: value in consistent caller units; 6 value per element.
  %   p: value in consistent caller units; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  %   x: value in consistent caller units; one value per element.
  % Output: out has 3 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('section_forces_point', q, p, a, l, x);
end
