I will inspect the retained Go boundary changes and the repository gate requirements.
I will fix the reported gosec findings while preserving the public API and arithmetic order.
I will run focused Go checks and the full project gate, then record the outcome.
The retained helper triggers gosec on unsafe.Pointer conversions; I will replace them with typed scalar pointers and explicit supported array shapes, without suppression.
Reproduced all three gosec findings. Added a failing typed-pointer test, then removed unsafe conversions; callback call sites now use the same typed boundary helpers.
All Go tests pass, including fixture agreement in both precisions. Both Go lint configurations and the full gate are running; unsafe imports and conversions are gone.
Repository Go lint passes with zero issues. Expanded boundary regression coverage to both precisions, nil and empty slices, and member-force aliasing; the strict lint retry avoids its single-process lock.
The strict owner-described Go lint also reports zero issues. Full-gate Clippy, lint-standard, C analysis and fixture-manifest checks pass so far; the gate is compiling workspace tests.
Both Go lint configurations pass after final test changes. Race-enabled Go tests pass. Exported Go signatures, fixtures, Rust API, C headers and lint baseline match the retained source head; no arithmetic expression changed in this repair.
The API comparison initially included one-line function bodies; corrected it to compare signatures and confirmed all exported Go signatures unchanged.
Full gate stopped at staticcheck because its default cache is read-only. Retrying with XDG_CACHE_HOME under /tmp; no source change is needed for this environment failure. Signature comparison now ignores formatting whitespace.
The source-comparison helper failed because git show returned truncated content; diff-based verification succeeds: no exported signature change, fixture change, or baseline change. The gate retry is progressing with writable caches.
