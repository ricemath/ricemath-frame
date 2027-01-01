This attempt fixes the three reported Pyright findings in the wasm number-form generator.
Read PLAN.md and AGENTS.md first, then inspect the generator and its focused checks.
Keep generated behavior unchanged; verify generation, typing, lint, and focused wasm tests.
Do not run the full gate in this session; the factory runs it after this attempt.
Reproduced all three Pyright errors; added explicit narrowing for absent members and a checked dispatcher match. Next run generation, typing, lint, and focused wasm tests.
Validation passed: Pyright reports zero errors; regeneration is unchanged; all 133 focused Node tests pass. Cargo fmt, workspace clippy with warnings denied, lint checker/self-test, and Ruff pass.
Final: all three post-check findings are fixed; declaration checking passed and fixture replay matched all 8158 rows bit for bit. Focused checks are green; the full gate is reserved for factory verification.
