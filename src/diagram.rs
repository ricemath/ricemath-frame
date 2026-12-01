//! Results along a member: the section forces and the displacements at a station `x`.
//!
//! Status: planned. Row `SECTION-RESULTS` writes this module and its test file
//! `tests/diagram.rs`, and sets `status: implemented` in `spec/diagram.yaml`. Nothing else
//! is in this file yet.
//!
//! The station `x` is the distance from the start node along the local axis `x`. The member
//! carries a uniform transverse load `w` (along local `y`) and a uniform axial load `n`
//! (along local `x`) over its whole length; other loads are later work.
//!
//! - `section_forces` gives `[N, V, M]`: `N` the axial force (tension positive), `V` the
//!   shear force and `M` the bending moment in the beam convention (`V = V1 + w x` and
//!   `dM/dx = V`; `M` positive when the side of the local axis `-y` is in tension), from the
//!   start end forces `q[0..3] = [N1, V1, M1]` of `frame::member_end_forces` (the values
//!   `q[3..6]` are not used).
//! - `section_deflection` gives `[u, v]`: the displacements along the local axes `x` and
//!   `y`, from the local end displacements `d = [u1, v1, theta1, u2, v2, theta2]` (Hermite
//!   interpolation) plus the deflection of a fixed-fixed beam under `w`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn section_forces<T: Float>(q: [T; 6], w: T, n: T, l: T, x: T) -> Result<[T; 3], Error>
//! pub fn section_deflection<T: Float>(d: [T; 6], e: T, i: T, w: T, l: T, x: T)
//!     -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/diagram.yaml` | `section_forces`, `section_deflection` | `values.tsv section_forces`, `section_deflection` |
//!
//! Input rules (checked first, in this order; `crate::error`): `section_forces`: every value
//! of `q` finite (`q`); `w`, `n` finite (`w`, `n`); `l` finite and greater than 0 (`l`); `x`
//! finite and `0 <= x <= l` (`x`). `section_deflection`: every value of `d` finite (`d`);
//! `e`, `i` finite and greater than 0 (`e`, `i`); `w` finite (`w`); `l` (`l`); `x` (`x`). A
//! result that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `section_forces` and `section_deflection`):
//!
//! ```text
//! section_forces: [-(N1 + n * x), V1 + w * x, x * (V1 + w * x / 2) - M1]
//! section_deflection (xi = x / l, eta = (l - x) / l):
//!   u = u1 * eta + u2 * xi
//!   N1 = eta * eta * (1 + 2 * xi);  N2 = l * (xi * (eta * eta))
//!   N3 = xi * xi * (3 - 2 * xi);    N4 = -(l * (xi * xi * eta))
//!   t = x * (l - x); part = w / (24 * e) / i * (t * t)
//!   v = N1 * v1 + N2 * theta1 + N3 * v2 + N4 * theta2 + part  (added in this order)
//! ```
