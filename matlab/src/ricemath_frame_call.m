function out = ricemath_frame_call(name, varargin)
  % RICEMATH_FRAME_CALL  Check the arguments and call the MEX gateway for a C export.
  %   out = ricemath_frame_call(name, arg1, arg2, ...)
  % Inputs: name of the function; real numeric arrays, all converted to double,
  % or all to single when one argument is single (the _f32 export then runs).
  % Output: values of the export, in the class of the inputs.
  % Errors: ricemath:frame:invalid_input for an argument that is not a real numeric array.
  % Copyright (c) 2026 Kevin J. Rice
  use_single = false;
  for k = 1:numel(varargin)
    x = varargin{k};
    if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
      error('ricemath:frame:invalid_input', 'argument %d must be a real numeric array', k);
    end
    use_single = use_single || isa(x, 'single');
  end
  for k = 1:numel(varargin)
    if use_single
      varargin{k} = single(varargin{k});
    else
      varargin{k} = double(varargin{k});
    end
  end
  out = ricemath_frame_mex('call', name, varargin{:});
end
