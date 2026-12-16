function [out, err] = frame3d_rotation(start_point, end_point, up)
  % FRAME3D_ROTATION  Call the C export rm_frame_frame3d_rotation.
  %   out = ricemath.frame.frame3d_rotation(start_point, end_point, up)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   start_point: start node [x, y], length; 3 value per element.
  %   end_point: end node [x, y], length; 3 value per element.
  %   up: value in consistent caller units; 3 value per element.
  % Output: out has 9 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('frame3d_rotation', start_point, end_point, up);
  else
    [out, err] = ricemath_frame_call('frame3d_rotation', start_point, end_point, up);
  end
end
