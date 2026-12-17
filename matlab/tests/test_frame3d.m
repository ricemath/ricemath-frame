function test_frame3d()
    % TEST_FRAME3D  Check the 3-D wrappers against closed forms of beam, bar and shaft theory.
    % The same references are in tests/frame3d.rs; every value below is exact in binary.
    % Copyright (c) 2026 Kevin J. Rice
    for cls = {'double', 'single'}
        num = @(v) cast(v, cls{1});
        [r, err] = ricemath.frame.frame3d_rotation(num([0; 0; 0]), num([4; 0; 0]), num([0; 0; 1]));
        assert(isempty(err));
        assert(isequal(r(:), num([1; 0; 0; 0; 0; 1; 0; -1; 0])));
        section = {num(8), num(4), num(2), num(3), num(5), num(6), num(2)};
        [k, err] = ricemath.frame.frame3d_local_stiffness(section{:});
        assert(isempty(err));
        assert(numel(k), 144);
        k = reshape(k, 12, 12)';
        % EA/L, 12 E Iz/L^3, 12 E Iy/L^3, GJ/L, 4 E Iy/L, 4 E Iz/L.
        assert(isequal(diag(k(1:6, 1:6)), num([8; 60; 36; 12; 48; 80])));
        assert(isequal(k, k'));
        % A member along global x with up = z has local y = z and local z = -y.
        [g, err] = ricemath.frame.frame3d_global_stiffness(section{1:6}, num([0; 0; 0]), ...
                                                           num([2; 0; 0]), num([0; 0; 1]));
        assert(isempty(err));
        g = reshape(g, 12, 12)';
        assert(isequal(diag(g(1:6, 1:6)), num([8; 36; 60; 12; 80; 48])));
        [v, err] = ricemath.frame.frame3d_amplify_p_delta_af(num(3), num(1), num(4));
        assert(isempty(err));
        assert(v, num(4));
        [c, err] = ricemath.frame.frame3d_combine(num([2; -1]), num([1; 2; 3; 5]));
        assert(isempty(err));
        assert(isequal(c(:), num([-1; -1])));
        [c, err] = ricemath.frame.frame3d_local_stiffness(section{1:6}, num(0));
        assert(~isempty(err));
        assert(isempty(c));
    end
end

%!test
%! % Given exact inputs, the 3-D functions return the closed-form values in both precisions.
%! test_frame3d();
