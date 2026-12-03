Port the thermal and truss Go APIs with Rust operation order and errors.
Write failing Go tests, then implement only the four assigned Go files.
Replay generated fixtures for both float types and run the declared gate.
Keep the base branch and leave commits to the launcher.
The merged head already contains all five ports and most tests; checking Rust parity and running focused race tests.
Focused race tests pass: 178 f64 rows, 157 f32 rows, and 12 imposed rows per type. Added missing imposed properties and negative-zero equivalence; tightened bound checks.
Extended focused race tests pass; full gate is running. Ported all requested Rust properties and compacted slice-error cases into a table.
Gate passed fixture, spec, lint and formatting checks; Rust test builds are in progress. All requested property ports fit within the row budget.
Rust workspace tests and documentation examples pass. Found one Rust parity gap: imposed-force overflow currently overwrites output before validating it; a regression test is running.
Regression failed as expected with out=[-Inf]; BarForcesImposed now validates before assignment. Projection error tests already exist from the earlier row, so avoided duplicating them.
Focused race tests pass after the overflow fix; golangci-lint reports zero issues. Gate passed Rust std/no_std tests, docs, microcontroller build and C smoke tests.
Gate stopped at staticcheck because its default cache is read-only. Rerunning the unchanged gate with tool caches under /tmp.
Gate rerun reached Go static analysis with writable caches; all preceding checks pass again. Final diff contains only the four assigned Go files and required worker notes.
Complete: gate exited 0 with final line GATE GREEN; all replay, property, race, lint and cross-build checks pass. No requested Rust property tests omitted.
