Implement the four-function native Excel XLL, own ABI declarations, and registration harness.
Read repository rules and approved C API sources before writing code; use no network or SDK.
Write the harness first, then add implementation and all gate steps within the named paths.
Run focused builds and the project gate; record unavailable toolchains and measured timings.
- 2026-12-04T13:38:02Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: PROVENANCE.md, docs/worker-notes/demand-fbfa650b56cf461392bcca008ecdaa1f.md, excel-xll/tests/harness.c.
Harness-first compilation failed on the missing ABI header as expected; own declarations and four X-macro UDFs now written. Windows Rust target is absent; next compile and lint the C sources independently.
All five new XLL files and gate steps are written. MinGW compilation exposed an aggregate initializer warning, now fixed; running strict static checks and the complete project gate.
Strict checks found indirect includes, comma declarations, pointer-copy diagnostics and cppcheck data-flow false positives. Reworked these without weakening lint settings; the project gate is still running.
Both C translation units pass MinGW with every required warning and -fanalyzer; cppcheck is clean. Clang include-cleaner requires direct Windows subheaders, now added; registration checks also verify procedure and help text.
The gate passed Rust/std/no_std and C tests, then staticcheck could not write its external cache in this sandbox. Rerunning with XDG_CACHE_HOME inside target/cache, without changing existing gate steps.
Added one helper per UDF shape and direct Windows API includes for strict include-cleaner. Fresh/kept Wine timings cannot be measured without the Windows Rust target; no target installation or network access attempted.
Final focused checks pass: MinGW -Werror/-fanalyzer, clang-tidy with all required checks, and cppcheck. The complete gate rerun is still running with its cache in the workspace.
All requested static checks are clean with no lint exceptions. Waiting for the full gate; Windows link/Wine execution remains unavailable because x86_64-pc-windows-gnu is not installed.
The isolated XLL gate suffix verifies all four SKIPPED messages and ends GATE GREEN on this host. No named C signature changes were needed; full gate remains in progress.
Completed: XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh exited 0 with last line GATE GREEN; required C warning checks, clang-tidy and cppcheck also pass independently. Windows linking and the Wine harness (fresh/kept timings) are unrun because the Rust Windows target is absent. Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04). No signature/error/behaviour changes to the four named C exports were required; no git write attempted.
