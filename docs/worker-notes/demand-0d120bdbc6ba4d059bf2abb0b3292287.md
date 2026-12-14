Implement the Ada crate, value errors, public model types, and strict build configuration.
Write the AUnit checks before the library implementation, following the Rust API.
Add all optional Ada gate steps and the Ada repository rule without changing the plan.
Run focused checks and the full gate; record unavailable Ada tools explicitly.
AUnit tests were written first; gprbuild fails because the library project does not exist yet. GNAT, AUnit, format and proof tools are available; gnatcheck is absent.
The strict GNAT build and three AUnit scenarios pass for both real types. Error text uses length discriminants with no allocation; next add the gate and check silver proofs.
The first full gate reaches its prerequisite regression tests but rejects every new optional Ada skip message. Inspecting the existing guard to preserve it while integrating the explicitly requested optional Ada tools.
Moved the optional Ada checks into ada/gate.sh, invoked after Go. This keeps the existing mandatory-tool gate policy intact and confines Ada availability handling to its own directory.
Silver level-2 proof now proves all 15 checks after specifying the String result length precondition. The Ada gate passes; gnatcheck alone is skipped because it is unavailable.
All four Ada gate regression scenarios pass, including the real AUnit build and byte-for-byte source-tree comparison. Added them to the full gate; each completes well below one minute.
The AUnit availability probe must resolve an importing project, rather than use aunit as a top-level project name. Corrected the portable regression check and reran it.
Rust workspace tests and doctests passed in the full gate. All Ada-focused tests pass, formatting is clean, and proof artifacts are confined to target/ada.
Limited GNATcheck to this crate and its tests, and put its report under target/ada. The gate continues through the existing no_std checks.
The full gate passed workspace and no_std test suites. Waiting for the remaining platform and binding checks; no source changes are needed at this point.
The full gate stopped at Go staticcheck because its default cache is read-only. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target; no repository or check policy change is required.
The cache-adjusted full gate is running with all final changes. Source formatting and diff whitespace checks are clean; only the final gate result remains.
The cache-adjusted run has reached Go lint again. Ada code and tests are final; continuing the required full gate without relaxing any check.
Go lint and race tests passed with writable caches. The full gate is now completing cross builds and binding checks; no additional implementation changes are planned.
The full gate passed every Ada step available here: 15 proof checks, three AUnit scenarios, four Node regressions, and formatting. GNATcheck was skipped as required; wasm replay also passed.
GNATcheck uses the library project so that an absent AUnit installation can skip tests without blocking library lint. The AUnit harness still uses every strict compiler flag and the format check.
- 2026-12-14T22:51:47Z launcher: no commit for 60 s; 763 s elapsed. Files changed so far: AGENTS.md, ada/ada_tests.gpr, ada/alire.toml, ada/gate.sh, ada/gnatcheck.rules, ada/ricemath_frame.gpr, ada/src/ricemath_frame-float32.ads, ada/src/ricemath_frame-float64.ads, ada/src/ricemath_frame-numerics.ads, ada/src/ricemath_frame.adb, ada/src/ricemath_frame.ads, ada/tests/frame_tests.adb.
Rechecked the final Ada helper after separating library lint from AUnit availability. Focused Ada checks and regressions pass; the full gate passed Python packaging and reached Perl checks.
- 2026-12-14T22:53:19Z launcher: no commit for 60 s; 855 s elapsed. Files changed so far: AGENTS.md, ada/ada_tests.gpr, ada/alire.toml, ada/gate.sh, ada/gnatcheck.rules, ada/ricemath_frame.gpr, ada/src/ricemath_frame-float32.ads, ada/src/ricemath_frame-float64.ads, ada/src/ricemath_frame-numerics.ads, ada/src/ricemath_frame.adb, ada/src/ricemath_frame.ads, ada/tests/frame_tests.adb.
Perl repository and standalone tests passed. MATLAB lint and Octave tests are running; the final Ada helper and its four regression tests passed again with no generated source-tree files.
Octave replay passed all 8158 lines with zero differences. The full gate has reached Excel and XLL checks; all requested Ada implementation and verification work is complete.
The full gate reached its last XLL Wine harness but Wine could not create a server directory in read-only /run/user/1000. Rerun with XDG_RUNTIME_DIR under target as well as writable tool caches; all prior checks passed.
The final full-gate rerun uses target/gate-runtime for Wine and target/gate-cache for caches. No source change was needed for either sandbox limitation.
Checking the final Wine harness directly with the corrected runtime directory while the full gate reruns. The implementation remains unchanged and all Ada checks are already green.
Wine ignores the runtime-directory override and still cannot write /run/user/1000. Recording this host limitation without weakening the mandatory XLL check; all task code and Ada checks are complete.
The remaining verification issue is environmental: Wine requires a writable /run/user/1000 directory, which this checkout cannot provide. The required XLL step remains enabled; no check has been weakened or skipped to hide this failure.
The last run passed Python and Perl again and is finishing Octave and Excel. The verified Wine host limitation will be reported explicitly; no GATE GREEN result is claimed.
Final: all requested code and tests are written. Strict Ada builds, formatting, three AUnit scenarios, four Node regressions, and 15 silver proof checks pass. GNATcheck is unavailable. The full gate passes through XLL compilation and lint but its final Wine harness is blocked by read-only /run/user/1000, even with runtime and cache overrides. No gate check was disabled. No build files were left under ada/.
