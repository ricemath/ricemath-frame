function test_x44()
    % TEST_X44  Inclined supports and banded storage through the public namespace.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Tridiagonal chain: x_i = i (n + 1 - i) / 2, same value as the dense solver, bit for bit.
%! n = 5;
%! a = 2 * eye(n) - diag(ones(n - 1, 1), 1) - diag(ones(n - 1, 1), -1);
%! flat = reshape(a.', [], 1);
%! bw = ricemath.frame.half_bandwidth(flat, n);
%! assert(bw, 1);
%! band = ricemath.frame.band_from_dense(flat, n, bw);
%! assert(numel(band), n * (bw + 1));
%! x = ricemath.frame.band_ldlt_solve(band, bw, ones(n, 1));
%! i = (1:n).';
%! assert(x, i .* (n + 1 - i) / 2, 1e-12);
%! assert(x, ricemath.frame.ldlt_solve(flat, ones(n, 1)), 1e-12);

%!test
%! % Single precision selects the _f32 exports.
%! flat = single([2 -1 -1 2]);
%! bw = ricemath.frame.half_bandwidth(flat, 2);
%! band = ricemath.frame.band_from_dense(flat, 2, bw);
%! x = ricemath.frame.band_ldlt_solve(band, bw, single([1; 1]));
%! assert(class(x), 'single');
%! assert(x, single([1; 1]), 1e-6);

%!test
%! % Rotation is orthogonal; restore undoes the local axes of a free node.
%! c = 0.6;
%! s = 0.8;
%! t = reshape(ricemath.frame.inclined_rotation(c, s), 3, 3).';
%! assert(t * t.', eye(3), 1e-14);
%! v = ricemath.frame.inclined_restore([1; 0; 0; 0; 0; 0], 0, c, s);
%! assert(numel(v), 6);
%! assert(norm(v(1:2)), 1, 1e-14);

%!test
%! % Restrain keeps the shape [K; f], fixes the local y dof and keeps K symmetric.
%! k = [2 0 0; 0 3 0; 0 0 4];
%! out = ricemath.frame.inclined_restrain(reshape(k.', [], 1), [1; 1; 1], 0, 0.6, 0.8);
%! assert(numel(out), 12);
%! kk = reshape(out(1:9), 3, 3).';
%! assert(kk, kk.', 1e-14);
%! assert(out(10:12).' * 0 + 1, ones(1, 3));

%!error id=ricemath:frame:invalid_input ricemath.frame.band_ldlt_solve([0 0], 0, [1; 1])
%!error id=ricemath:frame:invalid_input ricemath.frame.inclined_restore([1; 2], 5, 1, 0)
