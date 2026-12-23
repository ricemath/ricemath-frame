function [out, err] = ricemath_frame_uncertain(name, varargin)
    % RICEMATH_FRAME_UNCERTAIN  Call a function with measured inputs (scalar structs).
    %   out = ricemath_frame_uncertain(name, arg1, arg2, ...)
    % Each measured input is a scalar struct with the fields value and std_dev; a plain
    % number is an exact input. The inputs count as independent.
    % Output: a struct with value, std_dev, gradient (outputs x inputs), warnings, unavailable.
    % Errors: ricemath:frame:<kind name>; a std_dev that is negative, infinite or NaN gives
    % bad_std_dev. A value near the end of a range gives the warning ricemath:frame:near_limit.
    % Copyright (c) 2026 Kevin J. Rice
    out = [];
    count = numel(varargin);
    values = zeros(1, count);
    sdev = zeros(1, count);
    for k = 1:count
        x = varargin{k};
        if isstruct(x)
            if ~isscalar(x) || ~isfield(x, 'value') || ~isfield(x, 'std_dev')
                error('ricemath:frame:invalid_input', ...
                      'argument %d: a measured input is a scalar struct with value and std_dev', k);
            end
            values(k) = double(x.value);
            sdev(k) = double(x.std_dev);
        elseif isnumeric(x) && isreal(x) && isscalar(x)
            values(k) = double(x);
        else
            error('ricemath:frame:invalid_input', 'argument %d must be a real number or a struct', k);
        end
    end
    [r, err] = ricemath_frame_mex('ucall', name, values, sdev(1:min(count, numel(sdev))));
    if ~isempty(err)
        err.message = [err.kind_name ': ' err.field ': ' err.reason];
        return
    end
    n = size(r.gradient, 2);
    sdev = sdev(1:n);
    r.std_dev(r.note == 2) = NaN;
    out = struct('value', r.value, 'std_dev', r.std_dev, 'gradient', r.gradient, ...
                 'warnings', {{}}, 'unavailable', struct());
    names = ricemath_frame_input_names(name);
    for j = 1:numel(r.note)
        kind = mod(r.note(j), 256);
        if kind == 1
            text = sprintf('near_limit: input %s: the nominal value plus or minus 2 std_dev leaves its range', ...
                           names{floor(r.note(j) / 256)});
            if ~any(strcmp(out.warnings, text))
                out.warnings{end + 1} = text;
                warning('ricemath:frame:near_limit', '%s', text);
            end
        elseif kind == 2
            out.unavailable.(sprintf('output_%d', j)) = 'no correct std_dev exists for this output';
        end
    end
end
