I will inspect the retained XLL implementation and reproduce the reported gate failure.
I will preserve the work packet scope and existing acceptance criteria.
I will fix the supported cause, run focused checks, and run the full project gate.
The retained implementation includes all five XLL files and the four gate steps; reproducing the full gate to identify the reported Node failure.
Found existing dispatch.test.ts executes the gate tail with have() stubbed; have_xll bypassed it and attempted a real build with J unset. Changed only the XLL helper to use have().
Focused regression confirms original helper exits 1 with J unbound; corrected helper exits 0 with four XLL SKIPPED lines and final GATE GREEN. Shell syntax check passes.
Full executable gate is running after the focused regression; waiting for existing language checks and XLL build/harness results.
Gate passed workspace tests and validation report comparison; monitoring no_std and remaining binding checks.
Full gate reached Go static analysis but staticcheck cache was read-only outside checkout. Rerunning with XDG_CACHE_HOME under target/gate-cache; no existing gate step changed.
Gate rerun uses a writable local tool cache; monitoring the existing checks before the XLL stages.
Writable-cache rerun passed Go static analysis with zero issues; continuing race tests, cross builds, and binding validation.
Go race tests and benchmarks passed; monitoring cross-platform builds and the binding stages.
All 46 Excel Node tests passed, including dispatch gate-input regression; XLL windows-gnu static library built successfully, now validating cross build and harness.
XLL cross build and both C analyzers passed. Wine cannot write /run/user/1000/wine in sandbox; setting XDG_RUNTIME_DIR to target/xll/runtime for harness and final gate.
Final: changed only XLL have_xll compiler detection to reuse have(); original regression failed with J unbound, corrected missing-tools probe and all 46 Excel tests pass. Full gate passed XLL cross build, clang-tidy and cppcheck, but Wine harness is blocked because wineserver requires read-only /run/user/1000/wine. XDG_RUNTIME_DIR and TMPDIR do not relocate it. No further code remains; Wine fresh/kept-prefix timings cannot be measured in this sandbox.
