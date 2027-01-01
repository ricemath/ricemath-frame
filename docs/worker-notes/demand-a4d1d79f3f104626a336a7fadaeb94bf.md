I will inspect the existing review gate scope rules and Rust regression tests.
I will preserve the merge gate and classify changes using this library's language steps and dependencies.
I will add focused regression coverage, run the scope self-test and relevant lint/Rust checks.
The whole gate is reserved for the factory under the task's session instructions.
Added Rust regressions for language prerequisites, Rust-only tests, support files, shared pages, and conservative unknown-path fallback; running them before implementation.
The new tests exposed missing classifications and repository-wide Python checks being dropped. Implemented classifications, a Rust-only scope, and filtering for language-owned gate parts; checking the results and self-test coverage next.
Fixed environment-prefixed command parsing so Rust-only reviews can omit Python binding tests. Expanded the self-test across language support files and shared documentation, including the Excel/XLL ownership overlap.
