function test_uncertain()
    % TEST_UNCERTAIN  Measured inputs: value bits, exact inputs, errors and the near_limit warning.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given exact inputs, when fef_uniform runs with structs, then the value has the plain bits and std_dev is 0.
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
