//! Fixed-end forces of transverse member loads: uniform, partial uniform, point load, couple.
//!
//! Status: planned. Row `FIXED-END-FORCES` writes this module and its test file
//! `tests/fixed_end.rs`, and sets `status: implemented` in `spec/fixed_end.yaml`. Nothing
//! else is in this file yet.
//!
//! The result `[N1, V1, M1, N2, V2, M2]` is in local axes: the forces and moments that the
//! two fixed ends apply to the member (the `fef` of `crate::model::MemberLoad`). A load is
//! positive in the direction of the local axis `y`; a couple is counterclockwise positive;
//! `a` and `b` are distances from the start node. With the Hermite shape functions `N1..N4`
//! of the transverse displacement (`v1, theta1, v2, theta2`), the fixed-end forces are minus
//! the work-equivalent end loads: `V1 = -int w N1`, `M1 = -int w N2`, `V2 = -int w N3`,
//! `M2 = -int w N4` (a couple uses the derivatives `N'`).
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fef_uniform<T: Float>(w: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_partial_uniform<T: Float>(w: T, a: T, b: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error>
//! pub fn fef_couple<T: Float>(m: T, a: T, l: T) -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/fixed_end.yaml` | the four functions | `values.tsv fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple` |
//!
//! Input rules (checked first, in this order; `crate::error`): the load value (`w`, `p` or
//! `m`) finite; `l` finite and greater than 0 (`l`); `a` finite and at least 0 (`a`); for a
//! point load or a couple `a <= l` (`a`); for a partial load `b` finite, `a < b <= l` (`b`).
//! A result that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! shape(xi, eta) with eta = (l - x) / l (not 1 - xi):
//!   N1 = eta * eta * (1 + 2 * xi);  N2 = l * (xi * (eta * eta))
//!   N3 = xi * xi * (3 - 2 * xi);    N4 = -(l * (xi * xi * eta))
//! fef_uniform: wl = w * l; v = -wl / 2; m = wl * l / 12; [0, v, -m, 0, v, m]
//! fef_partial_uniform: three-point Gauss-Legendre on [a, b] (exact for this cubic):
//!   half = (b - a) / 2; mid = a + half; r0 = sqrt(0.6) (T::from_f64(0.6).sqrt()); r = r0 * half
//!   points (x, weight) in this order: (mid - r, 5/9), (mid, 8/9), (mid + r, 5/9)
//!   acc[k] = acc[k] + weight * (w * N_k(x / l, (l - x) / l)); then acc[k] = half * acc[k]
//!   result [0, -acc[0], -acc[1], 0, -acc[2], -acc[3]]
//! fef_point (xi = a / l, eta = (l - a) / l): [0, -(p*N1), -(p*N2), 0, -(p*N3), -(p*N4)]
//! fef_couple: d1 = -(6 * (xi * eta)) / l; d2 = eta * (1 - 3 * xi); d3 = 6 * (xi * eta) / l;
//!   d4 = xi * (3 * xi - 2); result [0, -(m*d1), -(m*d2), 0, -(m*d3), -(m*d4)]
//! ```
//!
//! The factored forms keep their digits when the load is near an end: the expanded form
//! `1 - 3 xi^2 + 2 xi^3` loses them, and fixture rows reject it (`PLAN.md`, hard cases).
