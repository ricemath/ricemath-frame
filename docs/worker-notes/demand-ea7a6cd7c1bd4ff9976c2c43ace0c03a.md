Read the plan and the selected batch kernels before making changes.
Add ARM64 NEON kernels only for the functions already selected.
Keep scalar operation order and require the ARM64 tools in the gate.
Run focused tests and the project gate, and record any limitation.
The three AVX2 batch kernels exist; ARM64 tools and target are installed. R9 requires missing tools to fail, overriding the older skip criterion.
