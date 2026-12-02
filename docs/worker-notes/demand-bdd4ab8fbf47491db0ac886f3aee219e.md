Implement the first C ABI crate within the task's named paths.
Read the plan, provenance and shared API before writing tests first.
Keep the C layer thin, preserve output on errors, and compare result bits with the core.
Run focused Rust tests followed by the declared project gate; leave commits to the launcher.
Read the plan, rules, provenance, core signatures and gate; wrote Rust boundary tests first and confirmed the focused command fails because the package does not exist. Implementing shared wrappers next.
Both precision tests pass after adding the crate. Clippy found const indexing and test formatting issues; simplifying test helpers and the const version copy while keeping the 400-line limit.
Clippy passes with no new lint exceptions; version copying uses const slice splitting. The full gate is running. Adding compact checks for null-pointer precedence and caught panics before final verification.
The first full gate ended GATE GREEN. Expanded boundary tests pass in std and no_std host modes, including pointer precedence, overflow preservation and caught panics. Checking the C crate itself on the installed firmware target, then rerunning the final gate.
Finished: final tools/gate.sh exited 0 with GATE GREEN; six std boundary tests and five no_std host tests pass, and the firmware static library builds. No lint exceptions, fixture edits, publishing or git writes; launcher handles commits.
