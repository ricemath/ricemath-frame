Implement the wasm JavaScript number forms from the existing number-form inventory.
Read repository rules and current bindings before changing generated wrappers.
Add focused coverage and edge-case checks, preserve plain API behavior, and update the page.
Run only relevant gate steps; the full gate is reserved for factory verification.
- 2027-01-01T19:27:07Z launcher: no commit for 61 s; 96 s elapsed. Files changed so far: docs/worker-notes/demand-76a8bc02f4134be6bf9836ddd80ceebb.md.
Added the coverage and edge-case test first; it cannot run on the base because generated number forms and the wasm build are absent. Implementing template-based generation to preserve packaging and existing imports.
Generator, runtime conversions, exact formula evaluator, declarations, inventory coverage, README and gate hooks are written. Initial lint found generator complexity issues; extracted example adaptation and am checking generated output next. Wasm release build is running with two jobs.
Focused form tests exposed Ratio calls under m.f32 using the f32 dispatcher. Corrected suffix forms to choose their own precision and retained the plain dispatchers. Removed obsolete wasm ratio coverage exception and regenerated only the shortened wasm gaps.
All 121 initial form tests now pass; all 8158 existing fixture rows replay with identical bits. README and uncertain tests plus required lint checks are running. Explicit JavaScript checking found three JSDoc issues that the paired declaration-file gate does not see; correcting them too.
Expanded generation to packed model f32 forms and the inventory-offered model Ratio form; all 121 inventory/edge tests still pass. Existing README and uncertainty tests pass. Now checking Excel consumers and strict JavaScript types, and adding the release-note part.
Excel's 74 tests pass, including the unchanged missing-custom-function guard with explicit suffix exclusions. Required Rust formatting, workspace clippy, lint-standard checks and all 121 number-form tests pass. Checking remaining generator checks, npm packaging and JavaScript formatting with the configured tool path.
