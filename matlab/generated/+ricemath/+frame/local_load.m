function [out, err] = local_load(qx, qy, start_point, end_point)
  % LOCAL_LOAD  Call the C export rm_frame_local_load.
  %   out = ricemath.frame.local_load(qx, qy, start_point, end_point)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   qx: value in consistent caller units; one value per element.
  %   qy: value in consistent caller units; one value per element.
  %   start_point: start node [x, y], length; 2 value per element.
  %   end_point: end node [x, y], length; 2 value per element.
  % Output: out has 2 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('local_load', qx, qy, start_point, end_point);
  else
    [out, err] = ricemath_frame_call('local_load', qx, qy, start_point, end_point);
  end
end
