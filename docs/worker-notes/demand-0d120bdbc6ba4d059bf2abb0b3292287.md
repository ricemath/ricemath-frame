Inspect the existing Ada implementation and its gate steps.
Consolidate the Ada file layout to satisfy the six-file budget while keeping the public API and AUnit coverage.
Run the focused Ada checks and the repository gate, then record the outcome.
The existing layout has 12 counted Ada file units. Consolidation will retain the test fixture pair and generate only the small AUnit driver and test project under target/ada.
Baseline Ada checks passed, including AUnit and SPARK. The consolidated build caught a strict line-length error; format the merged units and rerun focused checks next.
Consolidated compilation, formatting, all 15 SPARK checks and all three AUnit tests pass. Run the relocated Node gate regressions and the full repository gate next.
- 2026-12-14T23:04:38Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: AGENTS.md, ada/alire.toml, ada/gnatcheck.rules, ada/ricemath_frame.gpr, ada/src/ricemath_frame.adb, ada/src/ricemath_frame.ads, ada/tests/frame_tests.adb, ada/tests/frame_tests.ads, docs/worker-notes/demand-0d120bdbc6ba4d059bf2abb0b3292287.md, tools/gate.sh.
The full gate rejected inline optional-tool skips. Keep the existing Ada gate script and generate the AUnit harness under target/ada; this yields five Ada file units plus this required note, with no change to shared prerequisite policy.
The shared gate prerequisites now pass. The relocated AUnit probe needed an empty source directory list so generated test sources cannot affect dependency detection; added an assertion that installed AUnit actually runs all three tests.
The final Ada layout meets six counted files including the note. The generated AUnit harness runs all three tests, all four gate regressions pass, and all 15 SPARK checks pass; gnatcheck is unavailable and prints its required skip.
The full gate passed Rust, C and initial Go checks, then Staticcheck could not write its external cache. Rerun with XDG_CACHE_HOME inside target/gate-cache; no repository policy change is needed.
The cache-adjusted full gate has passed prerequisite regressions and the Rust workspace tests. Waiting for the remaining language gates; no further source edits are planned.
Staticcheck and golangci-lint now pass with the writable cache. The full gate has reached Go race tests; file-budget and whitespace checks remain clean.
The full gate passed the final Ada layout: formatting, 15 SPARK proofs, all three AUnit tests and all four Node regressions. Continue waiting for the downstream bindings and reports.
WebAssembly fixture replay and documentation checks passed. The full gate is rebuilding the Python binding with the writable cache environment.
Python binding build and its 24 parity tests passed. The remaining package and language checks are still running; no additional code changes are needed.
- 2026-12-14T23:10:16Z launcher: no commit for 60 s; 551 s elapsed. Files changed so far: AGENTS.md, ada/alire.toml, ada/gate.sh, ada/gnatcheck.rules, ada/ricemath_frame.gpr, ada/src/ricemath_frame.adb, ada/src/ricemath_frame.ads, docs/worker-notes/demand-0d120bdbc6ba4d059bf2abb0b3292287.md, tools/gate.sh.
The wheel install/replay tests passed. The full gate is now checking Perl formatting and tests, with no new failures.
Perl passed 2,229 repository tests and its standalone package smoke test. MATLAB style, lint and metrics pass; Octave tests are running.
Octave replay passed all 8,158 reference lines with zero differences, and its shape tests passed. The full gate has reached the Excel checks.
All 63 Excel tests and the add-in build passed. The full gate is cross-building the XLL with warnings as errors.
The full gate reached the XLL Wine harness, then Wine could not write its server directory under the external runtime path. Set XDG_RUNTIME_DIR under target as well as XDG_CACHE_HOME, verify Wine, then rerun the gate.
Final: six counted files including this note. Ada compilation/formatting, 15 SPARK proofs, three AUnit tests and four gate regressions pass. The full gate passed every step before Wine; Wine requires a writable /run/user/1000 server directory and ignores the local runtime override. gnatcheck is not installed. No source work remains; those environment checks need the gate host.
