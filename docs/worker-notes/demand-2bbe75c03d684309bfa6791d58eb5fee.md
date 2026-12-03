Implement the Python fixture replay tests using the existing Rust result stream and Python API.
Read repository rules and replay layouts before adding the single test module.
Verify missing-environment failure, full fixture replay, configured ruff checks, and the project gate.
Keep changes within the authorized test scope except this required worker record.
Confirmed all 41 replay functions already have Python/C bindings; decoding must preserve f64-encoded f32 results and reconstruct caller-owned solver buffers.
Added independent replay decoding, all-function mapping, per-call comparison, and strict END/coverage checks; building the native library and result stream for focused tests.
Confirmed both replay tests fail explicitly with RICEMATH_FRAME_RESULTS unset (0.11 s); configured Python ruff check and format checks pass.
Full replay ran 8158 rows in 2.40 s and exposed four truss_solve_imposed prescribed-error status mismatches (C 1025 versus native 769); checking provenance of argument positions before proceeding.
Confirmed the mismatch is outside test scope: C counts strain_len when locating prescribed (fourth C argument), while wasm/src/lib.rs omits slice lengths (third argument). Running the required gate and full Python suite without masking the difference.
Full Python suite: 151 passed, 1 failed in 6.45 s, solely the four exact status mismatches; negative controls confirm changed bits, status, and field are rejected. Recorded the protected-path decision in NEEDS_OWNER.json; gate still running.
Gate has passed format, clippy, lint, core/C/WebAssembly workspace tests so far; the new replay module is 236 lines and diff whitespace checks pass. Waiting for remaining gate stages to establish the final result.
Gate also passed no_std host tests and validation-report comparison; no implementation or fixture files changed. Remaining blocker remains the protected WebAssembly error-code mapping.
First gate run stopped in Go staticcheck because its default cache is read-only. Retrying with XDG_CACHE_HOME under target/ to avoid any repository change and reach the Python replay stage.
Gate retry has reached Go staticcheck with a writable target cache; all preceding stages passed again. Exact replay and missing-environment verification are complete; waiting on gate termination.
- 2026-12-03T15:33:04Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-2bbe75c03d684309bfa6791d58eb5fee.md, python/tests/test_replay.py.
Writable-cache retry passed Go staticcheck/golangci-lint and race tests; cross builds are now running. The owner decision is needed because the only identified code correction is in protected wasm/src/lib.rs.
Cross-build gate stage is still running without output; keeping exact replay assertions unchanged. Focused replay duration remains 2.40 s for 8158 rows; full pytest duration was 6.45 s.
Final: gate retry passed all stages through WebAssembly replay (8158 equal-bit rows), then failed Python replay on the four existing prescribed-status mismatches; pytest reported 151 passed, 1 failed in 4.75 s. Owner authorization to correct wasm/src/lib.rs is required, recorded in NEEDS_OWNER.json; no protected implementation files were changed.
Launcher commit summary: add Python replay of 8158 native rows; focused pytest 2.40 s, gate pytest 4.75 s; exact status mismatch blocks GATE GREEN.
