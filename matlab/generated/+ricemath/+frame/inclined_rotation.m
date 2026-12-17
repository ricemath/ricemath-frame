function [out, err] = inclined_rotation(cos, sin)
  % INCLINED_ROTATION  Call the C export rm_frame_inclined_rotation.
  %   out = ricemath.frame.inclined_rotation(cos, sin)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   cos: value in consistent caller units; one value per element.
  %   sin: value in consistent caller units; one value per element.
  % Output: out has 9 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('inclined_rotation', cos, sin);
  else
    [out, err] = ricemath_frame_call('inclined_rotation', cos, sin);
  end
end
