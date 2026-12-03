# Changelog

## Unreleased

- Python package `python/ricemath_frame` (ctypes over the C library, all calls in f64 and f32, same bits as the native build, thread test, example in `docs/python.md`, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (all calls in f64 and f32, same bits as the native build, example in `docs/wasm.md`, not published).
- C library `capi/` (static, shared and no_std static library, generated header `capi/include/ricemath_frame.h`, every function in f64 and f32, models as C structs, not published).

## 0.1.0 (not yet published)

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt` and `hypot`), `Error` with the input checks,
  the model types `Bar`, `Member`, `Release`, `Support`, `NodalLoad`, `MemberLoad`, `Truss`, `Frame`
  with `check`, `check_slices`, `work_len`, and the dense LDL^T solver `linalg::ldlt_solve`.
- `element`: `frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness`, with unit tests
  and the replay of every fixture row (f64 and f32).
- End releases: `released_local_stiffness`, `released_fixed_end`.
- Transverse loads: `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple`, `fef_linear`.
- Axial and thermal loads: `fef_axial_uniform`, `fef_axial_point`, `fef_thermal`.
- Load direction: `local_load`, `projected_load`.
- Trusses: `truss_solve`, `bar_forces`; frames: `frame_solve`, `member_end_forces`.
- Section results: `section_forces`, `section_deflection`.
- All 21 mechanics functions are implemented and re-exported at the crate root. Specs and Rust tests
  cover routes O, X and P for f64 and f32; fixtures also have an independent high-precision route S.
- `docs/validation-report.json` records fixture counts and largest route O errors for each function
  and type. The gate regenerates and compares it; README and PLAN contain the measured error tables.
- Release checklist for the owner's first publish; version 0.1.0 remains unpublished with `publish = false`.
- Pure mechanics: no design check and no content of any standard.
