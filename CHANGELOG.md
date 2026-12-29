# Release notes

- Ada gate: missing `gprbuild` now fails with an installation message instead of skipping the package build and tests.
- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), the Languages line links them, and `tools/gate.sh` runs the `gate.sh` of each folder when it exists.
- C library: the shared library names itself (SONAME `libricemath_frame_capi.so` on Linux, install name `@rpath/libricemath_frame_capi.dylib` on macOS), so a program linked with it starts on another machine; the archive checks this name and runs the library from a new folder.
- Licence texts: `NOTICE` has a last section with the licence text of each crate that a compiled package contains (`tools/third_party_notices.py --write`; `tools/gate.sh` runs `--check`). The libm licence is MIT only. The wheel, the npm package and the C archive carry `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`; the Go module copy of `NOTICE` is updated.
- Ada gate: `gnatcheck` runs when installed (its folder is added to PATH, the rules file has a full path), a non-zero exit stops the gate after it prints the findings of `gnatcheck.out`; `Truss_Solve_Imposed` is split into private helpers (same results) to meet the complexity limit of 20.
- Stack use: the `_u` and `_propagate` forms calculate one slope at a time, so a number carries 1 derivative and not `N`. The results have the same bits. `frame3d::global_stiffness_u` (15 inputs, 144 outputs) ran out of stack in a thread of 512 KB in the dev profile; it now runs in less than 384 KB (more than 256 KB). `tests/stack_budget.rs` runs the 144-output and 36-output stiffness `_u` functions in a thread of 512 KB, in f64 and f32. The table is `docs/methods/stack.md`.

- Package tests: `cargo package` leaves out the tests that read files outside the package or start another program (python3, node, git, a compiler); `tools/gate.sh` and `release-ci.yml` unpack the `.crate` file and run `cargo test` in it, with the core crate copied to `vendor/generated/num-core` for this test only.

- Source package: `python/pyo3/Cargo.toml` names `ricemath-core` as a path dependency, so `maturin sdist` packs `vendor/generated/num-core`. The gate and `tools/python/sdist_install_check.sh` check the unpacked package for `vendor/generated/num-core/Cargo.toml` and build it with no copied file. The `include` entry of `python/pyproject.toml` that matched nothing is removed.

