function [out, err] = fef_thermal(e, a, i, alpha, dt, dt_grad, depth)
  % FEF_THERMAL  Call the C export rm_frame_fef_thermal.
  %   out = ricemath.frame.fef_thermal(e, a, i, alpha, dt, dt_grad, depth)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   i: second moment of area, length^4; one value per element.
  %   alpha: value in consistent caller units; one value per element.
  %   dt: value in consistent caller units; one value per element.
  %   dt_grad: value in consistent caller units; one value per element.
  %   depth: value in consistent caller units; one value per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('fef_thermal', e, a, i, alpha, dt, dt_grad, depth);
  else
    [out, err] = ricemath_frame_call('fef_thermal', e, a, i, alpha, dt, dt_grad, depth);
  end
end
