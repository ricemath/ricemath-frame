//! Fixed-end forces of a linearly varying transverse load and of axial member loads.
//!
//! Status: planned. Row `VARYING-AND-AXIAL-LOADS` writes this module and its test file
//! `tests/varying.rs`, and sets `status: implemented` in `spec/varying.yaml`. Nothing else is
//! in this file yet.
//!
//! The result `[N1, V1, M1, N2, V2, M2]` is in local axes, as in the module `fixed_end`: the
//! forces and moments that the two fixed ends apply to the member. A transverse load is
//! positive along the local axis `y`, an axial load along the local axis `x`; `a` and `b` are
//! distances from the start node.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fef_linear<T: Float>(w1: T, w2: T, a: T, b: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_axial_uniform<T: Float>(n: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_axial_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/varying.yaml` | the three functions | `values.tsv fef_linear`, `fef_axial_uniform`, `fef_axial_point` |
//!
//! Input rules (checked first, in this order; `crate::error`): `fef_linear`: `w1`, `w2`
//! finite (`w1`, `w2`); `l` finite and greater than 0 (`l`); `a` finite and at least 0 (`a`);
//! `b` finite and `a < b <= l` (`b`). `fef_axial_uniform`: `n` finite (`n`); `l` (`l`).
//! `fef_axial_point`: `p` finite (`p`); `l` (`l`); `a` finite and `0 <= a <= l` (`a`). A
//! result that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `fef_linear`, `fef_axial_uniform`,
//! `fef_axial_point`):
//!
//! ```text
//! fef_linear: the load is w1 at x = a and w2 at x = b (linear between). Three-point
//!   Gauss-Legendre on [a, b] (exact for this quartic):
//!   half = (b - a) / 2; mid = a + half; r0 = T::from_f64(0.6).sqrt(); r = r0 * half
//!   points (x, weight, t) in this order: (mid - r, 5/9, -r0), (mid, 8/9, 0), (mid + r, 5/9, r0)
//!   load = (w1 + w2) / 2 + (w2 - w1) / 2 * t
//!   shape with xi = x / l, eta = (l - x) / l:
//!     N1 = eta * eta * (1 + 2 * xi);  N2 = l * (xi * (eta * eta))
//!     N3 = xi * xi * (3 - 2 * xi);    N4 = -(l * (xi * xi * eta))
//!   acc[k] = acc[k] + weight * (load * N_k); then acc[k] = half * acc[k]
//!   result [0, -acc[0], -acc[1], 0, -acc[2], -acc[3]]
//! fef_axial_uniform: v = -(n * l) / 2; [v, 0, 0, v, 0, 0]
//! fef_axial_point: [-(p * ((l - a) / l)), 0, 0, -(p * (a / l)), 0, 0]
//! ```
