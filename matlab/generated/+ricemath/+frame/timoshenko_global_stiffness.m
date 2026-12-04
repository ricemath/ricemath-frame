function out = timoshenko_global_stiffness(e, g, a, a_shear, i, start_point, end_point)
  % TIMOSHENKO_GLOBAL_STIFFNESS  Row-major C export rm_frame_timoshenko_global_stiffness for MATLAB and Octave.
  %   out = ricemath.frame.timoshenko_global_stiffness(e, g, a, a_shear, i, start_point, end_point)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; scalar per element.
  %   g: value in consistent caller units; scalar per element.
  %   a: value in consistent caller units; scalar per element.
  %   a_shear: value in consistent caller units; scalar per element.
  %   i: second moment of area, length^4; scalar per element.
  %   start_point: start node [x, y], length; 2 values per element.
  %   end_point: end node [x, y], length; 2 values per element.
  % Output: out has 36 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('timoshenko_global_stiffness', e, g, a, a_shear, i, start_point, end_point);
end
