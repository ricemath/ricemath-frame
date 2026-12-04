function out = fef_thermal(e, a, i, alpha, dt, dt_grad, depth)
  % FEF_THERMAL  Row-major C export rm_frame_fef_thermal for MATLAB and Octave.
  %   out = ricemath.frame.fef_thermal(e, a, i, alpha, dt, dt_grad, depth)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; scalar per element.
  %   a: value in consistent caller units; scalar per element.
  %   i: second moment of area, length^4; scalar per element.
  %   alpha: value in consistent caller units; scalar per element.
  %   dt: value in consistent caller units; scalar per element.
  %   dt_grad: value in consistent caller units; scalar per element.
  %   depth: value in consistent caller units; scalar per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('fef_thermal', e, a, i, alpha, dt, dt_grad, depth);
end
