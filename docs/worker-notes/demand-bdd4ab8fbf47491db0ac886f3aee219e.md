Implement the first C ABI crate within the task's named paths.
Read the plan, provenance and shared API before writing tests first.
Keep the C layer thin, preserve output on errors, and compare result bits with the core.
Run focused Rust tests followed by the declared project gate; leave commits to the launcher.
Read the plan, rules, provenance, core signatures and gate; wrote Rust boundary tests first and confirmed the focused command fails because the package does not exist. Implementing shared wrappers next.
