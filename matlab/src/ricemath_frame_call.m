function out = ricemath_frame_call(name, varargin)
    % RICEMATH_FRAME_CALL  Check the arguments and call the MEX gateway for a C export.
    %   out = ricemath_frame_call(name, arg1, arg2, ...)
    % Inputs: name of the function; real numeric arrays, all converted to double,
    % or all to single when one argument is single (the _f32 export then runs).
    % Output: values of the export, in the class of the inputs.
    % Errors: ricemath:frame:invalid_input for an argument that is not a real numeric array.
    % Copyright (c) 2026 Kevin J. Rice
    cls = 'double';
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:frame:invalid_input', 'argument %d must be a real numeric array', k);
        end
        if isa(x, 'single')
            cls = 'single';
        end
    end
    args = cellfun(str2func(cls), varargin, 'UniformOutput', false);
    out = ricemath_frame_mex('call', name, args{:});
end
