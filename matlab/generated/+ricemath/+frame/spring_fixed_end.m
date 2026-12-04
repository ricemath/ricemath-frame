function out = spring_fixed_end(e, i, l, k1, k2, fef)
  % SPRING_FIXED_END  Row-major C export rm_frame_spring_fixed_end for MATLAB and Octave.
  %   out = ricemath.frame.spring_fixed_end(e, i, l, k1, k2, fef)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; scalar per element.
  %   i: second moment of area, length^4; scalar per element.
  %   l: member length, length; scalar per element.
  %   k1: value in consistent caller units; scalar per element.
  %   k2: value in consistent caller units; scalar per element.
  %   fef: value in consistent caller units; 6 values per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('spring_fixed_end', e, i, l, k1, k2, fef);
end