- Rust API change (for release 0.2.0; the package version does not change): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` of `ricemath_frame::uncertain` are now the shared types of `ricemath-core` (`ricemath_core::measured`, alias `num_core`), so a measured value goes into the `_u` functions of every ricemath library with no conversion. `Fraction` is exported too, for `Measured::from_fraction`. The fields of `Measured` are read with `value()` and `std_dev()`. `Measured::new` gives the shared `num_core::measured::UncertainError`; `From` makes the local `UncertainError` from it with the same texts. `WarningKind` has one more variant, `OutsideCalibration`. The `_u` functions take `T: Float + MeasuredFloat`. No result, warning or error text changes.

- Go and Fortran: the 17 functions with Rust and C uncertainty forms (the element global stiffness matrices, `local_load`, `projected_load`, `released_fixed_end`, `spring_fixed_end`, `section_forces*`, `section_deflection*`) have `<Name>U` and `<Name>Propagate` in Go and `rm_frame_<name>` with `measured` arguments in Fortran. Go has `frame3d_amplify_p_delta_af` and `frame3d_combine` as `AmplifyPDeltaAF3` and `Combine3`. Ada has `Truss_Solve_Imposed` and `Truss_Solve` (package `Ricemath_Frame.Trusses`), with a replay test of `tests/data/truss_imposed.tsv`; `tests/ada_coverage.rs` reads the C header and fails when a function is not in `ada/src/`.
- Gate: `tools/check_uncertain_scope_forms.py` reads `docs/uncertainty-scope.md` and the C header and fails, with the function name, when an in-scope function has no `_u` or `_propagate` form. `frame3d::rotation` is now "not in scope" on the page.

- C: the 17 functions that got Rust `_u` and `_propagate` forms have the C forms in `ricemath_frame_uncertain.h`, in f64 and f32 (`rm_frame_<name>_u`, `_propagate`, `_f32_u`, `_f32_propagate`; the 3D matrix is `frame3d_global_stiffness`). A matrix or vector output gives one `rm_measured_out` for each entry and the gradient in `out_grad`. `section_forces_point` V and `section_forces_couple` M at `x = a` give the note `unavailable` (NaN) inside the seam rule. The files that follow the header (`wasm/`, `python/pyo3/`, MATLAB, Perl, Excel, XLL, C#, Java and Ada) are regenerated or extended with the same forms. Plain calls do not change.

- Rust: 17 in-scope functions have `_u` and `_propagate` forms (the element global stiffness matrices, `local_load`, `projected_load`, `released_fixed_end`, `spring_fixed_end` and the `section_forces*` and `section_deflection*` functions). An array input gives one measured number for each entry; the `_u` form takes one array of `Measured`. At a jump seam (`section_forces_point` V and `section_forces_couple` M at `x = a`) the output is unavailable when `x - a` is within 2 std_dev of 0. The C forms follow.
- Python: a source package (no built C library inside) and wheels for free-threaded Python 3.14t are built by `wheels.yml`; both are not on PyPI yet. See `python/README.md`.
- C#: each method of the uncertain scope has an overload with the same name whose real arguments are `Measured` (`csharp/`); the result is one `Uncertain` for each output, with `Warnings`, `IsAvailable` and the gradient. New error kinds `BadStdDev`, `BadCorrelation` and `Unavailable`. Plain calls do not change.
- COBOL: the 25 functions that were missing in `cobol/` (geometric and Timoshenko stiffness, spring, section forces and deflection, prescribed, P-delta and axial solves, imposed truss solves, inclined supports, band and LDL solves, `check_slices`) are in `cobol/README.md` with the calls `rm_frame_<name>` and `_f32`. `cobol/run_tests.sh` replays the reference rows of `tests/data` for them, including `tests/data/truss_imposed.tsv`.
- C: the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline. See `docs/c-api.md`.
- Python and R: the functions of `docs/uncertainty-scope.md` accept numbers with an uncertainty under the same names (`nominal` and `std_dev` in Python, the class `uncertain` in R). Plain calls do not change.
- JavaScript, Perl and MATLAB: functions accept measured inputs (`{ value, stdDev }`, `{ value => , std_dev => }`, struct with `value` and `std_dev`); plain calls do not change. Pages: `wasm/js/README.md`, `docs/wasm.md`, `docs/perl.md`, `docs/matlab.md`.
- Ada, Fortran and COBOL: `Ricemath_Frame.Uncertain`, `ricemath_frame_uncertain` and the copybook `RMUNCERT` take numbers with an uncertainty for the fixed-end, stiffness and rotation functions. Plain calls do not change.
- Ada: the 8 functions that were missing in `Ricemath_Frame.Uncertain` (`Fef_Thermal`, `Frame_Local_Geometric_Stiffness`, `Frame3d_Local_Stiffness`, `Frame3d_Amplify_P_Delta_Af`, `Inclined_Rotation`, `Released_Local_Stiffness`, `Spring_Local_Stiffness`, `Timoshenko_Local_Stiffness`) are added, and the gate checks the coverage of the C header. Plain calls do not change.
- Go: `FefUniformU`, `FefPartialUniformU`, `FefPointU`, `FefCoupleU`, `FefLinearU`, `FefAxialUniformU`, `FefAxialPointU`, `LocalStiffnessU` and their `Propagate` forms take and return numbers with an uncertainty. Plain calls do not change.
- Java: overloads with `Measured` arguments (for example `Frame.fefUniform(Measured, Measured)`) and the `Propagate` forms take and return numbers with an uncertainty. Plain calls do not change.
- New guide page `docs/guide/numbers-with-an-uncertainty.md` and a README section on numbers with an uncertainty. The plain call comes first and does not change.

The optional `simd` feature selects NEON batch arithmetic on ARM64.
It selects AVX2 on supported x86-64 processors with `std`, for f32 uniform and couple batches only: the AVX2 kernels for f64 and for the f32 point load were not faster than the scalar loop and were removed (`docs/benchmarks.md`).
Batch results keep the bits and errors of the scalar functions.

This file lists what is new for a user of `ricemath-frame`, release by release. The newest release is first.
## Unreleased
- CI: the gate workflow runs on pushes to `main`, `dev-*` and `release/**`, on tags and on pull requests only; task branches are not run on GitHub.
These parts are in the repository. They are in no package registry yet. Build them from a checkout.

- Tests and docs pin the plain calls (`tests/plain_api_unchanged.rs`) and list the scope of uncertain numbers (`docs/uncertainty-scope.md`). No library change.
- C library: static, shared and `no_std` static library, with a generated header. Every function works in `f64` and `f32`, and the models are C structs.
- Go package: build it from a checkout, as `docs/go.md` shows. `go get` does not work yet.
- Perl, MATLAB and Octave, and Excel: each has a page in `docs/` that shows how to build it from a checkout.
- Python: `inclined_rotation`, `inclined_restrain`, `inclined_restore`, `half_bandwidth`, `band_from_dense` and `band_ldlt_solve` (and `_f32` forms) in the ctypes and pyo3 modules. They return new tuples and do not change the input lists.
- Rust: batch functions `fef_uniform_batch`, `fef_point_batch` and `fef_couple_batch`. They take slices and give the same bits as the single call. They are in the Rust library only.
## Rust 0.2.0
- Breaking: `frame3d::global_stiffness(section: Section3<T>, start: [T; 3], end: [T; 3], up: [T; 3])` groups `e`, `g`, `area`, `iy`, `iz`, and `j` in the new public `frame3d::Section3<T>` struct. Arithmetic and the C and TypeScript signatures are unchanged.
## Rust 0.1.2 and Python 0.1.2 (2026-12-14)
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17
## Python 0.1.1 (2026-12-11)
- First release of the Python package `pyrmathframe` on PyPI: `pip install pyrmathframe`.
- It calls the C library with `ctypes`. Every function works in `f64` and `f32`, and gives the same bits as the native build.
- It is safe to call from many threads. `docs/python.md` has an example.
## JavaScript 0.1.1 (2026-12-10)
- First release of the npm package `@ricemath/frame`: a WebAssembly module with a JavaScript and TypeScript wrapper.
- Every function works in `f64` and `f32`, and gives the same bits as the native build. `docs/wasm.md` has an example.
## Rust 0.1.1 (2026-12-08)
- Second release of the crate `ricemath-frame` on crates.io.
## Rust 0.1.0 (2026-12-08)
- First release of the crate `ricemath-frame` on crates.io.
- Stiffness of beam elements and truss bars: `frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness`.
- Hinges at member ends: `released_local_stiffness`, `released_fixed_end`.
- Loads on a member: `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple`, `fef_linear`, `fef_axial_uniform`, `fef_axial_point`, `fef_thermal`.
- Load direction: `local_load`, `projected_load`.
- Solvers: `truss_solve`, `bar_forces`, `frame_solve`, `member_end_forces`. They use caller slices and allocate nothing.
- Results along a member: `section_forces`, `section_deflection`.
- Works for `f32` and `f64`, with or without `std`. The only dependency is `libm`.
- Pure mechanics: the crate gives displacements, reactions and member forces. It does not check a design against a standard.
