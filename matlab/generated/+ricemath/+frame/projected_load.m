function out = projected_load(qy, start_point, end_point)
  % PROJECTED_LOAD  Row-major C export rm_frame_projected_load for MATLAB and Octave.
  %   out = ricemath.frame.projected_load(qy, start_point, end_point)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   qy: value in consistent caller units; scalar per element.
  %   start_point: start node [x, y], length; 2 values per element.
  %   end_point: end node [x, y], length; 2 values per element.
  % Output: out has 2 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('projected_load', qy, start_point, end_point);
end
