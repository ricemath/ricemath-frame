Implement the C API documentation and executable example within the seven named task files.
Read the repository plan, provenance and C API contracts before making changes.
Add error-detail smoke checks and compare static/shared example output in the gate.
Verify a deliberate expected-output mismatch fails, restore it, then run the full gate.
The launcher owns commits; record validation and timing here for its commit summary.
The initial example compile failed as expected because the source was absent; added the example, gate comparison and error-detail checks. README has no named small-truss section: reused the existing smoke-test truss and kept its current licence heading.
Wrote the API guide, model/function tables, detail layout and release notes; captured expected output directly from the built example. Next run smoke checks and static/shared comparisons, including a deliberate mismatch.
Smoke test passed; static/shared example comparison passed. Changing the first displacement from 0 to 1 caused diff failure (exit 1); restored output and rechecked. New gate step added 0.714 seconds on a warm release build.
Verified the new step with cc discovery disabled: it prints the specified SKIPPED message and reaches GATE GREEN. Full gate is running; no existing gate steps were changed.
Full gate passed fixture/spec checks, Rust clippy, C lint (including the example), sanitizer smoke and script lint; workspace tests are compiling. Cumulative change is within 400 lines and only the seven task files plus this required worker note.
STOP: all requested edits are written, but the full gate exits 101 at tests/doc_examples.rs::readme_indexes_root_functions because its exact heading list excludes the required C library heading. That file is explicitly forbidden by task scope. Wrote NEEDS_OWNER.json recommending authorization for the one-line expected-heading update; no protected test was changed. Gate did not reach GATE GREEN.
