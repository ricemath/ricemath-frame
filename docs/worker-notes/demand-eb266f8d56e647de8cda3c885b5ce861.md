I will make gate prerequisites mandatory and validate workflow action pins.
I will add Node regression tests before changing the gate, within the authorized paths.
I will preserve repository-file guards and run the focused tests and project gate.
The original gate failed all 49 new regression cases; the updated gate passes all 49 in about 1.4 seconds. Prerequisites now fail before builds, and only repository-file skip guards remain.
The full gate stops correctly because this environment lacks the x86_64-pc-windows-gnu Rust target. I will not bypass the prerequisite or change installations outside the checkout; focused validation continues.
Preserved repository-file guards: no C files, no JavaScript files, excel/manifest.xml and excel/tools/addin.mjs; JavaScript lint still guards the presence of wasm/js sources.
