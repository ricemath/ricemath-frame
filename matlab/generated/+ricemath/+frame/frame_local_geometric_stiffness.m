function out = frame_local_geometric_stiffness(n, l)
  % FRAME_LOCAL_GEOMETRIC_STIFFNESS  Row-major C export rm_frame_frame_local_geometric_stiffness for MATLAB and Octave.
  %   out = ricemath.frame.frame_local_geometric_stiffness(n, l)
  %
  % Inputs: real arrays; scalars broadcast; a single input calls the _f32 export.
  %   n: value in consistent caller units; scalar per element.
  %   l: member length, length; scalar per element.
  % Output: out has 36 values per element, then the input shape.
  % Errors: ricemath:frame:<kind name> (invalid_input, unstable, no_value, null_pointer,
  % panic, unknown_error), with the error detail text.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_call('frame_local_geometric_stiffness', n, l);
end
