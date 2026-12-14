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
