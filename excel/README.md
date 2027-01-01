# Excel Office add-in

See the [Excel guide](../docs/excel.md) for installation and worksheet functions.
Standalone `frame_check` and `truss_check` cannot pass through this add-in's
WebAssembly numeric dispatcher: it rejects the reserved model-check operation
numbers. Solver and force-recovery calls validate their model inputs.
The boundary exclusions are recorded in [language coverage](../docs/language-coverage.md).
