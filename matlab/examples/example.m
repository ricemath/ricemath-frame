% EXAMPLE  Plane mechanics with test numbers in a consistent set of units.
% Copyright (c) 2026 Kevin J. Rice
k = ricemath.frame.frame_local_stiffness(100, 2, 4, 2);
fprintf('axial stiffness %.12g\n', k(1));
f = ricemath.frame.fef_uniform(10, 4);
fprintf('fixed-end forces %.12g %.12g %.12g %.12g %.12g %.12g\n', f);
q = ricemath.frame.section_forces(f, 10, 0, 4, 2);
fprintf('section forces %.12g %.12g %.12g\n', q);
p = ricemath.frame.local_load(single(0), single(-10), single([0; 0]), single([3; 4]));
fprintf('local load %.12g %.12g\n', p);
[out, err] = ricemath.frame.fef_uniform(1, 0);
fprintf('error %.12g %s %s empty %.12g\n', err.status, err.kind_name, err.field, isempty(out));
