function out = timoshenko_local_stiffness(e, g, a, a_shear, i, l)
  % TIMOSHENKO_LOCAL_STIFFNESS  Row-major C export rm_frame_timoshenko_local_stiffness for MATLAB and Octave.
  %   out = ricemath.frame.timoshenko_local_stiffness(e, g, a, a_shear, i, l)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; scalar per element.
  %   g: value in consistent caller units; scalar per element.
  %   a: value in consistent caller units; scalar per element.
  %   a_shear: value in consistent caller units; scalar per element.
  %   i: second moment of area, length^4; scalar per element.
  %   l: member length, length; scalar per element.
  % Output: out has 36 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('timoshenko_local_stiffness', e, g, a, a_shear, i, l);
end
