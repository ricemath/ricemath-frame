MATLAB and Office.js already bind the five exported 3-D functions; the XLL binds none.
Plan: add the five to excel-xll (harness compares bits with the C library), add matlab/tests/test_frame3d.m,
and record in docs/expansion that solve, solve_p_delta_gs and member_end_forces have no C or wasm export.
