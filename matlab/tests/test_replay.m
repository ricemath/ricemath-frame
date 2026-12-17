function test_replay()
    % TEST_REPLAY  Replay every native R record through the public namespace wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FRAME_RESULTS');
    assert(~isempty(path), 'RICEMATH_FRAME_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), "\n");
    source = fileread('wasm/src/lib.rs');
    source = source(strfind(source, 'pub const FUNCTION_NAMES'):end);
    stop = strfind(source, '];');
    names = regexp(source(1:stop(1)), 'c"([^"]+)"', 'tokens');
    table = fileread('matlab/generated/ricemath_frame_mex_table.h');
    sizes = cell(size(names));
    for j = 1:numel(names)
        pattern = ['\{"' names{j}{1} '"[^\n]+\{([^}]+)\}'];
        match = regexp(table, pattern, 'tokens');
        if ~isempty(match)
            sizes{j} = sscanf(regexprep(match{1}{1}, '[U,]', ' '), '%d')';
        end
    end
    seen = false(2, numel(names));
    count = 0;
    differences = 0;
    ending = [];
    started = tic();
    for k = 1:numel(lines)
        if strncmp(lines{k}, 'END ', 4)
            assert(isempty(ending) && k == numel(lines), 'END must occur once, last');
            ending = str2double(lines{k}(5:end));
            continue
        end
        f = strsplit(lines{k}, "\t");
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'invalid R record');
        j = str2double(f{3}) + 1;
        name = names{j}{1};
        precision = 1 + strcmp(f{2}, 'f32');
        assert(any(strcmp(f{2}, {'f64', 'f32'})));
        seen(precision, j) = true;
        count = count + 1;
        try
            args = replay_args(name, unhex(f{5}), sizes{j});
            if precision == 2
                args = cellfun(@single, args, 'UniformOutput', false);
            end
            [got, err] = ricemath.frame.(name)(args{:});
            compare_record(name, got, err, f);
        catch difference
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d, %s: %s\n', k, name, difference.message);
            end
        end
    end
    assert(isscalar(ending) && count == ending, 'record count differs from END');
    % Check functions without native R records separately, including the fixed exports.
    % The 3-D functions (44 to 48) have no native R records; capi/ and wasm/ tests compare them.
    % The inclined and band functions (49 to 54) have no native R records; test_x44 and capi/ check them.
    assert(all(all(seen(:, setdiff(1:numel(names), [20 21 44:54])))), 'missing bound function');
    probe_checks();
    fprintf('Octave replay: %d R lines, %d differences, %.3f seconds\n', ...
            count, differences, toc(started));
    assert(differences == 0, '%d replay differences', differences);
end

function values = unhex(text)
    % A dash denotes no values, including error results, and is never decoded as hex.
    if strcmp(text, '-')
        values = zeros(0, 1);
        return
    end
    assert(~isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once')));
    values = hex2num(reshape(text(text ~= ','), 16, [])')(:);
end

function args = replay_args(name, a, sizes)
    if ~isempty(sizes)
        assert(sum(sizes) == numel(a));
        args = mat2cell(a, sizes);
    elseif strcmp(name, 'work_len')
        args = {a};
    elseif strcmp(name, 'ldlt_solve')
        args = {a(2:1 + a(1)), a(2 + a(1):end)};
    elseif strcmp(name, 'check_slices')
        args = {a(1), a(2), a(3), numel(a) - 3 - a(2) - a(3)};
    else
        args = model_args(name, a);
    end
end

function args = model_args(name, a)
    truss = strncmp(name, 'truss', 5) || strncmp(name, 'bar_', 4);
    widths = [2 6 7 4 7];
    if truss
        widths = [2 4 7 4];
    end
    groups = numel(widths);
    last = groups + sum(a(1:groups)' .* widths);
    args = {a(1:last)};
    tail = a(last + 1:end);
    if strcmp(name, 'truss_solve_imposed') || strcmp(name, 'bar_forces_imposed')
        args = {args{1}, tail(2:1 + tail(1)), tail(2 + tail(1):end)};
    elseif strcmp(name, 'frame_solve_p_delta')
        args = {args{1}, tail(1), tail(2), zeros(a(2), 1)};
    elseif ~isempty(tail)
        args{2} = tail;
    end
end

function compare_record(name, got, err, f)
    code = 0;
    field = '-';
    if ~isempty(err)
        code = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
        assert(isempty(got));
    end
    assert(code, str2double(f{7}));
    assert(field, f{8});
    if strcmp(name, 'check_slices') && isempty(err)
        % C returns the checked count; the Rust unit result has no numeric entries.
        got = [];
    end
    want = unhex(f{6});
    assert(typecast(double(got(:)), 'uint64'), typecast(want(:), 'uint64'));
end

function probe_checks()
    for cls = {'double', 'single'}
        truss = cast(zeros(4, 1), cls{1});
        frame = cast(zeros(5, 1), cls{1});
        [n, err] = ricemath.frame.truss_check(truss);
        assert(n, cast(0, cls{1}));
        assert(isempty(err));
        [n, err] = ricemath.frame.frame_check(frame);
        assert(n, cast(0, cls{1}));
        assert(isempty(err));
        [kind, err] = ricemath.frame.error_kind(cast(513, cls{1}));
        assert(kind, cast(1, cls{1}));
        assert(isempty(err));
    end
    assert(ischar(ricemath.frame.version()));
end

%!test
%! % Given native results, all records agree in status, bits, and detail field.
%! test_replay();
%!test
%! % Given no results path, replay fails with a message naming the variable.
%! previous = getenv('RICEMATH_FRAME_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_FRAME_RESULTS', '');
%!   caught = false;
%!   try
%!     test_replay();
%!   catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, 'RICEMATH_FRAME_RESULTS')));
%!   end
%!   assert(caught);
%! unwind_protect_cleanup
%!   setenv('RICEMATH_FRAME_RESULTS', previous);
%! end_unwind_protect
