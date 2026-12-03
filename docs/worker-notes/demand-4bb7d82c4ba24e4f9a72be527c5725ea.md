Port the five Rust frame functions into two new Go files, keeping Rust validation and arithmetic order.
Write Go fixture replay and behavior tests before implementation, including P-delta fixtures.
Use the existing Go helpers and no new dependencies; run focused race tests and the project gate.
Only the two task Go files and this required worker record will be written.
- 2026-12-03T04:59:30Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-4bb7d82c4ba24e4f9a72be527c5725ea.md, go/frame_fns_test.go.
Tests now cover fixture replays, portal equilibrium, cantilever, slice errors, settlements, and P-delta properties; the initial run is expected to fail on missing exported functions.
Initial tests failed on all five missing functions. After the port, focused tests pass: 270 main rows per type and 26 P-delta rows per type, plus every requested Rust property port. Checking lint and adding validation-order edge cases next.
Lint exposed a contract conflict: four required FrameSolve names violate revive's package-stutter check; the packet forbids nolint and changing the baseline/configuration. Other lint findings were corrected; preserving the requested API while gathering final race and gate results for an owner decision.
The gate passed Rust, C, formatting, build and vet, then staticcheck hit a read-only cache outside the checkout. Rerunning with writable tool caches; standalone lint reports only the four required API names.
Final: all Go tests pass with the race detector (2.434 s); no requested Rust property ports were omitted. With writable caches the gate stops only on four revive API-name findings. NEEDS_OWNER.json records the required naming decision; no lint suppression, configuration change, git write, push or publish was made.
