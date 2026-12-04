function out = version()
  % VERSION  Version text of the C library.
  %   out = ricemath.frame.version()
  % Output: character row vector, the crate version.
  % Errors: none.
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_frame_mex('version');
end
