function out = released_fixed_end(l, fef, release)
  % RELEASED_FIXED_END  Row-major C export rm_frame_released_fixed_end for MATLAB and Octave.
  %   out = ricemath.frame.released_fixed_end(l, fef, release)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   l: member length, length; scalar per element.
  %   fef: value in consistent caller units; 6 values per element.
  %   release: release code, integer 0 to 3 (neither, start, end, both); scalar per element.
  % Output: out has 6 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('released_fixed_end', l, fef, release);
end
