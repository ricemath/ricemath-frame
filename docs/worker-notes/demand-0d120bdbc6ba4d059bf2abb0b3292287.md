Review the existing Ada crate and the post-check budget findings.
Reduce the implementation to at most six logical Ada files and 400 changed lines.
Preserve the error API, constants, AUnit coverage, and optional gate steps.
Run focused checks and the project gate; record unavailable tools.
Consolidated repeated tool dispatch and gate regression setup. The focused run caught Ada formatting after declaration edits; restored formatting and reran.
Moved Ada checks into tools/gate.sh and retained the Rust constants and error assertions in one AUnit case. SPARK proved all 15 checks; gnatcheck is unavailable.
Focused checks now build and run the AUnit case, including both real types, and prove all 15 SPARK checks. Started the full project gate after reducing the Ada block.
The implementation now uses six logical source/configuration files (Ada spec/body counted together) and fewer than 400 lines; worker notes remain separate as required.
The full gate requires optional-tool dispatch in a separate script. Restored ada/gate.sh without the duplicated checks; restarting the gate.
Ada source/configuration files are within the six-new-file rule when the spec/body pair counts as one; mandatory worker notes are included separately.
The restarted full gate passed all 73 prerequisite regressions, lint checks and the Rust tests reached so far. The Ada row is 397 lines, excluding mandatory worker notes.
The full gate reached Go staticcheck, which could not write its cache outside the workspace. Rerunning with writable staticcheck and golangci-lint caches under target/.
- 2026-12-14T23:22:03Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: AGENTS.md, ada/alire.toml, ada/gate.sh, ada/gnatcheck.rules, ada/ricemath_frame.gpr, ada/src/ricemath_frame.adb, ada/src/ricemath_frame.ads, docs/worker-notes/demand-0d120bdbc6ba4d059bf2abb0b3292287.md, tools/gate.sh.
Writable lint caches resolved the environment failure. The full gate passed Go checks and the Ada AUnit case; SPARK proved all 15 checks and gnatcheck skipped as expected.
Ada gate regression passed in about five seconds, including all skip lines, build failure propagation and unchanged ada/ contents. WebAssembly and Python checks also passed; remaining binding checks continue.
Perl checks and standalone package tests passed. MATLAB lint passed and Octave tests are running; no further code changes were needed.
Octave replay and all 63 Excel custom-function tests passed. The gate has reached XLL cross-build and lint checks.
The gate reached the XLL Wine harness, then Wine could not create its runtime directory under /run/user/1000. Retrying with XDG_RUNTIME_DIR under target/.
Finished: Ada implementation is 397 lines excluding required worker notes, with six logical new files when the spec/body pair counts as one. Ada build, formatting, AUnit, gate regression and all 15 SPARK checks passed; gnatcheck is unavailable.
Final gate limitation: every stage through XLL build and lint passed. The XLL Wine harness cannot start because Wine creates /run/user/1000/wine on a read-only filesystem; setting XDG_RUNTIME_DIR did not change that path. No GATE GREEN is claimed.
