function [out, err] = frame3d_amplify_p_delta_af(first_order, p, p_cr)
  % FRAME3D_AMPLIFY_P_DELTA_AF  Call the C export rm_frame_frame3d_amplify_p_delta_af.
  %   out = ricemath.frame.frame3d_amplify_p_delta_af(first_order, p, p_cr)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   first_order: value in consistent caller units; one value per element.
  %   p: value in consistent caller units; one value per element.
  %   p_cr: value in consistent caller units; one value per element.
  % Output: out has 1 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('frame3d_amplify_p_delta_af', first_order, p, p_cr);
  else
    [out, err] = ricemath_frame_call('frame3d_amplify_p_delta_af', first_order, p, p_cr);
  end
end
