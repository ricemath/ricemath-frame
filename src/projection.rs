//! The local components of a distributed load that the caller gives in global axes.
//!
//! Status: planned. Row `THERMAL-AND-LOAD-DIRECTION` writes this module, the module
//! `thermal` and their test file `tests/thermal.rs`, and sets `status: implemented` in
//! `spec/projection.yaml` and `spec/thermal.yaml`. Nothing else is in this file yet.
//!
//! The result `[wx, wy]` is a load per length of the member along the local axes `x` and `y`
//! (the input of `fixed_end::fef_uniform` and `varying::fef_axial_uniform`). `local_load`
//! takes a load per member length in global axes; `projected_load` takes a vertical load per
//! horizontal projected length (snow or a roof load on a rafter), which is `qy * |c|` per
//! member length.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn local_load<T: Float>(qx: T, qy: T, start: [T; 2], end: [T; 2]) -> Result<[T; 2], Error>
//! pub fn projected_load<T: Float>(qy: T, start: [T; 2], end: [T; 2]) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/projection.yaml` | `local_load`, `projected_load` | `values.tsv local_load`, `projected_load` |
//!
//! Input rules (checked first, in this order; `crate::error`): `qx` and `qy` finite (`qx`,
//! `qy`); `start` and `end` finite and `end` not equal to `start` (`start`, `end`: use
//! `crate::element::direction`, which checks them and gives `(c, s, l)`). A result that is
//! not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `local_load` and `projected_load`):
//!
//! ```text
//! (c, s, _) = crate::element::direction(start, end)
//! local_load: [c * qx + s * qy, c * qy - s * qx]
//! projected_load: w = qy * |c|; [s * w, c * w]
//! ```
