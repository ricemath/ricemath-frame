function out = spring_local_stiffness(e, a, i, l, k1, k2)
  % SPRING_LOCAL_STIFFNESS  Call the C export rm_frame_spring_local_stiffness.
  %   out = ricemath.frame.spring_local_stiffness(e, a, i, l, k1, k2)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   i: second moment of area, length^4; one value per element.
  %   l: member length, length; one value per element.
  %   k1: value in consistent caller units; one value per element.
  %   k2: value in consistent caller units; one value per element.
  % Output: out has 36 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('spring_local_stiffness', e, a, i, l, k1, k2);
end
