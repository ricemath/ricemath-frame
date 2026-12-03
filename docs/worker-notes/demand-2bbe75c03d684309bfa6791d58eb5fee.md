Implement the Python fixture replay tests using the existing Rust result stream and Python API.
Read repository rules and replay layouts before adding the single test module.
Verify missing-environment failure, full fixture replay, configured ruff checks, and the project gate.
Keep changes within the authorized test scope except this required worker record.
Confirmed all 41 replay functions already have Python/C bindings; decoding must preserve f64-encoded f32 results and reconstruct caller-owned solver buffers.
Added independent replay decoding, all-function mapping, per-call comparison, and strict END/coverage checks; building the native library and result stream for focused tests.
