I will group frame3d global stiffness section values in a documented public struct.
I will preserve arithmetic order, update callers and API documentation, and remove the lint exception.
I will prove the change with Rust tests, lint checks, and the configured project gate.
The new Rust test failed on the old API as expected; Section3 and all identified callers are now updated without changing arithmetic.
Focused frame3d tests pass (12); lint caught an 81-line Ada test helper, now shortened by naming its section. The gate reached clippy and will be rerun after this correction.
Both workspace clippy modes pass; focused tests cover f32/f64 bits, all six invalid section fields, and geometry-first errors. Base API comparison checks C headers, TypeScript declarations, other core files, and unchanged arithmetic.
The gate has passed language lints and is running workspace tests; all-features clippy passed after simplifying a test function reference.
Corrected the comparison method to git diff (blob display is abbreviated in this environment): protected API source, headers, declarations, fixture files, and oracle generators have no diff from base 4b7b3b6a.
Final focused run passes all 13 tests. API and fixture diff checks passed; the full gate has passed workspace fixture replay and Ada comparison so far.
Workspace tests and all 70 Rust doctests passed; validation-report comparison is unchanged. Full gate is now testing no_std and SIMD variants.
Waiting for no_std/SIMD build variants in the project gate; no further source changes are needed.
No_std replay tests passed so far; fixture manifest still matches all five files. Waiting for remaining SIMD, cross-target, and binding gate checks.
Gate passed Rust variants, documentation, microcontroller builds, 556 C smoke checks, and Fortran replays with zero failures; remaining language bindings are running.
Gate stopped at Go staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME and Go lint caches under target/, without changing gate policy.
Gate rerun is progressing with writable local caches; all source changes are complete and the direct lint checks pass.
Writable-cache rerun has repeated the Rust checks successfully and continues toward language binding validation.
Go staticcheck and golangci-lint now pass with 0 issues using writable caches; gate is running Go race tests and then the remaining bindings.
Go TestVersionAndModule requires the Go version constant to follow Cargo.toml; updated it to 0.2.0. Rerunning the full gate with writable caches.
Full gate rerun is checking the completed changes with the Go version synchronized; no fixtures or external ABI declarations changed.
The full rerun continues without failures; section tests, clippy modes, fixture checks, and base API comparison remain passed.
Go documentation test also requires its changelog top version to match the constant; added the 0.2.0 entry and will run Go tests before the full rerun.
Ada gate explicitly compares both Ada metadata and Version against Cargo.toml, so synchronized those existing version fields to 0.2.0 as required.
The full gate is rerunning with Go changelog and Ada version metadata synchronized to 0.2.0; all API edits remain restricted to Section3 and global_stiffness.
Gate rerun continues through the cached Rust and cross-target checks after metadata synchronization; no new failure reported.
Go lint, race tests, and benchmarks pass with synchronized versions; gate is continuing through Go cross-builds and the remaining bindings.
Go checks all passed, including standalone-module and cross-build checks; Ada built and proved all 15 SPARK checks, with AUnit building next.
Ada AUnit and wasm 8158-row bit replay passed. Updated docs/wasm.md expected version output from 0.1.1 to 0.2.0 after its executable documentation check identified the stale line.
Final full rerun is underway after correcting the wasm documentation version; arithmetic, fixtures, and external ABI signatures remain unchanged.
Latest full gate rerun has passed Rust suites and continues through cross-target and binding checks; awaiting the final packaging/application stages.
Wasm README example also printed the old version; corrected that expected output. Running the unchanged remaining gate stages before the final full pass.
Wasm documentation and README examples now pass; remaining-stage run is building and linting the PyO3 binding and testing packaging.
PyO3 lint and release build pass. Shell extraction through the abbreviated display wrapper failed, so resumed unchanged gate stages using a direct file read instead.
Wasm examples and PyO3 build/lint passed; running Python API parity, ctypes replay, and wheel tests before Perl and application bindings.
Python API parity (24), package (216), and wheel (8) tests passed. Perl replay passed; synchronized its distribution version, revision entry, and tarball test/gate expectations to Cargo 0.2.0.
Perl lint, replay, and standalone package checks are running with the synchronized distribution version; MATLAB and Excel checks follow.
MATLAB replay matched all 8158 lines; test_pkg requires DESCRIPTION Version to match Cargo, now synchronized to 0.2.0. Continuing remaining gate stages.
MATLAB package metadata is synchronized; replay and application-binding gate stages are running before the final complete gate command.
MATLAB package install and all replay tests pass; all 67 Excel tests pass. Remaining-stage run is building and testing the Windows XLL.
XLL replay passed 4127 rows with zero differences and all 52 registration/UDF checks; final R package checks are running.
All remaining stages ended GATE GREEN, including XLL zero-difference replay and R 8269 passes. Starting the final full tools/gate.sh run from its first stage.
Final full gate is progressing; diff whitespace, lint baseline, and all fixture manifest checks pass on the completed file set.
Final full gate passed Rust suites and is progressing through ARM64 SIMD, Go, Ada, and remaining bindings with no source changes.
Final full run passed ARM64 SIMD, Go, Ada, wasm replay/examples, and Python API parity. Package and application-binding checks are continuing.
Final full run passed Python package and wheel tests; Perl lint and replay tests are proceeding successfully before MATLAB/Excel/XLL/R.
Final full gate passed Perl 2345 tests and standalone packaging, plus MATLAB package/replay with zero differences; Excel/XLL/R remain.
Final full tools/gate.sh completed with GATE GREEN; all implementation, lint, fixture, binding, packaging, and application checks passed. Work is complete; nothing was published or pushed.
