function [out, err] = timoshenko_local_stiffness(e, g, a, a_shear, i, l)
  % TIMOSHENKO_LOCAL_STIFFNESS  Call the C export rm_frame_timoshenko_local_stiffness.
  %   out = ricemath.frame.timoshenko_local_stiffness(e, g, a, a_shear, i, l)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   e: Young's modulus, force/length^2; one value per element.
  %   g: value in consistent caller units; one value per element.
  %   a: value in consistent caller units; one value per element.
  %   a_shear: value in consistent caller units; one value per element.
  %   i: second moment of area, length^4; one value per element.
  %   l: member length, length; one value per element.
  % Output: out has 36 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('timoshenko_local_stiffness', e, g, a, a_shear, i, l);
  else
    [out, err] = ricemath_frame_call('timoshenko_local_stiffness', e, g, a, a_shear, i, l);
  end
end
