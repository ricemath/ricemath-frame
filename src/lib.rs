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
//! Each function is in a module and is also re-exported at the crate root, so both
//! `ricemath_frame::element::frame_local_stiffness` and
//! `ricemath_frame::frame_local_stiffness` name it. The model types are in [`model`] and at the
//! root; the solver of the linear equations is in [`linalg`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_frame::{
//!     bar_forces, fef_axial_point, fef_axial_uniform, fef_couple, fef_linear,
//!     fef_partial_uniform, fef_point, fef_thermal, fef_uniform, frame_global_stiffness,
//!     frame_local_stiffness, frame_solve, local_load, member_end_forces, projected_load,
//!     released_fixed_end, released_local_stiffness, section_deflection, section_forces,
//!     truss_global_stiffness, truss_solve,
//! };
//! ```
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod error;
mod float;
mod number;
mod shape;

pub mod band;
pub mod batch;
pub mod diagram;
pub mod element;
pub mod fixed_end;
pub mod frame;
pub mod frame3d;
pub mod inclined;
pub mod linalg;
pub mod model;
pub mod projection;
pub mod release;
pub mod thermal;
pub mod truss;
pub mod uncertain;
pub mod varying;

pub use error::Error;
pub use float::Float;
pub use model::{Bar, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss, work_len};
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the functions.
pub use varying::{fef_axial_point_ratio, fef_axial_uniform_ratio, fef_linear_ratio};
pub use truss::{bar_forces_ratio};
pub use thermal::{fef_thermal_ratio};
pub use release::{released_fixed_end_ratio, released_local_stiffness_ratio};
pub use projection::{local_load_ratio, projected_load_ratio};
pub use frame::{member_end_forces_ratio};
pub use fixed_end::{fef_couple_ratio, fef_partial_uniform_ratio, fef_point_ratio, fef_uniform_ratio};
pub use element::{frame_global_stiffness_ratio, frame_local_stiffness_ratio, truss_global_stiffness_ratio};
pub use diagram::{section_deflection_ratio, section_forces_ratio};
pub use batch::{
    BatchError, Lane, batch_kernel, fef_couple_batch, fef_point_batch, fef_uniform_batch,
};
pub use diagram::{section_deflection, section_forces};
pub use element::{frame_global_stiffness, frame_local_stiffness, truss_global_stiffness};
pub use fixed_end::{fef_couple, fef_partial_uniform, fef_point, fef_uniform};
pub use frame::{frame_solve, member_end_forces};
pub use projection::{local_load, projected_load};
pub use release::{released_fixed_end, released_local_stiffness};
pub use thermal::fef_thermal;
pub use truss::{bar_forces, truss_solve};
pub use varying::{fef_axial_point, fef_axial_uniform, fef_linear};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
