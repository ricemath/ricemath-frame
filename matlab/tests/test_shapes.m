function test_shapes()
    % TEST_SHAPES  Slice wrappers compared with one native Rust fixture_results run.
    % Expected bits are read from RICEMATH_FRAME_RESULTS, never typed by hand.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function values = unhex(text)
%!  if strcmp(text, '-')
%!    values = zeros(0, 1);
%!  else
%!    bytes = uint8(hex2dec(reshape(text(text ~= ','), 2, [])'));
%!    values = typecast(reshape(flipud(reshape(bytes, 8, [])), [], 1), 'double')(:);
%!  end
%!endfunction
%!function args = slice_args(name, a)
%!  if strcmp(name, 'ldlt_solve')
%!    args = {a(2:1+a(1)), a(2+a(1):end)};
%!  elseif strcmp(name, 'check_slices')
%!    args = {a(1), a(2), a(3), numel(a)-3-a(2)-a(3)};
%!  else
%!    truss = strncmp(name, 'truss', 5) || strncmp(name, 'bar_', 4);
%!    widths = [2 6 7 4 7];
%!    groups = 5;
%!    if truss
%!      widths = [2 4 7 4];
%!      groups = 4;
%!    end
%!    last = groups + sum(a(1:groups)' .* widths);
%!    args = {a(1:last)};
%!    tail = a(last+1:end);
%!    if strcmp(name, 'truss_solve_imposed') || strcmp(name, 'bar_forces_imposed')
%!      args = {args{1}, tail(2:1+tail(1)), tail(2+tail(1):end)};
%!    elseif strcmp(name, 'frame_solve_p_delta')
%!      args = {args{1}, tail(1), tail(2), zeros(a(2), 1)};
%!    elseif ~isempty(tail)
%!      args{2} = tail;
%!    end
%!  end
%!endfunction
%!test
%! names = {'ldlt_solve', 'check_slices', 'frame_solve', 'member_end_forces', ...
%!          'frame_solve_with_axial', 'frame_solve_p_delta', 'frame_solve_prescribed', ...
%!          'truss_solve', 'bar_forces', 'truss_solve_imposed', 'bar_forces_imposed'};
%! ids = [17 36 23 24 33 34 35 21 22 41 42];
%! lines = strsplit(fileread(getenv('RICEMATH_FRAME_RESULTS')), "\n");
%! seen = false(2, numel(names));
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if numel(f) ~= 8 || ~strcmp(f{7}, '0')
%!     continue;
%!   end
%!   j = find(ids == str2double(f{3}));
%!   precision = 1 + strcmp(f{2}, 'f32');
%!   if isempty(j) || seen(precision, j)
%!     continue;
%!   end
%!   args = slice_args(names{j}, unhex(f{5}));
%!   if precision == 2
%!     args = cellfun(@single, args, 'UniformOutput', false);
%!   end
%!   got = ricemath.frame.(names{j})(args{:});
%!   assert(class(got), class(args{1}));
%!   want = unhex(f{6});
%!   if strcmp(names{j}, 'check_slices')
%!     want = args{1};
%!   end
%!   assert(size(got), [numel(want), 1]);
%!   assert(typecast(double(got(:)), 'uint64'), typecast(double(want(:)), 'uint64'));
%!   bad = args;
%!   bad{1} = [];
%!   if j == 2; bad{1} = 1; end
%!   try
%!     ricemath.frame.(names{j})(bad{:});
%!     error('missing length error');
%!   catch err
%!     assert(err.identifier, 'ricemath:frame:invalid_input');
%!   end
%!   % Given a valid model, a slice of the wrong length must also be rejected.
%!   if numel(args) > 1 && j ~= 2
%!     bad = args;
%!     bad{end} = [bad{end}(:); cast(0, class(args{1}))];
%!     try
%!       ricemath.frame.(names{j})(bad{:});
%!       error('missing slice length error');
%!     catch err
%!       assert(err.identifier, 'ricemath:frame:invalid_input');
%!     end
%!   end
%!   seen(precision, j) = true;
%! end
%! assert(all(seen(:)));
%!error id=ricemath:frame:invalid_input ricemath.frame.ldlt_solve([], 1)
%!error id=ricemath:frame:invalid_input ricemath.frame.check_slices(2, 0, 2, 2)
%!test
%! assert(isempty(ricemath.frame.ldlt_solve([], [])));
%! assert(isempty(ricemath.frame.frame_solve(zeros(5, 1))));
%! assert(isempty(ricemath.frame.truss_solve(zeros(4, 1))));
%! assert(isempty(ricemath.frame.member_end_forces(zeros(5, 1), [])));
%! assert(isempty(ricemath.frame.bar_forces(zeros(4, 1), [])));
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(isempty(skipped));

%!test
%! % Given a matrix in place of a slice, reject it before calling C.
%! for single_input = [false true]
%!   a = eye(2);
%!   b = [1; 2];
%!   if single_input; a = single(a); b = single(b); end
%!   try
%!     ricemath.frame.ldlt_solve(a, b);
%!     error('missing vector error');
%!   catch err
%!     assert(err.identifier, 'ricemath:frame:invalid_input');
%!   end
%! end
