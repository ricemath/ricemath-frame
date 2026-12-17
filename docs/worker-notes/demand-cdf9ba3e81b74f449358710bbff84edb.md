MATLAB and Office.js already bind the five exported 3-D functions; the XLL binds none.
Plan: add the five to excel-xll (harness compares bits with the C library), add matlab/tests/test_frame3d.m,
and record in docs/expansion that solve, solve_p_delta_gs and member_end_forces have no C or wasm export.
- 2026-12-17T05:25:59Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-cdf9ba3e81b74f449358710bbff84edb.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/frame3d.h, excel-xll/tests/harness.c, excel-xll/tests/replay.c, matlab/tests/test_frame3d.m.
- 2026-12-17T05:27:01Z launcher: no commit for 62 s; 275 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-cdf9ba3e81b74f449358710bbff84edb.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/frame3d.h, excel-xll/tests/harness.c, excel-xll/tests/replay.c, matlab/tests/test_frame3d.m.
