function test_part1()
  % TEST_PART1  Octave tests of the MEX gateway and wrappers; run by run_tests.
  %   run_tests()
  % Expected bits come from one native Rust fixture_results run (RICEMATH_FRAME_RESULTS),
  % never typed by hand. Run from the repository root.
  % Errors: none.
  % Copyright (c) 2026 Kevin J. Rice
end

%!function [args, want] = native_record(name, sizes, precision)
%!  text = fileread('wasm/src/lib.rs');
%!  text = text(strfind(text, 'FUNCTION_NAMES'):end);
%!  text = text(1:strfind(text, '];'));
%!  names = regexp(text, 'c"([^"]+)"', 'tokens');
%!  names = cellfun(@(t) t{1}, names, 'UniformOutput', false);
%!  lines = strsplit(fileread(getenv('RICEMATH_FRAME_RESULTS')), "\n");
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) == 8 && strcmp(f{2}, precision) && strcmp(f{7}, '0') ...
%!        && strcmp(names{str2double(f{3}) + 1}, name)
%!      slots = cellfun(@hex_to_double, strsplit(f{5}, ','));
%!      args = mat2cell(slots(:), sizes(:));
%!      want = cellfun(@hex_to_double, strsplit(f{6}, ','))(:);
%!      return;
%!    end
%!  end
%!  error('no record for %s', name);
%!endfunction
%!function v = hex_to_double(word)
%!  b = uint8(hex2dec(reshape(word, 2, [])'));
%!  v = typecast(b(end:-1:1)', 'double');
%!endfunction
%!function check_bits(name, sizes)
%!  [args, want] = native_record(name, sizes, 'f64');
%!  got = ricemath.frame.(name)(args{:});
%!  assert(typecast(got(:), 'uint64'), typecast(want, 'uint64'));
%!  [args, want] = native_record(name, sizes, 'f32');
%!  args = cellfun(@single, args, 'UniformOutput', false);
%!  got = ricemath.frame.(name)(args{:});
%!  assert(class(got), 'single');
%!  assert(typecast(got(:), 'uint32'), typecast(single(want), 'uint32'));
%!endfunction
%!
%!test
%! check_bits('frame_local_stiffness', [1 1 1 1]);
%!test
%! check_bits('fef_uniform', [1 1]);
%!test
%! check_bits('section_forces', [6 1 1 1 1]);
%!test
%! w = [1 2 3];
%! out = ricemath.frame.fef_uniform(w, 4);
%! assert(size(out), [6 1 3]);
%! for k = 1:3
%!   assert(out(:, 1, k), ricemath.frame.fef_uniform(w(k), 4));
%! end
%!test
%! try
%!   ricemath.frame.fef_uniform(1, -1);
%!   error('no error thrown');
%! catch err
%!   assert(err.identifier, 'ricemath:frame:invalid_input');
%! end
%!test
%! cargo = fileread('Cargo.toml');
%! tok = regexp(cargo, '^version\s*=\s*"([^"]+)"', 'tokens', 'lineanchors');
%! assert(ricemath.frame.version(), tok{1}{1});
%!test
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   path = fullfile('matlab', 'generated', '+ricemath', '+frame', [names{k} '.m']);
%!   assert(exist(path, 'file'), 2);
%! end
