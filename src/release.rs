//! Member end releases (hinges): the condensed local stiffness and fixed-end forces.
//!
//! Status: planned. Row `RELEASES` writes this module and its test file `tests/release.rs`,
//! and sets `status: implemented` in `spec/release.yaml`. Nothing else is in this file yet.
//!
//! A released end carries no moment. Static condensation removes the rotation of a released
//! end from the element: the condensed matrix and fixed-end vector have 0 in the row and the
//! column of that rotation.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn released_local_stiffness<T: Float>(e: T, a: T, i: T, l: T, release: Release)
//!     -> Result<[[T; 6]; 6], Error>
//! pub fn released_fixed_end<T: Float>(l: T, fef: [T; 6], release: Release)
//!     -> Result<[T; 6], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/release.yaml` | `released_local_stiffness`, `released_fixed_end` | `values.tsv released_local_stiffness`, `released_fixed_end` |
//!
//! Input rules (checked first, in this order; `crate::error`): `released_local_stiffness`:
//! `e`, `a`, `i`, `l` finite and greater than 0 (names `e`, `a`, `i`, `l`).
//! `released_fixed_end`: `l` finite and greater than 0 (`l`); every value of `fef` finite
//! (`fef`). A result entry that is not finite: `Error::NoValue` (`crate::error::values`).
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `released` and `released_fef`):
//!
//! ```text
//! released_local_stiffness:
//!   k = crate::element::local_matrix(crate::element::parts(e, a, i, l))
//!   the indices r: Neither none; Start 2; End 5; Both 2, then 5
//!   for each r: from a copy c of k: k[x][y] = c[x][y] - c[x][r] * (c[r][y] / c[r][r])
//!               for all x, y; then row r and column r of k are set to 0
//! released_fixed_end (three_half = 3 / (2 * l), inv = 1 / l):
//!   start vector [0, three_half, 1, 0, -three_half, 0.5]
//!   end vector   [0, three_half, 0.5, 0, -three_half, 1]
//!   both vector  [0, inv, 0, 0, -inv, 1]
//!   Neither: fef unchanged; Start: (start vector, r = 2); End: (end vector, r = 5);
//!   Both: (start vector, r = 2), then (both vector, r = 5)
//!   each step: fr = f[r]; f[j] = f[j] - vector[j] * fr for all j; then f[r] = 0
//! ```
//!
//! The release enum is `crate::model::Release` (`Neither`, `Start`, `End`, `Both`).
