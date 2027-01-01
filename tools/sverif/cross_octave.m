function cross_octave()
    % Fresh-point transport through the public Octave wrappers.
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
        original = args;
        model = isstruct(args{1});
        if model
            data = args{1};
            truss = isfield(data, 'bars');
            groups = {'nodes', 'members', 'supports', 'loads', 'member_loads'};
            if truss
                groups = {'nodes', 'bars', 'supports', 'loads'};
            end
            counts = [];
            packed = [];
            for k = 1:numel(groups)
                rows = {};
                if isfield(data, groups{k})
                    rows = data.(groups{k});
                end
                if isnumeric(rows)
                    rows = {rows};
                end
                counts(end + 1) = numel(rows);
                packed = [packed flatten(rows)];
            end
            n = 2 * (2 + ~truss);
            args = {[counts packed]};
            if strcmp(name, 'frame_solve_p_delta')
                args = [args original(2:3)];
            elseif endsWith(name, 'imposed')
                args = [args original(2:3)];
            elseif ~any(strcmp(name, {'truss_solve', 'frame_solve'}))
                args = [args original(2)];
            end
        end
        [out, err] = ricemath.frame.(name)(args{:});
        reply = struct();
        if ~isempty(err)
            names = {'InvalidInputError', 'UnstableError', 'NoValueError'};
            reply.error = names{mod(err.code, 256)};
        else
            changed = cell(size(original));
            if model
                if startsWith(name, 'bar_') || strcmp(name, 'member_end_forces')
                    changed{end} = encode(out(:)');
                else
                    changed{end - 1} = encode(out(1:n));
                    changed{end} = encode(out(n + 1:2 * n));
                end
                reply.result = [];
            else
                reply.result = encode(out(:)');
            end
            reply.args = changed;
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
