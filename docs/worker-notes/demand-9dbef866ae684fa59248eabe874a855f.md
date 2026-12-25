Start: checking what remains (Ada truss_solve_imposed, Go frame3d_amplify/combine, docs) after prior work.
Ada truss_solve_imposed missing; reading Rust truss_solve_imposed and Ada solve code to port.
Ada has no truss_solve at all; checking how plain truss_solve is covered, then writing Trusses.Truss_Solve_Imposed.
Wrote Ada Truss_Solve_Imposed in trusses ads/adb; building.
Added Ada replay test in thermal_truss_tests.adb; compiling tests.
- 2026-12-25T14:30:15Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: ada/src/ricemath_frame-trusses.adb, ada/src/ricemath_frame-trusses.ads, ada/tests/thermal_truss_tests.adb, docs/worker-notes/demand-9dbef866ae684fa59248eabe874a855f.md.
Ada Truss_Solve_Imposed + replay test pass (19/19). Next: commit, Ada coverage test vs C header, docs.
Ada gnatformat/proof ok. Next: tests/ada_coverage.rs, docs/ada.md, functions.md, CHANGELOG.
Committed coverage test+docs. Running lint_standard, go tests, fortran.
All focused tests pass (Ada AUnit, gnatprove, Go, Fortran fpm, ada_coverage.rs, lint_standard). Done.
