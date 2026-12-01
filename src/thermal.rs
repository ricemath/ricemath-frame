//! Fixed-end forces of a temperature change: a uniform change and a gradient over the depth.
//!
//! Status: planned. Row `THERMAL-AND-LOAD-DIRECTION` writes this module, the module
//! `projection` and their test file `tests/thermal.rs`, and sets `status: implemented` in
//! `spec/thermal.yaml` and `spec/projection.yaml`. Nothing else is in this file yet.
//!
//! The result `[N1, V1, M1, N2, V2, M2]` is in local axes: the forces and moments that the
//! two fixed ends apply to a member with a uniform temperature change `dt` (warmer is
//! positive) and a difference `dt_grad = T(top) - T(bottom)` over the depth `depth` (top is
//! the side of the local axis `y`). `alpha` is the coefficient of thermal expansion. A
//! warmer member pushes on its fixed ends; a warmer top side bends it, and the fixed ends
//! hold it straight.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn fef_thermal<T: Float>(e: T, a: T, i: T, alpha: T, dt: T, dt_grad: T, depth: T)
//!     -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/thermal.yaml` | `fef_thermal` | `values.tsv fef_thermal` |
//!
//! Input rules (checked first, in this order; `crate::error`): `e`, `a`, `i` finite and
//! greater than 0 (`e`, `a`, `i`); `alpha`, `dt`, `dt_grad` finite (`alpha`, `dt`,
//! `dt_grad`); `depth` finite and greater than 0 (`depth`). A result that is not finite:
//! `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `fef_thermal`):
//!
//! ```text
//! nn = e * a * (alpha * dt)
//! mm = e * i * (alpha * dt_grad / depth)
//! result [nn, 0, -mm, -nn, 0, mm]
//! ```
