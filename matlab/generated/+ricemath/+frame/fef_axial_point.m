function [out, err] = fef_axial_point(p, a, l)
  % FEF_AXIAL_POINT  Call the C export rm_frame_fef_axial_point.
  %   out = ricemath.frame.fef_axial_point(p, a, l)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   p: value in consistent caller units; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('fef_axial_point', p, a, l);
  else
    [out, err] = ricemath_frame_call('fef_axial_point', p, a, l);
  end
end
