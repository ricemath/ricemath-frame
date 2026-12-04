function [out, err] = spring_fixed_end(e, i, l, k1, k2, fef)
  % SPRING_FIXED_END  Call the C export rm_frame_spring_fixed_end.
  %   out = ricemath.frame.spring_fixed_end(e, i, l, k1, k2, fef)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; one value per element.
  %   i: second moment of area, length^4; one value per element.
  %   l: member length, length; one value per element.
  %   k1: value in consistent caller units; one value per element.
  %   k2: value in consistent caller units; one value per element.
  %   fef: value in consistent caller units; 6 value per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('spring_fixed_end', e, i, l, k1, k2, fef);
  else
    [out, err] = ricemath_frame_call('spring_fixed_end', e, i, l, k1, k2, fef);
  end
end
