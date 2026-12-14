Review the existing release workflow change and repository rules.
Reduce added lines to the 400-line budget without losing release safeguards.
Run the focused Rust workflow tests and the project gate.
Found repeated Bash invocation and contract assertions in the release test; consolidate them while keeping all cases and the workflow unchanged.
Consolidated test helpers and matrix entries; adjusted the target assertion for YAML flow mappings. Running focused tests and the full gate.
All four focused workflow tests pass in 0.64 s; the gate has passed formatting, Clippy, and workflow checks.
