function [out, err] = section_deflection_couple(d, e, i, m, a, l, x)
  % SECTION_DEFLECTION_COUPLE  Call the C export rm_frame_section_deflection_couple.
  %   out = ricemath.frame.section_deflection_couple(d, e, i, m, a, l, x)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   d: value in consistent caller units; 6 value per element.
  %   e: Young's modulus, force/length^2; one value per element.
  %   i: second moment of area, length^4; one value per element.
  %   m: value in consistent caller units; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  %   x: value in consistent caller units; one value per element.
  % Output: out has 2 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('section_deflection_couple', d, e, i, m, a, l, x);
  else
    [out, err] = ricemath_frame_call('section_deflection_couple', d, e, i, m, a, l, x);
  end
end
