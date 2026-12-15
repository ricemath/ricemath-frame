Port the thermal and truss functions to the existing Ada generic library.
Read the plan, provenance, Rust definitions, and Ada test structure first.
Write failing Ada tests, preserve the Rust checks and arithmetic, and replay fixtures.
Keep the change within the row limit and run tools/gate.sh before handing it in.
Read existing frame solver, model checks, fixture reader, and Rust thermal/truss APIs; the truss scope includes imposed strains, so the 400-line cap may require a continuation.
Added thermal fixture replay and dual-precision thermal/recovery property tests first. Preparing the shared axial recovery boundary; solver and full truss replay will need continuation under the line cap.
The test-first build failed because the new thermal package did not exist. Implemented thermal and both bar-force recovery functions, with a shared axial helper for the later solver; running Ada checks now.
Fixed Ada line-length errors and split the new tests into short subprograms. The retained scope is thermal plus shared axial recovery and imposed-force recovery; continuation must add both truss solvers, solver fixture replay, and remaining Rust solver properties.
Ada compilation found null-array access constraints and output alias warnings in the tests. Correcting those test declarations and adding inclined bars, rigid translation, and strain-overflow output checks.
Ada gate passed: 16 AUnit cases, dual-precision thermal fixture rows, recovery edge cases, formatting, and SPARK checks; gnatcheck is unavailable. Running the full repository gate next.
Full gate has passed fixture integrity, specs, page checks, and started Rust checks. No fixtures, core Rust, or gate configuration changed.
The change is under 400 added lines. Full-gate lint stages passed; waiting for Rust tests and binding checks.
Rust tests and doctests passed, and the validation report matched. Full gate continues through no_std and bindings; the Ada subset is already green.
The no_std suite passed. The gate is running SIMD checks; no failures so far.
