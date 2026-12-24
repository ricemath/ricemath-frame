function test_uncertain()
    % TEST_UNCERTAIN  Measured inputs: value bits, exact inputs, errors and the near_limit warning.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given exact inputs, when fef_uniform runs with structs, then the value has the plain bits
%! % and std_dev is 0.
%! plain = ricemath_frame_call('fef_uniform', -10, 4);
%! r = ricemath_frame_uncertain('fef_uniform', struct('value', -10, 'std_dev', 0), 4);
%! assert(isequal(r.value(:), plain(:)));
%! assert(all(r.std_dev(:) == 0));

%!test
%! % Given a negative std_dev, when the function runs, then the error report names std_dev.
%! [r, err] = ricemath_frame_uncertain('fef_uniform', struct('value', -10, 'std_dev', -1), 4);
%! assert(isempty(r));
%! assert(~isempty(strfind(err.message, 'std_dev')));

%!test
%! % Given an array of structs, when the function runs, then it is an error.
%! try
%!   ricemath_frame_uncertain('fef_uniform', struct('value', {1, 2}, 'std_dev', {0, 0}), 4);
%!   assert(false);
%! catch e
%!   assert(strcmp(e.identifier, 'ricemath:frame:invalid_input'));
%! end

%!test
%! % Given tests/data/uncertain_reference.tsv, when the uncertain calls run with std_dev 0 and
%! % std_dev above 0, then value bits, gradient and std_dev agree with the reference.
%! folder = fileparts(which('test_uncertain'));
%! table = fullfile(folder, '..', '..', 'tests', 'data', 'uncertain_reference.tsv');
%! lines = strsplit(fileread(table), "\n");
%! keys = {};
%! rows = {};
%! for n = 1:numel(lines)
%!   if isempty(lines{n}) || lines{n}(1) == '#'
%!     continue
%!   end
%!   f = strsplit(lines{n}, "\t");
%!   key = [f{1} "\t" f{2}];
%!   at = find(strcmp(keys, key));
%!   if isempty(at)
%!     keys{end + 1} = key;
%!     rows{end + 1} = zeros(0, 3);
%!     at = numel(keys);
%!   end
%!   rows{at}(end + 1, :) = [str2double(f{3}), str2double(f{4}), str2double(f{5})];
%! end
%! assert(numel(keys) >= 8);
%! for k = 1:numel(keys)
%!   f = strsplit(keys{k}, "\t");
%!   x = str2double(strsplit(f{2}, ','));
%!   plain = ricemath_frame_call(f{1}, num2cell(x){:});
%!   for factor = [0, 1e-6]
%!     args = cell(1, numel(x));
%!     for j = 1:numel(x)
%!       args{j} = struct('value', x(j), 'std_dev', abs(x(j)) * factor);
%!     end
%!     r = ricemath_frame_uncertain(f{1}, args{:});
%!     assert(isequal(r.value(:), plain(:)));
%!     want_var = zeros(numel(r.value), 1);
%!     for m = 1:size(rows{k}, 1)
%!       o = rows{k}(m, 1) + 1;
%!       i = rows{k}(m, 2) + 1;
%!       want = rows{k}(m, 3);
%!       got = r.gradient(o, i);
%!       if want == 0
%!         assert(abs(got) <= 1e-12, sprintf('%s out %d in %d', f{1}, o, i));
%!       else
%!         assert(abs((got - want) / want) <= 1e-9, sprintf('%s out %d in %d', f{1}, o, i));
%!       end
%!       want_var(o) = want_var(o) + (want * abs(x(i)) * factor)^2;
%!     end
%!     for o = unique(rows{k}(:, 1))' + 1
%!       want = sqrt(want_var(o));
%!       if want == 0
%!         assert(r.std_dev(o) == 0);
%!       else
%!         assert(abs((r.std_dev(o) - want) / want) <= 1e-9, sprintf('%s out %d std_dev', f{1}, o));
%!       end
%!     end
%!   end
%! end

%!test
%! % Given fef_point with a = 4.9, std_dev 0.1 and L 5, when it runs, then the full result and
%! % a near_limit warning come back.
%! lastwarn('');
%! r = ricemath_frame_uncertain('fef_point', 10, struct('value', 4.9, 'std_dev', 0.1), 5);
%! [~, id] = lastwarn();
%! assert(strcmp(id, 'ricemath:frame:near_limit'));
%! assert(numel(r.warnings) == 1);
%! assert(~isempty(r.value));
