function [out, err] = frame3d_local_stiffness(e, g, area, iy, iz, j, l)
  % FRAME3D_LOCAL_STIFFNESS  Call the C export rm_frame_frame3d_local_stiffness.
  %   out = ricemath.frame.frame3d_local_stiffness(e, g, area, iy, iz, j, l)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; one value per element.
  %   g: value in consistent caller units; one value per element.
  %   area: value in consistent caller units; one value per element.
  %   iy: value in consistent caller units; one value per element.
  %   iz: value in consistent caller units; one value per element.
  %   j: value in consistent caller units; one value per element.
  %   l: member length, length; one value per element.
  % Output: out has 144 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('frame3d_local_stiffness', e, g, area, iy, iz, j, l);
  else
    [out, err] = ricemath_frame_call('frame3d_local_stiffness', e, g, area, iy, iz, j, l);
  end
end
