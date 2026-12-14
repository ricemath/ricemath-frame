Review the existing release workflow change and repository rules.
Reduce added lines to the 400-line budget without losing release safeguards.
Run the focused Rust workflow tests and the project gate.
Found repeated Bash invocation and contract assertions in the release test; consolidate them while keeping all cases and the workflow unchanged.
Consolidated test helpers and matrix entries; adjusted the target assertion for YAML flow mappings. Running focused tests and the full gate.
All four focused workflow tests pass in 0.64 s; the gate has passed formatting, Clippy, and workflow checks.
Gate reached Go lint, then staticcheck failed on a read-only external cache. Rerun with XDG_CACHE_HOME in writable /tmp.
Writable cache resolved Go lint; staticcheck and golangci-lint pass. Gate continues through binding checks.
Gate wrapper truncated git archive output. System Git yields a valid 56-entry archive; rerun using it for the read-only archive command.
- 2026-12-14T19:04:12Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-efa28239aabe4ffd975fd1d83dab149c.md.
- 2026-12-14T19:05:12Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-efa28239aabe4ffd975fd1d83dab149c.md.
- 2026-12-14T19:06:13Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-efa28239aabe4ffd975fd1d83dab149c.md.
- 2026-12-14T19:07:13Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-efa28239aabe4ffd975fd1d83dab149c.md.
Rust, C, Go, wasm, Python, Perl, MATLAB, and Excel checks passed. XLL Wine cannot write /run/user/1000; use a writable runtime directory next.
Final: budget reduced from 441 to 386 release lines; four focused tests pass. Full gate passes through XLL lint but Wine is blocked by read-only /run/user/1000 even with XDG_RUNTIME_DIR redirected.
Final budget including notes: 400 lines. Formatting and the four focused tests pass after the last two-line reduction; Wine remains the only gate blocker.
