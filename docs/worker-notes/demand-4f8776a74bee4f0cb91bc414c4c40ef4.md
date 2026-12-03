Inspect the existing projection and release Go ports against their Rust sources.
Keep all fixture replays and property tests within the approved 800-line limit.
Change only the four task Go files and this required worker note.
Run focused race tests and the declared project gate; leave git writes to the launcher.
Existing ports total 400 lines; fixture replays exist but Rust property ports and strict data replay checks are missing. CodeGraph index contains no symbols; using local source reads.
Baseline focused race tests pass. Added all release, spring-limit, and Timoshenko Rust property ports; hardened data replays against malformed/unknown rows and NaN. Actual generated data totals are 60 spring and 854 Timoshenko rows per type, including errors.
Focused race tests pass with all Rust property ports retained; expanded both-precision error-order coverage and documented exported formulas/units. Preparing full gate without changes to fixtures or shared helpers.
All four task files total 714 lines after formatting; no requested property tests omitted. Gate passed fixture/spec/docs checks, Rust lint, C lint and Python lint; Rust test builds are in progress.
Gate passed Rust tests in std/no_std modes, validation report comparison, documentation, embedded builds, C checks and Go build/vet/formatters; Go static analysis is running before race tests and cross builds.
Gate stopped at staticcheck because its home cache is read-only. Re-running the same declared gate with XDG_CACHE_HOME in /tmp; no repository config or lint exceptions changed.
Writable-cache gate reached Go lint and found an existing dynamic fixture-read warning and a new builtin-name shadow. Cleaning the fixture path and renaming the numeric limit; rechecking lint before full gate.
Go lint now reports zero issues after fixture-path cleaning and test variable rename. Re-running the complete declared gate with the writable cache; all requested tests and replays remain within 714 task-file lines.
Full gate now passes Go lint with zero issues and all race tests (package 1.467 s); final cross builds remain.
Complete: declared gate exited 0 with final line GATE GREEN using XDG_CACHE_HOME=/tmp/frame-go-4-cache. All requested ports/replays/property tests retained; task Go files total 714 lines; no fixture/shared-helper changes or manual git writes.
