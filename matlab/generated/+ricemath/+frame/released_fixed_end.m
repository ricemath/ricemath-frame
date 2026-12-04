function [out, err] = released_fixed_end(l, fef, release)
  % RELEASED_FIXED_END  Call the C export rm_frame_released_fixed_end.
  %   out = ricemath.frame.released_fixed_end(l, fef, release)
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   l: member length, length; one value per element.
  %   fef: value in consistent caller units; 6 value per element.
  %   release: release code, integer 0 to 3; one value per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (for example invalid_input), with the detail text.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('released_fixed_end', l, fef, release);
  else
    [out, err] = ricemath_frame_call('released_fixed_end', l, fef, release);
  end
end
