Implement the C replay and thread tests within the two assigned test files.
Read the fixture layout and C API, then compare complete outputs, error codes, and error details against the core.
Run focused tests, demonstrate the swapped-release mutation failure, restore it, and run the project gate.
Record counts and test durations here for the launcher commit.
- 2026-12-02T11:29:40Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-f7d44ce8816e420db89a6eefa8e756ec.md.
- 2026-12-02T11:30:42Z launcher: no commit for 62 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-f7d44ce8816e420db89a6eefa8e756ec.md.
Replay test is written; the first focused run caught nested macro expansion syntax. Corrected macro escaping and the released-fixed-end fixture argument order; rerunning before adding threads.
Both focused tests pass: replay 2449/2353 rows and 63/66 errors in 0.26 s; threads covers 1732 rows in 1.14 s. Added test-only module context for the existing test lint policy; tightening layout to the 400-line limit.
Mutation proof succeeded: swapping release codes 1 and 2 made both replay tests fail and name released_local_stiffness rows; restored capi/src/lib.rs exactly. Focused tests pass again; no C implementation fix was needed. Clippy passes and the two test files total 361 lines.
Restored-source rerun passed: replay 0.40 s and threads 1.23 s, with every required per-function count unchanged from the packet. Full project gate is running; the source and fixture files have no retained changes.
Refined decoder and comparison formatting within the limit (378 test lines); thread snapshots now also compare floating detail fields by bits. Gate workspace tests passed, including replay 0.28 s and threads 0.98 s; remaining gate checks are progressing.
Per-function f64/f32 counts: frame_local_stiffness 366/331; frame_global_stiffness 436/401; truss_global_stiffness 132/132; released_local_stiffness 578/578; released_fixed_end 122/122; fef_uniform 32/27; fef_partial_uniform 39/39; fef_point 44/44; fef_couple 31/31; fef_linear 38/38; fef_axial_uniform 19/19; fef_axial_point 43/43; fef_thermal 26/26; local_load 9/9; projected_load 11/11; section_forces 63/63; section_deflection 38/38; truss_solve 114/98; bar_forces 38/33; frame_solve 156/156; member_end_forces 114/114. No base-count differences.
