function test_errors()
    % TEST_ERRORS  Both output forms preserve C status and Rust error text.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, both forms expose the same detail and message.
%! for cls = {'double', 'single'}
%! calls = {@() ricemath.frame.fef_uniform(cast(1, cls{1}), cast(0, cls{1})), ...
%!          @() ricemath.frame.ldlt_solve(cast(0, cls{1}), cast(1, cls{1})), ...
%!          @() ricemath.frame.fef_uniform(realmax(cls{1}), cast(2, cls{1}))};
%! codes = [513 2 3];
%! kinds = {'invalid_input', 'unstable', 'no_value'};
%! fields = {'l', '', ''};
%! messages = {'invalid input l: must be finite and greater than 0', ...
%!             'unstable: the stiffness matrix is singular at dof 0', ...
%!             'no value: a result is not a finite value of the type'};
%! for k = 1:numel(calls)
%!   [r, err] = calls{k}();
%!   assert(isempty(r));
%!   assert(err.status, codes(k));
%!   assert(err.kind_name, kinds{k});
%!   assert(err.field, fields{k});
%!   assert(err.message, messages{k});
%!   assert(err.argument, floor(codes(k) / 256) - 1);
%!   assert(isfield(err, 'index'), k == 2);
%!   if k == 2; assert(err.index, uint64(0)); end
%!   for absent = {'expected', 'found', 'expected_value', 'found_value'}
%!     assert(~isfield(err, absent{1}));
%!   end
%!   caught = false;
%!   try
%!     r = calls{k}();
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, ['ricemath:frame:' kinds{k}]);
%!     assert(thrown.message, messages{k});
%!   end
%!   assert(caught);
%! end
%! end
%!test
%! [r, err] = ricemath.frame.fef_uniform(single(1), single(2));
%! assert(class(r), 'single');
%! assert(isempty(err));
%! [r, err] = ricemath.frame.fef_uniform([1 2], [2 0]);
%! assert(isempty(r));
%! assert(err.status, 513);

%!test
%! % Given a later failed pivot, both forms retain its integer index and Display text.
%! for cls = {'double', 'single'}
%!   [r, err] = ricemath.frame.ldlt_solve(cast([1 0 0 0], cls{1}), cast([1 1], cls{1}));
%!   assert(isempty(r));
%!   assert(err.status, 2);
%!   assert(err.index, uint64(1));
%!   assert(err.message, 'unstable: the stiffness matrix is singular at dof 1');
%!   caught = false;
%!   try
%!     r = ricemath.frame.ldlt_solve(cast([1 0 0 0], cls{1}), cast([1 1], cls{1}));
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, 'ricemath:frame:unstable');
%!     assert(thrown.message, err.message);
%!   end
%!   assert(caught);
%!   [r, err] = ricemath.frame.fef_uniform(cast(1, cls{1}), cast(2, cls{1}));
%!   assert(~isempty(r) && isempty(err));
%! end

%!test
%! % Given unequal slice lengths, both forms preserve the C argument position and field.
%! for cls = {'double', 'single'}
%!   [r, err] = ricemath.frame.ldlt_solve(cast([], cls{1}), cast(1, cls{1}));
%!   assert(isempty(r));
%!   assert(err.status, 257);
%!   assert(err.argument, 0);
%!   assert(err.field, 'a');
%!   assert(err.reason, 'must hold at least n * n values');
%!   assert(err.message, 'invalid input a: must hold at least n * n values');
%!   caught = false;
%!   try
%!     r = ricemath.frame.ldlt_solve(cast([], cls{1}), cast(1, cls{1}));
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, 'ricemath:frame:invalid_input');
%!     assert(thrown.message, err.message);
%!   end
%!   assert(caught);
%! end
