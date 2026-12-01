//! Linear elastic analysis of plane frames and trusses by the direct stiffness method, for
//! `f32` and `f64`.
//!
//! **Pure mechanics, no design check.** The crate gives displacements, reactions and member
//! forces of a linear elastic model. It does not check a member or a connection against a
//! design standard, and it holds no factor, table or clause of any standard. An engineer
//! must check the model, the loads and every result that is used for a structure.
//!
//! Release 0.1 holds the element stiffness matrices of the Euler-Bernoulli frame element and
//! the truss bar, member end releases (hinges) by static condensation, the fixed-end forces
//! of member loads (uniform, partial, point, couple, linearly varying, axial, thermal), the
//! local components of loads given in global axes, the solvers of a truss and a frame
//! (supports, springs, releases, nodal and member loads) with displacements, reactions and
//! member end forces, and the section forces and displacements along a member. Every
//! function is generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`element`], [`model`] and [`linalg`] are written. Each other function
//! module holds the description of the functions that a row writes; functions are called by
//! their module path, for example `ricemath_frame::element::frame_local_stiffness`.
//!
//! The crate is unit-neutral: the caller gives every quantity in one consistent set of units
//! (for example kN and m). Global axes: `X` to the right, `Y` up, rotations and moments
//! counterclockwise positive. It is `no_std` without the default feature `std`. It allocates
//! nothing: the solvers work in caller slices. All transcendental math goes through `libm`,
//! so results are the same bits on every platform.
//!
//! ```
//! use ricemath_frame::element::frame_local_stiffness;
//! // Test numbers: E = 2e8 kN/m^2, A = 0.004 m^2, I = 8e-5 m^4, l = 4 m.
//! let k = frame_local_stiffness(2.0e8_f64, 0.004, 8.0e-5, 4.0).unwrap();
//! assert!((k[2][2] - 16_000.0).abs() < 1e-9); // 4 EI / l
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;

pub mod diagram;
pub mod element;
pub mod fixed_end;
pub mod frame;
pub mod linalg;
pub mod model;
pub mod projection;
pub mod release;
pub mod thermal;
pub mod truss;
pub mod varying;

pub use error::Error;
pub use float::Float;
pub use model::{Bar, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss, work_len};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use element::{frame_global_stiffness, frame_local_stiffness, truss_global_stiffness};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
