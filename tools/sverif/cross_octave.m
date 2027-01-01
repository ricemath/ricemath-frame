function cross_octave()
    % Fresh-point transport through the public Octave wrappers.
    crash_dumps_octave_core(false);
    page_screen_output(false);
    page_output_immediately(true);
    addpath('matlab/src', 'matlab/generated', 'target/matlab');
    while true
        line = fgetl(stdin);
        if ~ischar(line)
            break
        end
        call = jsondecode(line);
        args = cellfun(@decode, call.Args, 'UniformOutput', false);
        name = call.Name;
        if call.Compact
            [out, err] = model_eval(name, args{1});
        else
            args = cellfun(@(x) x(:), args, 'UniformOutput', false);
            [out, err] = ricemath.frame.(name)(args{:});
        end
        reply = struct();
        if ~isempty(err)
            names = {'InvalidInputError', 'UnstableError', 'NoValueError'};
            reply.error = names{find(strcmp(err.kind_name, {'invalid_input', 'unstable', 'no_value'}), 1)};
        else
            reply.result = encode(out(:)');
        end
        fprintf(stdout, '%s\n', jsonencode(reply));
        fflush(stdout);
    end
end

function out = flatten(x)
    % Preserve row order of nested model records.
    if iscell(x)
        parts = cellfun(@flatten, x, 'UniformOutput', false);
        out = [parts{:}];
    else
        out = x(:)';
    end
end

function out = decode(x)
    % Parse decimal integer bits without routing through a floating integer.
    if isstruct(x)
        out = x;
        keys = fieldnames(x);
        for k = 1:numel(keys)
            out.(keys{k}) = decode(x.(keys{k}));
        end
    elseif iscell(x)
        out = cellfun(@decode, x, 'UniformOutput', false);
        if all(cellfun(@(v) isnumeric(v) && isscalar(v), out))
            out = [out{:}];
        end
    else
        value = uint64(0);
        for digit = x
            value = value * uint64(10) + uint64(digit - '0');
        end
        out = typecast(value, 'double');
    end
end

function out = encode(x)
    % Binary64 results stay exact through the JSON transport.
    out = arrayfun(@(v) sprintf('%lu', typecast(double(v), 'uint64')), ...
                   x, 'UniformOutput', false);
end

function [out, err] = model_eval(name, a)
    % Build a one-member model solely from the Rust-supplied input values.
    truss = startsWith(name, 'truss_') || startsWith(name, 'bar_');
    if truss
        model = [2 1 2 1 0 0 a(4) 0 0 1 a(1:2) ...
                 0 1 1 0 0 0 0 1 0 1 0 0 0 0 1 a(5) 0 0];
        solve = 'truss_solve';
    else
        model = [2 1 1 1 0 0 0 a(4) 0 0 1 a(1:3) 0 ...
                 0 1 1 1 0 0 0 1 a(5:7)];
        solve = 'frame_solve';
    end
    if strcmp(name, 'frame_mechanism')
        model = [2 1 0 1 0 0 0 a(4) 0 0 1 a(1:3) 0 1 a(5:7)];
    end
    if endsWith(name, 'imposed')
        [out, err] = ricemath.frame.truss_solve_imposed(model, a(8), [a(9) 0 0 0]);
    elseif strcmp(name, 'frame_solve_prescribed')
        [out, err] = ricemath.frame.frame_solve_prescribed(model, [a(9) 0 0 0 0 0]);
    elseif strcmp(name, 'frame_solve_with_axial')
        [out, err] = ricemath.frame.frame_solve_with_axial(model, a(8));
    elseif strcmp(name, 'frame_solve_p_delta')
        [out, err] = ricemath.frame.frame_solve_p_delta(model, 80, 1e-5, 0);
    else
        [out, err] = ricemath.frame.(solve)(model);
    end
    if ~isempty(err)
        return
    end
    n = 2 * (2 + ~truss);
    if strcmp(name, 'member_end_forces') || startsWith(name, 'bar_')
        if endsWith(name, 'imposed')
            [out, err] = ricemath.frame.(name)(model, a(8), out(1:n));
        else
            [out, err] = ricemath.frame.(name)(model, out(1:n));
        end
    else
        out = out(1:2*n);
    end
end
