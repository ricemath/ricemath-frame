function [out, err] = frame_global_stiffness(e, a, i, start_point, end_point)
  % FRAME_GLOBAL_STIFFNESS  Call the C export rm_frame_frame_global_stiffness.
  %   out = ricemath.frame.frame_global_stiffness(e, a, i, start_point, end_point)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   i: second moment of area, length^4; one value per element.
  %   start_point: start node [x, y], length; 2 value per element.
  %   end_point: end node [x, y], length; 2 value per element.
  % Output: out has 36 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('frame_global_stiffness', e, a, i, start_point, end_point);
  else
    [out, err] = ricemath_frame_call('frame_global_stiffness', e, a, i, start_point, end_point);
  end
end
