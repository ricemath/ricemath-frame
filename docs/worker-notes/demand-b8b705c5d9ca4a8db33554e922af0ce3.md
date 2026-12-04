Implement MATLAB two-output errors and fixture replay using the recorded owner scope expansion.
Read the plan and existing binding contracts, then write error tests before implementation.
Preserve the one-output form and compare replay results with Rust bits and error details.
Run focused Octave checks and tools/gate.sh; record replay counts and timing here.
Wrote the error tests first; implementing caller-owned MEX error structs and regenerating two-output wrappers within the owner-expanded scope.
Confirmed the new error test fails on the original wrappers (too many outputs). Added C detail structs, helper messages, and generated two-output wrappers; now building the replay decoder.
Focused error tests pass. First replay exposed a size-table parser bug; corrected the numeric parsing and started the full gate while checking replay and MATLAB metrics.
Replay contains 8158 R records. MATLAB style and metrics pass; the complete corrected replay is running and the gate is checking all bindings.
The gate first stopped on Python formatting in the expanded wrapper generator; fixed all four lint findings. Replay remains in progress; investigating runtime before accepting the one-minute requirement.
Corrected replay completed: 8158 R lines, four mismatches, 57.882 seconds while the gate ran concurrently. All mismatches are prescribed-input errors: native Rust emits 769 but C returns 1025 because strain_len occupies an argument position. Both status-mapping sources are protected; preparing an owner scope question rather than masking the discrepancy.
Recorded NEEDS_OWNER.json with two ways to resolve the protected native/WebAssembly status mapping; recommend authorizing the Rust mapping correction to the documented C argument positions. No protected source was changed and no discrepancy was suppressed.
Replaced bytewise hex decoding with Octave hex2num to reduce replay time. Running the complete Octave test runner and MEX C lint while the gate continues; the four protected status mismatches remain intentionally visible.
All MATLAB style, lint, metrics, generated-file checks, and the full strict MEX C compiler lint pass. Error tests pass 2/2 and existing part-1 tests pass 6/6; the full runner and gate are still running.
Optimized full replay: 8158 R lines in 50.847 seconds, exactly four existing native/C status mismatches. Missing-environment test passes; replay deliberately fails until the protected mapping is corrected. Owner question is required by the authorized-path restriction.
Stopping for the recorded owner scope decision: error tests 2/2, part-1 tests 6/6, shape tests 6/6, missing-variable test passes; only the four protected status mismatches fail. Gate was invoked and passed standard Rust tests and validation-report comparison, but has not reached GATE GREEN. All implementation changes remain within owner-expanded paths plus the required notes and owner-question files.
