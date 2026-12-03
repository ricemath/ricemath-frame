Implement the part 3 Perl functions using the existing binding conventions and C detail errors.
Read PLAN.md and approved repository sources before implementation.
Write failing Perl coverage first, capture expected bits from the Rust core, and check the project gate.
Keep edits within the authorized binding and missing-export exceptions; do not change fixtures.
- 2026-12-03T15:47:21Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-78e375cb47f54a3daa5e7bf885ddeb73.md.

Base part 3 tests fail on missing exports; all C symbols already exist. Implementing table entries and native model packing next.

Added all table entries and POD; native model records and slice calls now implemented. Preparing focused bit replay.

Focused Perl suite passes 1,988 assertions. Full gate running; checking Perl formatting and complexity in parallel.

Perlcritic found two complexity counts; split array/model dispatch and kept part 2 replay on its original name set. Applied perltidy formatting.

Added boundary tests for short work, zero-index instability, empty models, preserved errors and malformed records. Core bit replay remains green.
- 2026-12-03T15:52:35Z launcher: no commit for 60 s; 404 s elapsed. Files changed so far: docs/worker-notes/demand-78e375cb47f54a3daa5e7bf885ddeb73.md, perl/MANIFEST, perl/lib/Math/RiceMath/Frame.pm, perl/lib/Math/RiceMath/Frame/FFI.pm, perl/t/00-dist.t, perl/t/02-part2.t, perl/t/03-part3.t.
Perl suite and Perlcritic pass; gate progressed from compilation into passing Rust integration tests. No additional source changes needed.
Default-feature Rust tests and validation report comparison passed; gate is running no_std and remaining binding checks.
no_std tests and doctests passed. Documentation and the remaining language checks are in progress.
Gate stopped at staticcheck because its default home cache is read-only. Rerunning with XDG_CACHE_HOME under ignored target/; repository settings are unchanged.
Gate rerun uses a writable process-local cache and is progressing through the required checks.
Gate rerun passed Rust and C checks and reached Go static analysis with its writable cache.
Go static analysis passed with zero issues; race-build step failed because the filesystem is full. Checking disposable artifacts from this run before retrying.
The full device is /tmp, while the checkout has ample capacity. Retry uses TMPDIR and GOCACHE under target/ without deleting shared files.
Gate retry is running with workspace-backed temporary storage and caches to avoid the full shared /tmp.
Workspace-backed gate run passed Rust and C checks and is rebuilding the Go tools and tests.
Go formatting and static analysis passed; the race-test build is now using checkout storage.
Go race tests and benchmarks passed; cross builds and final language checks remain.
Go cross builds passed; WebAssembly and Node replay checks are running.
COMPLETE: full tools/gate.sh exited 0 and ended GATE GREEN; Perl suite passed 2,006 assertions. Used only workspace-backed cache/temp environment overrides; no fixtures or core code changed.
