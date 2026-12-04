function out = section_deflection_couple(d, e, i, m, a, l, x)
  % SECTION_DEFLECTION_COUPLE  Row-major C export rm_frame_section_deflection_couple for MATLAB and Octave.
  %   out = ricemath.frame.section_deflection_couple(d, e, i, m, a, l, x)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   d: value in consistent caller units; 6 values per element.
  %   e: Young's modulus, force/length^2; scalar per element.
  %   i: second moment of area, length^4; scalar per element.
  %   m: value in consistent caller units; scalar per element.
  %   a: value in consistent caller units; scalar per element.
  %   l: member length, length; scalar per element.
  %   x: value in consistent caller units; scalar per element.
  % Output: out has 2 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('section_deflection_couple', d, e, i, m, a, l, x);
end
