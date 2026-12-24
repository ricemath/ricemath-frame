function [out, err] = ricemath_frame_call(name, varargin)
    % RICEMATH_FRAME_CALL  Convert arguments and report a C error in either output form.
    %   out = ricemath_frame_call(name, arg1, arg2, ...)
    %   [out, err] = ricemath_frame_call(name, arg1, arg2, ...)
    % Inputs: real numeric arrays; any single argument selects the _f32 export.
    % Output: export values; on C failure out is [] and err contains the set details.
    % Errors: the one-output form throws ricemath:frame:<kind name> with Rust Display text.
    % Copyright (c) 2026 Kevin J. Rice
    cls = 'double';
    for k = 1:numel(varargin)
        x = varargin{k};
        if isstruct(x)
            [out, err] = ricemath_frame_uncertain(name, varargin{:});
            if nargout < 2 && ~isempty(err)
                error(['ricemath:frame:' err.kind_name], '%s', err.message);
            end
            return
        end
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:frame:invalid_input', 'argument %d must be a real numeric array', k);
        end
        if isa(x, 'single')
            cls = 'single';
        end
    end
    args = cellfun(str2func(cls), varargin, 'UniformOutput', false);
    [out, err] = ricemath_frame_mex('call', name, args{:});
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'unstable'
            message = sprintf('unstable: the stiffness matrix is singular at dof %u', err.index);
        case 'no_value'
            message = ['no value: ' err.reason];
        otherwise
            message = [err.kind_name ': ' err.reason];
    end
    err.message = message;
    if nargout < 2
        error(['ricemath:frame:' err.kind_name], '%s', message);
    end
end
