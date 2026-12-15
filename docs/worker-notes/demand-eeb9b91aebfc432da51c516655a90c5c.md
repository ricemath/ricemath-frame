Port the thermal and truss functions to the existing Ada generic library.
Read the plan, provenance, Rust definitions, and Ada test structure first.
Write failing Ada tests, preserve the Rust checks and arithmetic, and replay fixtures. Keep the change within the row limit and run tools/gate.sh before handing it in.
Read existing frame solver, model checks, fixture reader, and Rust thermal/truss APIs; the truss scope includes imposed strains, so the 400-line cap may require a continuation. Added thermal fixture replay and dual-precision thermal/recovery property tests first. Preparing the shared axial recovery boundary; solver and full truss replay will need continuation under the line cap. The test-first build failed because the new thermal package did not exist. Implemented thermal and both bar-force recovery functions, with a shared axial helper for the later solver; running Ada checks now.
Fixed Ada line-length errors and split the new tests into short subprograms. The retained scope is thermal plus shared axial recovery and imposed-force recovery; continuation must add both truss solvers, solver fixture replay, and remaining Rust solver properties.
Ada compilation found null-array access constraints and output alias warnings in the tests. Correcting those test declarations and adding inclined bars, rigid translation, and strain-overflow output checks.
Ada gate passed: 16 AUnit cases, dual-precision thermal fixture rows, recovery edge cases, formatting, and SPARK checks; gnatcheck is unavailable. Running the full repository gate next.
Full gate has passed fixture integrity, specs, page checks, and started Rust checks. No fixtures, core Rust, or gate configuration changed.
The change is under 400 added lines. Full-gate lint stages passed; waiting for Rust tests and binding checks.
Rust tests and doctests passed, and the validation report matched. Full gate continues through no_std and bindings; the Ada subset is already green.
The no_std suite passed. The gate is running SIMD checks; no failures so far.
- 2026-12-15T08:58:00Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: ada/src/ricemath_frame-thermal.adb, ada/src/ricemath_frame-thermal.ads, ada/src/ricemath_frame-trusses.adb, ada/src/ricemath_frame-trusses.ads, ada/tests/element_tests.adb, ada/tests/fixture_tests.adb, ada/tests/thermal_truss_tests.adb, ada/tests/thermal_truss_tests.ads, docs/worker-notes/demand-eeb9b91aebfc432da51c516655a90c5c.md.
Full gate stopped at staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME and Go lint caches under target/; all earlier stages passed.
The rerun passed Rust and no_std again with writable cache paths. Waiting for the remaining gate stages.
Writable caches resolved the Go lint failure: zero issues. Go race tests and benchmarks are running.
Go race tests, benchmarks, cross builds, and isolated-module tests passed. Full gate reached Ada; SPARK passed.
- 2026-12-15T09:02:34Z launcher: no commit for 60 s; 849 s elapsed. Files changed so far: ada/src/ricemath_frame-thermal.adb, ada/src/ricemath_frame-thermal.ads, ada/src/ricemath_frame-trusses.adb, ada/src/ricemath_frame-trusses.ads, ada/tests/element_tests.adb, ada/tests/fixture_tests.adb, ada/tests/thermal_truss_tests.adb, ada/tests/thermal_truss_tests.ads, docs/worker-notes/demand-eeb9b91aebfc432da51c516655a90c5c.md.
Full gate passed all 16 Ada AUnit cases and 8158 wasm fixture comparisons. Python binding checks are running.
Python native-binding tests (24) and ctypes tests (211) passed. Wheel verification is running.
Wheel tests and all 2253 Perl tests passed. MATLAB lint and generated-header checks passed; Octave tests are running.
Octave passed with zero differences in 8158 comparisons. Excel static checks passed; runtime tests are running.
All 63 Excel tests passed; XLL build/lint passed. Wine hit read-only /run/user/1000; rerun with a writable XDG_RUNTIME_DIR under /tmp/.
- 2026-12-15T09:08:11Z launcher: no commit for 60 s; 1186 s elapsed. Files changed so far: ada/src/ricemath_frame-thermal.adb, ada/src/ricemath_frame-thermal.ads, ada/src/ricemath_frame-trusses.adb, ada/src/ricemath_frame-trusses.ads, ada/tests/element_tests.adb, ada/tests/fixture_tests.adb, ada/tests/thermal_truss_tests.adb, ada/tests/thermal_truss_tests.ads, docs/worker-notes/demand-eeb9b91aebfc432da51c516655a90c5c.md.
Rerun uses writable caches and Wine runtime. Shortened only the test input-name mapping to leave room for required notes within 400 added lines.
- 2026-12-15T09:09:42Z launcher: no commit for 60 s; 1277 s elapsed. Files changed so far: ada/src/ricemath_frame-thermal.adb, ada/src/ricemath_frame-thermal.ads, ada/src/ricemath_frame-trusses.adb, ada/src/ricemath_frame-trusses.ads, ada/tests/element_tests.adb, ada/tests/fixture_tests.adb, ada/tests/thermal_truss_tests.adb, ada/tests/thermal_truss_tests.ads, docs/worker-notes/demand-eeb9b91aebfc432da51c516655a90c5c.md.
The shortened tests passed all 16 AUnit cases in the full gate. Go and wasm passed again; remaining bindings continue.
Python tests and wheel checks passed on the rerun. Perl packaging and the remaining runtime checks continue.
Perl packaging and Octave passed again, with zero fixture differences. Gate is back at Excel runtime tests before XLL.
Stopped at the permitted shared-code boundary. Thermal and both bar-force functions pass dual-precision tests; continuation must implement Truss_Solve and Truss_Solve_Imposed, replay all truss fixtures, and port triangle/Pratt equilibrium, zero-load, mechanism-pivot, and solver slice-error tests. Full gate passed through Excel but cannot reach GATE GREEN: Wine still uses read-only /run/user/1000 despite XDG_RUNTIME_DIR; no system or gate files changed.
