This attempt fixes the three reported Pyright findings in the wasm number-form generator.
Read PLAN.md and AGENTS.md first, then inspect the generator and its focused checks.
Keep generated behavior unchanged; verify generation, typing, lint, and focused wasm tests.
Do not run the full gate in this session; the factory runs it after this attempt.
Reproduced all three Pyright errors; added explicit narrowing for absent members and a checked dispatcher match. Next run generation, typing, lint, and focused wasm tests.
