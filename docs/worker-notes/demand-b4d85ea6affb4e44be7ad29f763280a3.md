Continue the existing mutation-test implementation and preserve its acceptance criteria.
Read repository rules and retained tests, then reproduce the reported gate failure.
Fix only authorized test/document paths and verify focused tests plus the complete gate.
Keep production behavior, fixtures, dependencies, and the task plan unchanged.
Read the repository rules and existing regression coverage; started the unchanged gate and focused Rust tests to reproduce the retained failure before changing tests.
All five focused integration tests and the private signed-zero unit test pass in 0.00 seconds. Confirmed cargo-mutants 27.1.0 is available and started a scan of exactly the 30 supplied mutations with two CPU-limited workers.
The unchanged gate has passed fixture/spec checks, formatting, linting, and the C build; workspace tests are still compiling. Mutation selection contains exactly 30 cases; no production edits are needed so far.
Removed stale mutation-label bookkeeping from the report; locations now match the current source directly. The gate workspace Rust tests pass so far, and the first confirmed survivor is the documented equivalent endpoint comparison.
