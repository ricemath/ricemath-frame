//! Thin C layer over `ricemath-frame`, with no formulas of its own.
//! Functions return a status code; fixed-size outputs are written only on success.
//! Caller slices follow the core solver mutation rules, including on errors.
//! Codes encode the error kind plus 256 times the one-based argument position when known.
//! The library keeps no state and is `no_std` without the feature `std`.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_frame::{Error, Release};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_FRAME_OK: i32 = 0;
/// An input is invalid.
pub const RM_FRAME_INVALID_INPUT: i32 = 1;
/// The model is unstable.
pub const RM_FRAME_UNSTABLE: i32 = 2;
/// No finite result exists.
pub const RM_FRAME_NO_VALUE: i32 = 3;
/// A required pointer is null.
pub const RM_FRAME_NULL_POINTER: i32 = 4;
/// The core call panicked.
pub const RM_FRAME_PANIC: i32 = 5;
/// An unrecognized core error.
pub const RM_FRAME_UNKNOWN_ERROR: i32 = 6;
/// Neither end is released.
pub const RM_FRAME_RELEASE_NEITHER: i32 = 0;
/// The start end is released.
pub const RM_FRAME_RELEASE_START: i32 = 1;
/// The end end is released.
pub const RM_FRAME_RELEASE_END: i32 = 2;
/// Both ends are released.
pub const RM_FRAME_RELEASE_BOTH: i32 = 3;

/// The expected integer is valid.
pub const RM_FRAME_DETAIL_EXPECTED: u32 = 1;
/// The found integer is valid.
pub const RM_FRAME_DETAIL_FOUND: u32 = 2;
/// The index is valid, including when it is zero.
pub const RM_FRAME_DETAIL_INDEX: u32 = 4;
/// The expected floating value is valid.
pub const RM_FRAME_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is valid.
pub const RM_FRAME_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error information shared by both precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFrameErrorDetail {
    /// Status code returned by the call.
    pub code: i32,
    /// Bits identifying valid numeric fields; other numeric fields are zero.
    pub set: u32,
    /// Expected integer, when its bit is set.
    pub expected: u64,
    /// Found integer, when its bit is set.
    pub found: u64,
    /// Core index, when its bit is set.
    pub index: u64,
    /// Expected floating value, when its bit is set.
    pub expected_value: f64,
    /// Found floating value, when its bit is set.
    pub found_value: f64,
    /// Core field name as nul-terminated UTF-8, with zero trailing bytes.
    pub field: [c_char; 32],
    /// Reason as nul-terminated UTF-8, with zero trailing bytes.
    pub reason: [c_char; 128],
}

/// Small error carried until the C boundary writes caller-owned details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    index: Option<u64>,
}

fn copy_text<const N: usize>(target: &mut [c_char; N], text: &str) {
    target.fill(0);
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in target.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

impl Fault {
    /// Expands this fault into a fully initialized C detail struct.
    #[must_use]
    pub fn detail(&self) -> RmFrameErrorDetail {
        let mut detail = RmFrameErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(index) = self.index {
            detail.set = RM_FRAME_DETAIL_INDEX;
            detail.index = index;
        }
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}

/// Preserves core field names and reasons alongside the mapped C status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: error_code(e, inputs),
        field: "",
        reason: "",
        index: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::Unstable { dof } => fault.index = u64::try_from(*dof).ok(),
        Error::NoValue { reason } => fault.reason = reason,
        _ => {}
    }
    fault
}

unsafe fn finish(result: Result<(), Fault>, detail: *mut RmFrameErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
        index: None,
    });
    if !detail.is_null() {
        // SAFETY: the C caller guarantees a separate aligned writable struct.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}

fn argument_code(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|input| *input == name)
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|offset| kind.checked_add(offset))
        .unwrap_or(kind)
}

/// Maps a core error to a kind and, when known, its argument position.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let name = match *name {
                "nodes" | "bars" | "members" | "supports" | "loads" | "member_loads" => "model",
                name => name,
            };
            argument_code(RM_FRAME_INVALID_INPUT, name, inputs)
        }
        Error::Unstable { .. } => RM_FRAME_UNSTABLE,
        Error::NoValue { .. } => RM_FRAME_NO_VALUE,
        _ => RM_FRAME_UNKNOWN_ERROR,
    }
}

/// Converts the four C release codes to core releases.
#[must_use]
pub fn release_of(code: i32) -> Option<Release> {
    match code {
        RM_FRAME_RELEASE_NEITHER => Some(Release::Neither),
        RM_FRAME_RELEASE_START => Some(Release::Start),
        RM_FRAME_RELEASE_END => Some(Release::End),
        RM_FRAME_RELEASE_BOTH => Some(Release::Both),
        _ => None,
    }
}

fn invoke<T>(inputs: &[&str], call: impl FnOnce() -> Result<T, Error>) -> Result<T, Fault> {
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_FRAME_PANIC,
            field: "",
            reason: "the library had an internal error",
            index: None,
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, inputs))
}

/// Extracts the error kind from a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_error_kind(code: i32) -> i32 {
    code & 255
}

/// Returns a static nul-terminated name for the error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_error_kind_name(code: i32) -> *const c_char {
    match rm_frame_error_kind(code) {
        RM_FRAME_OK => c"ok",
        RM_FRAME_INVALID_INPUT => c"invalid_input",
        RM_FRAME_UNSTABLE => c"unstable",
        RM_FRAME_NO_VALUE => c"no_value",
        RM_FRAME_NULL_POINTER => c"null_pointer",
        RM_FRAME_PANIC => c"panic",
        RM_FRAME_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

static VERSION: [u8; ricemath_frame::VERSION.len() + 1] = const {
    let mut bytes = [0; ricemath_frame::VERSION.len() + 1];
    let mut source = ricemath_frame::VERSION.as_bytes();
    let mut target: &mut [u8] = &mut bytes;
    while let (Some((value, rest)), Some((slot, remaining))) =
        (source.split_first(), target.split_first_mut())
    {
        *slot = *value;
        source = rest;
        target = remaining;
    }
    bytes
};

/// Returns the core version as a static nul-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

macro_rules! export {
    ($doc:literal, $name:ident, $core:path, $t:ty, ($($arg:ident: $ty:ty),*), $out:ty,
     [$($pointer:ident),*], [$($release:ident)?], [$($value:ident),*]) => {
        #[doc = $doc]
        /// Returns a status code; the output is written only on success.
        /// # Safety
        /// Each non-null pointer must be aligned and valid for its declared array.
        /// Inputs must be readable and the output writable, without concurrent access.
        /// `detail` is null, or aligned and valid for a write of one struct, and it
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $out,
                                      detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &[$(stringify!($arg),)* "out"];
            let result = (|| {
                $(if $pointer.is_null() {
                    return Err(Fault {
                        code: argument_code(RM_FRAME_NULL_POINTER, stringify!($pointer), inputs),
                        field: stringify!($pointer), reason: "the pointer is null", index: None,
                    });
                })*
                if out.is_null() {
                    return Err(Fault { code: argument_code(RM_FRAME_NULL_POINTER, "out", inputs),
                        field: "out", reason: "the pointer is null", index: None });
                }
                $(let Some($release) = release_of($release) else {
                    return Err(Fault {
                        code: argument_code(RM_FRAME_INVALID_INPUT, stringify!($release), inputs),
                        field: "release", reason: "the code is not 0, 1, 2 or 3", index: None,
                    });
                };)?
                $(// SAFETY: the caller guarantees a readable aligned array; null was rejected.
                let $pointer = unsafe { *$pointer };)*
                let value = invoke(inputs, || $core($($value),*))?;
                // SAFETY: the caller guarantees a writable aligned array; null was rejected.
                unsafe { out.write(value) };
                Ok(())
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! s4m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $i:ident, $l:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $i: f64, $l: f64), [[f64; 6]; 6], [], [], [$e, $a, $i, $l]);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $i: f32, $l: f32), [[f32; 6]; 6], [], [], [$e, $a, $i, $l]);
    };
}
macro_rules! s3p2m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $i:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $i: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [[f64; 6]; 6], [$start, $end], [], [$e, $a, $i, $start, $end]);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $i: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [[f32; 6]; 6], [$start, $end], [], [$e, $a, $i, $start, $end]);
    };
}
macro_rules! s2p2m4 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [[f64; 4]; 4], [$start, $end], [], [$e, $a, $start, $end]);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [[f32; 4]; 4], [$start, $end], [], [$e, $a, $start, $end]);
    };
}
macro_rules! s4rm6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $i:ident, $l:ident, $release:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $i: f64, $l: f64, $release: i32), [[f64; 6]; 6], [], [$release], [$e, $a, $i, $l, $release]);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $i: f32, $l: f32, $release: i32), [[f32; 6]; 6], [], [$release], [$e, $a, $i, $l, $release]);
    };
}
macro_rules! s1v6rv6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $l:ident, $fef:ident, $release:ident) => {
        export!($doc, $f64, $core, f64, ($l: f64, $fef: *const [f64; 6], $release: i32), [f64; 6], [$fef], [$release], [$l, $fef, $release]);
        export!($doc, $f32, $core, f32, ($l: f32, $fef: *const [f32; 6], $release: i32), [f32; 6], [$fef], [$release], [$l, $fef, $release]);
    };
}
macro_rules! s2p2v2 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $qx:ident, $qy:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($qx: f64, $qy: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [f64; 2], [$start, $end], [], [$qx, $qy, $start, $end]);
        export!($doc, $f32, $core, f32, ($qx: f32, $qy: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [f32; 2], [$start, $end], [], [$qx, $qy, $start, $end]);
    };
}
macro_rules! s1p2v2 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $qy:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($qy: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [f64; 2], [$start, $end], [], [$qy, $start, $end]);
        export!($doc, $f32, $core, f32, ($qy: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [f32; 2], [$start, $end], [], [$qy, $start, $end]);
    };
}
#[rustfmt::skip]
s4m6!("Local stiffness matrix of a frame member, row-major 6 x 6.", rm_frame_frame_local_stiffness, rm_frame_frame_local_stiffness_f32, ricemath_frame::element::frame_local_stiffness, e, a, i, l);
#[rustfmt::skip]
s3p2m6!("Global stiffness matrix of a frame member, row-major 6 x 6.", rm_frame_frame_global_stiffness, rm_frame_frame_global_stiffness_f32, ricemath_frame::element::frame_global_stiffness, e, a, i, start, end);
#[rustfmt::skip]
s2p2m4!("Global stiffness matrix of a truss bar, row-major 4 x 4.", rm_frame_truss_global_stiffness, rm_frame_truss_global_stiffness_f32, ricemath_frame::element::truss_global_stiffness, e, a, start, end);
#[rustfmt::skip]
s4rm6!("Released local stiffness, row-major 6 x 6.", rm_frame_released_local_stiffness, rm_frame_released_local_stiffness_f32, ricemath_frame::release::released_local_stiffness, e, a, i, l, release);
#[rustfmt::skip]
s1v6rv6!("Released fixed-end forces.", rm_frame_released_fixed_end, rm_frame_released_fixed_end_f32, ricemath_frame::release::released_fixed_end, l, fef, release);
#[rustfmt::skip]
s2p2v2!("Local components of a global load.", rm_frame_local_load, rm_frame_local_load_f32, ricemath_frame::projection::local_load, qx, qy, start, end);
#[rustfmt::skip]
s1p2v2!("Local components of a projected load.", rm_frame_projected_load, rm_frame_projected_load_f32, ricemath_frame::projection::projected_load, qy, start, end);

macro_rules! scalars_v6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        export!($doc, $f64, $core, f64, ($($arg: f64),+), [f64; 6], [], [], [$($arg),+]);
        export!($doc, $f32, $core, f32, ($($arg: f32),+), [f32; 6], [], [], [$($arg),+]);
    };
}
macro_rules! vector_scalars {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $len:literal, $vector:ident, $($arg:ident),+) => {
        export!($doc, $f64, $core, f64, ($vector: *const [f64; 6], $($arg: f64),+), [f64; $len], [$vector], [], [$vector, $($arg),+]);
        export!($doc, $f32, $core, f32, ($vector: *const [f32; 6], $($arg: f32),+), [f32; $len], [$vector], [], [$vector, $($arg),+]);
    };
}
#[rustfmt::skip]
scalars_v6!("Uniform transverse fixed-end forces [N1, V1, M1, N2, V2, M2], in consistent caller units.", rm_frame_fef_uniform, rm_frame_fef_uniform_f32, ricemath_frame::fixed_end::fef_uniform, w, l);
#[rustfmt::skip]
scalars_v6!("Partial uniform fixed-end forces on [a, b], in consistent caller units.", rm_frame_fef_partial_uniform, rm_frame_fef_partial_uniform_f32, ricemath_frame::fixed_end::fef_partial_uniform, w, a, b, l);
#[rustfmt::skip]
scalars_v6!("Transverse point-load fixed-end forces, in consistent caller units.", rm_frame_fef_point, rm_frame_fef_point_f32, ricemath_frame::fixed_end::fef_point, p, a, l);
#[rustfmt::skip]
scalars_v6!("Couple fixed-end forces, in consistent caller units.", rm_frame_fef_couple, rm_frame_fef_couple_f32, ricemath_frame::fixed_end::fef_couple, m, a, l);
#[rustfmt::skip]
scalars_v6!("Linear transverse-load fixed-end forces on [a, b], in consistent caller units.", rm_frame_fef_linear, rm_frame_fef_linear_f32, ricemath_frame::varying::fef_linear, w1, w2, a, b, l);
#[rustfmt::skip]
scalars_v6!("Uniform axial-load fixed-end forces, in consistent caller units.", rm_frame_fef_axial_uniform, rm_frame_fef_axial_uniform_f32, ricemath_frame::varying::fef_axial_uniform, n, l);
#[rustfmt::skip]
scalars_v6!("Axial point-load fixed-end forces, in consistent caller units.", rm_frame_fef_axial_point, rm_frame_fef_axial_point_f32, ricemath_frame::varying::fef_axial_point, p, a, l);
#[rustfmt::skip]
scalars_v6!("Thermal fixed-end forces, in consistent caller force, length and temperature units.", rm_frame_fef_thermal, rm_frame_fef_thermal_f32, ricemath_frame::thermal::fef_thermal, e, a, i, alpha, dt, dt_grad, depth);
#[rustfmt::skip]
vector_scalars!("Local section forces [N, V, M] at x, in consistent caller units.", rm_frame_section_forces, rm_frame_section_forces_f32, ricemath_frame::diagram::section_forces, 3, q, w, n, l, x);
#[rustfmt::skip]
vector_scalars!("Local section displacements [u, v] at x, in consistent caller units.", rm_frame_section_deflection, rm_frame_section_deflection_f32, ricemath_frame::diagram::section_deflection, 2, d, e, i, w, l, x);
#[rustfmt::skip]
vector_scalars!("Local section forces [N, V, M] at x for a point load, in consistent caller units.", rm_frame_section_forces_point, rm_frame_section_forces_point_f32, ricemath_frame::diagram::section_forces_point, 3, q, p, a, l, x);
#[rustfmt::skip]
vector_scalars!("Local section forces [N, V, M] at x for a linear load, in consistent caller units.", rm_frame_section_forces_linear, rm_frame_section_forces_linear_f32, ricemath_frame::diagram::section_forces_linear, 3, q, w1, w2, a, b, l, x);
#[rustfmt::skip]
vector_scalars!("Local section forces [N, V, M] at x for a couple, in consistent caller units.", rm_frame_section_forces_couple, rm_frame_section_forces_couple_f32, ricemath_frame::diagram::section_forces_couple, 3, q, m, a, l, x);
#[rustfmt::skip]
vector_scalars!("Local section displacements [u, v] at x for a point load, in consistent caller units.", rm_frame_section_deflection_point, rm_frame_section_deflection_point_f32, ricemath_frame::diagram::section_deflection_point, 2, d, e, i, p, a, l, x);
#[rustfmt::skip]
vector_scalars!("Local section displacements [u, v] at x for a couple, in consistent caller units.", rm_frame_section_deflection_couple, rm_frame_section_deflection_couple_f32, ricemath_frame::diagram::section_deflection_couple, 2, d, e, i, m, a, l, x);
fn deflection_linear<T: ricemath_frame::Float>(
    d: [T; 6],
    e: T,
    i: T,
    load: [T; 4],
    l: T,
    x: T,
) -> Result<[T; 2], Error> {
    let [w1, w2, a, b] = load;
    let load = ricemath_frame::diagram::LinearLoad { w1, w2, a, b };
    ricemath_frame::diagram::section_deflection_linear(d, e, i, load, l, x)
}
#[rustfmt::skip]
export!("Local section displacements [u, v] at x for a linear load [w1, w2, a, b], in consistent caller units.", rm_frame_section_deflection_linear, deflection_linear, f64, (d: *const [f64; 6], e: f64, i: f64, load: *const [f64; 4], l: f64, x: f64), [f64; 2], [d, load], [], [d, e, i, load, l, x]);
#[rustfmt::skip]
export!("Local section displacements [u, v] at x for a linear load [w1, w2, a, b], in consistent caller units.", rm_frame_section_deflection_linear_f32, deflection_linear, f32, (d: *const [f32; 6], e: f32, i: f32, load: *const [f32; 4], l: f32, x: f32), [f32; 2], [d, load], [], [d, e, i, load, l, x]);

macro_rules! ldlt_export {
    ($name:ident, $t:ty) => {
        /// Solves A x = b in consistent caller units; a holds factors and b holds x.
        /// The row-major `a` slice has `a_len` entries and `b` has `n` entries.
        /// Both slices may be modified on a core error, as in the Rust solver.
        /// # Safety
        /// Non-null a and b must be aligned, writable for their declared lengths,
        /// and disjoint, with no concurrent access. Each length in bytes must fit
        /// in isize, and each slice must lie in one allocation, even when empty.
        /// detail is null or a separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            a: *mut $t,
            a_len: usize,
            b: *mut $t,
            n: usize,
            detail: *mut RmFrameErrorDetail,
        ) -> i32 {
            let inputs = &["a", "a_len", "b", "n"];
            let result = (|| {
                for (name, null) in [("a", a.is_null()), ("b", b.is_null())] {
                    if null {
                        return Err(Fault {
                            code: argument_code(RM_FRAME_NULL_POINTER, name, inputs),
                            field: name,
                            reason: "the pointer is null",
                            index: None,
                        });
                    }
                }
                // SAFETY: the caller guarantees separate writable slices of these lengths.
                let (a, b) = unsafe {
                    (
                        core::slice::from_raw_parts_mut(a, a_len),
                        core::slice::from_raw_parts_mut(b, n),
                    )
                };
                invoke(inputs, || ricemath_frame::linalg::ldlt_solve(a, b))
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
    };
}
ldlt_export!(rm_frame_ldlt_solve, f64);
ldlt_export!(rm_frame_ldlt_solve_f32, f32);

macro_rules! frame3d_exports {
    ($t:ty, $rot:ident, $local:ident, $global:ident, $amp:ident, $comb:ident) => {
        #[rustfmt::skip]
        export!("Local axes of a 3-D member as a row-major 3 x 3 matrix.", $rot, ricemath_frame::frame3d::rotation, $t, (start: *const [$t; 3], end: *const [$t; 3], up: *const [$t; 3]), [[$t; 3]; 3], [start, end, up], [], [start, end, up]);
        #[rustfmt::skip]
        export!("Local stiffness of a 3-D member, row-major 12 x 12, in consistent caller units.", $local, ricemath_frame::frame3d::local_stiffness, $t, (e: $t, g: $t, area: $t, iy: $t, iz: $t, j: $t, l: $t), [[$t; 12]; 12], [], [], [e, g, area, iy, iz, j, l]);
        #[rustfmt::skip]
        export!("Global stiffness of a 3-D member, row-major 12 x 12, in consistent caller units.", $global, ricemath_frame::frame3d::global_stiffness, $t, (e: $t, g: $t, area: $t, iy: $t, iz: $t, j: $t, start: *const [$t; 3], end: *const [$t; 3], up: *const [$t; 3]), [[$t; 12]; 12], [start, end, up], [], [e, g, area, iy, iz, j, start, end, up]);
        #[rustfmt::skip]
        export!("Amplified first-order P-Delta result, `first_order` / (1 - p / `p_cr`).", $amp, ricemath_frame::frame3d::amplify_p_delta_af, $t, (first_order: $t, p: $t, p_cr: $t), $t, [], [], [first_order, p, p_cr]);
        /// Linear combination of `count` result vectors of `len` entries each.
        /// `cases` is row-major with `count * len` entries; `factors` holds `count`.
        /// At most 64 cases are allowed.
        /// # Safety
        /// Non-null pointers must be aligned and valid for their declared lengths;
        /// `out` is writable and disjoint from the others. `detail` is null or a
        /// separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $comb(cases: *const $t, factors: *const $t, count: usize,
                                       len: usize, out: *mut $t,
                                       detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["cases", "factors", "count", "len", "out"];
            let result = (|| {
                for (name, null) in [("cases", cases.is_null()), ("factors", factors.is_null()), ("out", out.is_null())] {
                    if null {
                        return Err(Fault {
                            code: argument_code(RM_FRAME_NULL_POINTER, name, inputs),
                            field: name, reason: "the pointer is null", index: None,
                        });
                    }
                }
                let total = count.checked_mul(len).ok_or(Fault {
                    code: argument_code(RM_FRAME_INVALID_INPUT, "len", inputs),
                    field: "len", reason: "count * len overflows", index: None,
                })?;
                // SAFETY: the caller guarantees readable slices of these lengths; null was rejected.
                let (flat, factors) = unsafe { (core::slice::from_raw_parts(cases, total), core::slice::from_raw_parts(factors, count)) };
                // SAFETY: the caller guarantees a separate writable slice; null was rejected.
                let out = unsafe { core::slice::from_raw_parts_mut(out, len) };
                if count > 64 {
                    return Err(Fault { code: argument_code(RM_FRAME_INVALID_INPUT, "count", inputs),
                        field: "count", reason: "at most 64 cases are allowed", index: None });
                }
                let mut rows: [&[$t]; 64] = [&[]; 64];
                if len > 0 {
                    for (row, chunk) in rows.iter_mut().zip(flat.chunks_exact(len)) {
                        *row = chunk;
                    }
                }
                let used = rows.get(..count).unwrap_or(&[]);
                invoke(inputs, || ricemath_frame::frame3d::combine(used, factors, out))
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
frame3d_exports!(f64, rm_frame_frame3d_rotation, rm_frame_frame3d_local_stiffness, rm_frame_frame3d_global_stiffness, rm_frame_frame3d_amplify_p_delta_af, rm_frame_frame3d_combine);
#[rustfmt::skip]
frame3d_exports!(f32, rm_frame_frame3d_rotation_f32, rm_frame_frame3d_local_stiffness_f32, rm_frame_frame3d_global_stiffness_f32, rm_frame_frame3d_amplify_p_delta_af_f32, rm_frame_frame3d_combine_f32);

const fn too_large(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "the size must fit in usize",
    }
}
fn square_fits(n: usize, name: &'static str) -> Result<(), Error> {
    n.checked_mul(n).map(|_| ()).ok_or(too_large(name))
}
fn node_fits(node: usize) -> Result<(), Error> {
    node.checked_mul(3)
        .and_then(|at| at.checked_add(3))
        .map(|_| ())
        .ok_or(too_large("node"))
}
fn band_fits(n: usize, bw: usize) -> Result<(), Error> {
    bw.checked_add(1)
        .and_then(|w| n.checked_mul(w))
        .map(|_| ())
        .ok_or(too_large("bw"))
}

/// The core `inclined_restrain` with sizes that cannot overflow.
/// # Errors
/// Those of the core; `node` or `f` when an index does not fit in `usize`.
pub fn checked_inclined_restrain<T: ricemath_frame::Float>(
    k: &mut [T],
    f: &mut [T],
    node: usize,
    cos: T,
    sin: T,
) -> Result<(), Error> {
    square_fits(f.len(), "f")?;
    node_fits(node)?;
    ricemath_frame::inclined::inclined_restrain(k, f, node, cos, sin)
}

/// The core `inclined_restore` with sizes that cannot overflow.
/// # Errors
/// Those of the core; `node` when an index does not fit in `usize`.
pub fn checked_inclined_restore<T: ricemath_frame::Float>(
    v: &mut [T],
    node: usize,
    cos: T,
    sin: T,
) -> Result<(), Error> {
    node_fits(node)?;
    ricemath_frame::inclined::inclined_restore(v, node, cos, sin)
}

/// The core `half_bandwidth` with sizes that cannot overflow.
/// # Errors
/// Those of the core; `n` when `n * n` does not fit in `usize`.
pub fn checked_half_bandwidth<T: ricemath_frame::Float>(a: &[T], n: usize) -> Result<usize, Error> {
    square_fits(n, "n")?;
    ricemath_frame::band::half_bandwidth(a, n)
}

/// The core `band_from_dense` with sizes that cannot overflow.
/// # Errors
/// Those of the core; `n` or `bw` when a size does not fit in `usize`.
pub fn checked_band_from_dense<T: ricemath_frame::Float>(
    a: &[T],
    n: usize,
    bw: usize,
    band: &mut [T],
) -> Result<(), Error> {
    square_fits(n, "n")?;
    band_fits(n, bw)?;
    ricemath_frame::band::band_from_dense(a, n, bw, band)
}

/// The core `band_ldlt_solve` with sizes that cannot overflow.
/// # Errors
/// Those of the core; `bw` when `n * (bw + 1)` does not fit in `usize`.
pub fn checked_band_ldlt_solve<T: ricemath_frame::Float>(
    band: &mut [T],
    bw: usize,
    b: &mut [T],
) -> Result<(), Error> {
    band_fits(b.len(), bw)?;
    ricemath_frame::band::band_ldlt_solve(band, bw, b)
}

/// Rejects the first null pointer of a hand-written export.
fn non_null(list: &[(&'static str, bool)], inputs: &[&str]) -> Result<(), Fault> {
    match list.iter().find(|(_, null)| *null) {
        Some((name, _)) => Err(Fault {
            code: argument_code(RM_FRAME_NULL_POINTER, name, inputs),
            field: name,
            reason: "the pointer is null",
            index: None,
        }),
        None => Ok(()),
    }
}

macro_rules! inclined_band_exports {
    ($t:ty, $rot:ident, $restrain:ident, $restore:ident, $half:ident, $dense:ident, $solve:ident) => {
        #[rustfmt::skip]
        export!("Node rotation T of an inclined support as a row-major 3 x 3 matrix.", $rot, ricemath_frame::inclined::inclined_rotation, $t, (cos: $t, sin: $t), [[$t; 3]; 3], [], [], [cos, sin]);
        /// Rotates node `node` of the dense system and fixes its local y dof.
        /// The row-major `k` has `k_len` entries and `f` has `n` entries.
        /// # Safety
        /// Non-null `k` and `f` must be aligned, writable for their lengths and disjoint.
        /// `detail` is null or a separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $restrain(k: *mut $t, k_len: usize, f: *mut $t, n: usize,
                                           node: usize, cos: $t, sin: $t,
                                           detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["k", "k_len", "f", "n", "node", "cos", "sin"];
            let result = (|| {
                non_null(&[("k", k.is_null()), ("f", f.is_null())], inputs)?;
                // SAFETY: the caller guarantees separate writable slices of these lengths.
                let (k, f) = unsafe { (core::slice::from_raw_parts_mut(k, k_len), core::slice::from_raw_parts_mut(f, n)) };
                invoke(inputs, || checked_inclined_restrain(k, f, node, cos, sin))
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
        /// Rotates the local values of node `node` in `v` (`n` entries) back to global axes.
        /// # Safety
        /// Non-null `v` must be aligned and writable for `n` entries.
        /// `detail` is null or a separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $restore(v: *mut $t, n: usize, node: usize, cos: $t, sin: $t,
                                          detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["v", "n", "node", "cos", "sin"];
            let result = (|| {
                non_null(&[("v", v.is_null())], inputs)?;
                // SAFETY: the caller guarantees a writable slice of this length; null was rejected.
                let v = unsafe { core::slice::from_raw_parts_mut(v, n) };
                invoke(inputs, || checked_inclined_restore(v, node, cos, sin))
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
        /// Half-bandwidth of the row-major `n x n` matrix `a` of `a_len` entries.
        /// `out` is written only on success.
        /// # Safety
        /// Non-null pointers must be aligned and valid for their declared lengths;
        /// `out` is writable and disjoint from `a`. `detail` is null or a separate
        /// aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $half(a: *const $t, a_len: usize, n: usize, out: *mut usize,
                                       detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["a", "a_len", "n", "out"];
            let result = (|| {
                non_null(&[("a", a.is_null()), ("out", out.is_null())], inputs)?;
                // SAFETY: the caller guarantees a readable slice of this length; null was rejected.
                let a = unsafe { core::slice::from_raw_parts(a, a_len) };
                let value = invoke(inputs, || checked_half_bandwidth(a, n))?;
                // SAFETY: the caller guarantees a writable value; null was rejected.
                unsafe { out.write(value) };
                Ok(())
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
        /// Copies the lower band of the dense `a` into `band` of `band_len` entries.
        /// # Safety
        /// Non-null `a` must be readable and `band` writable for their lengths, aligned
        /// and disjoint. `detail` is null or a separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $dense(a: *const $t, a_len: usize, n: usize, bw: usize,
                                        band: *mut $t, band_len: usize,
                                        detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["a", "a_len", "n", "bw", "band", "band_len"];
            let result = (|| {
                non_null(&[("a", a.is_null()), ("band", band.is_null())], inputs)?;
                // SAFETY: the caller guarantees separate slices of these lengths.
                let (a, band) = unsafe { (core::slice::from_raw_parts(a, a_len), core::slice::from_raw_parts_mut(band, band_len)) };
                invoke(inputs, || checked_band_from_dense(a, n, bw, band))
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
        /// Banded LDL^T solve: `b` (`n` entries) holds x and `band` holds the factors.
        /// Both may be modified on a core error, as in the Rust solver.
        /// # Safety
        /// Non-null `band` and `b` must be aligned, writable for their lengths and
        /// disjoint. `detail` is null or a separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $solve(band: *mut $t, band_len: usize, bw: usize, b: *mut $t,
                                        n: usize, detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["band", "band_len", "bw", "b", "n"];
            let result = (|| {
                non_null(&[("band", band.is_null()), ("b", b.is_null())], inputs)?;
                // SAFETY: the caller guarantees separate writable slices of these lengths.
                let (band, b) = unsafe { (core::slice::from_raw_parts_mut(band, band_len), core::slice::from_raw_parts_mut(b, n)) };
                invoke(inputs, || checked_band_ldlt_solve(band, bw, b))
            })();
            // SAFETY: the caller guarantees that detail is null or a separate writable struct.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
inclined_band_exports!(f64, rm_frame_inclined_rotation, rm_frame_inclined_restrain, rm_frame_inclined_restore, rm_frame_half_bandwidth, rm_frame_band_from_dense, rm_frame_band_ldlt_solve);
#[rustfmt::skip]
inclined_band_exports!(f32, rm_frame_inclined_rotation_f32, rm_frame_inclined_restrain_f32, rm_frame_inclined_restore_f32, rm_frame_half_bandwidth_f32, rm_frame_band_from_dense_f32, rm_frame_band_ldlt_solve_f32);

fn checked_work_len(n: usize) -> Result<usize, Error> {
    n.checked_add(1)
        .and_then(|next| n.checked_mul(next))
        .ok_or(Error::InvalidInput {
            name: "n",
            reason: "n * (n + 1) must fit in usize",
        })?;
    Ok(ricemath_frame::model::work_len(n))
}
#[rustfmt::skip]
export!("Work slice length for n degrees of freedom (a count, independent of units).", rm_frame_work_len, checked_work_len, usize, (n: usize), usize, [], [], [n]);

macro_rules! scalars_m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        export!($doc, $f64, $core, f64, ($($arg: f64),+), [[f64; 6]; 6], [], [], [$($arg),+]);
        export!($doc, $f32, $core, f32, ($($arg: f32),+), [[f32; 6]; 6], [], [], [$($arg),+]);
    };
}
macro_rules! s1p2m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $n:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($n: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [[f64; 6]; 6], [$start, $end], [], [$n, $start, $end]);
        export!($doc, $f32, $core, f32, ($n: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [[f32; 6]; 6], [$start, $end], [], [$n, $start, $end]);
    };
}
macro_rules! s5p2m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $g:ident, $a:ident, $s:ident, $i:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $g: f64, $a: f64, $s: f64, $i: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [[f64; 6]; 6], [$start, $end], [], [$e, $g, $a, $s, $i, $start, $end]);
        export!($doc, $f32, $core, f32, ($e: f32, $g: f32, $a: f32, $s: f32, $i: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [[f32; 6]; 6], [$start, $end], [], [$e, $g, $a, $s, $i, $start, $end]);
    };
}
macro_rules! s5v6v6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $i:ident, $l:ident, $k1:ident, $k2:ident, $fef:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $i: f64, $l: f64, $k1: f64, $k2: f64, $fef: *const [f64; 6]), [f64; 6], [$fef], [], [$e, $i, $l, $k1, $k2, $fef]);
        export!($doc, $f32, $core, f32, ($e: f32, $i: f32, $l: f32, $k1: f32, $k2: f32, $fef: *const [f32; 6]), [f32; 6], [$fef], [], [$e, $i, $l, $k1, $k2, $fef]);
    };
}
#[rustfmt::skip]
scalars_m6!("Local geometric stiffness of a frame member, row-major 6 x 6.", rm_frame_frame_local_geometric_stiffness, rm_frame_frame_local_geometric_stiffness_f32, ricemath_frame::element::frame_local_geometric_stiffness, n, l);
#[rustfmt::skip]
s1p2m6!("Global geometric stiffness of a frame member, row-major 6 x 6.", rm_frame_frame_global_geometric_stiffness, rm_frame_frame_global_geometric_stiffness_f32, ricemath_frame::element::frame_global_geometric_stiffness, n, start, end);
#[rustfmt::skip]
scalars_m6!("Timoshenko local stiffness, row-major 6 x 6.", rm_frame_timoshenko_local_stiffness, rm_frame_timoshenko_local_stiffness_f32, ricemath_frame::release::timoshenko_local_stiffness, e, g, a, a_shear, i, l);
#[rustfmt::skip]
s5p2m6!("Timoshenko global stiffness, row-major 6 x 6.", rm_frame_timoshenko_global_stiffness, rm_frame_timoshenko_global_stiffness_f32, ricemath_frame::release::timoshenko_global_stiffness, e, g, a, a_shear, i, start, end);
#[rustfmt::skip]
scalars_m6!("Local stiffness with end rotation springs, row-major 6 x 6.", rm_frame_spring_local_stiffness, rm_frame_spring_local_stiffness_f32, ricemath_frame::release::spring_local_stiffness, e, a, i, l, k1, k2);
#[rustfmt::skip]
s5v6v6!("Fixed-end forces with end rotation springs.", rm_frame_spring_fixed_end, rm_frame_spring_fixed_end_f32, ricemath_frame::release::spring_fixed_end, e, i, l, k1, k2, fef);

fn checked_slices(n: usize, work: usize, disp: usize, react: usize) -> Result<usize, Error> {
    // SAFETY: a slice of a zero-sized type is valid for any length at a dangling aligned pointer.
    let make = |len| unsafe {
        core::slice::from_raw_parts(core::ptr::NonNull::<()>::dangling().as_ptr(), len)
    };
    ricemath_frame::model::check_slices(n, make(work), make(disp), make(react))?;
    Ok(n)
}
#[rustfmt::skip]
export!("Checks the slice lengths of a solve: work, disp and react are lengths in values.", rm_frame_check_slices, checked_slices, usize, (n: usize, work: usize, disp: usize, react: usize), usize, [], [], [n, work, disp, react]);
#[rustfmt::skip]
export!("Checks the slice lengths of a solve: work, disp and react are lengths in values.", rm_frame_check_slices_f32, checked_slices, usize, (n: usize, work: usize, disp: usize, react: usize), usize, [], [], [n, work, disp, react]);

macro_rules! c_model_struct {
    ($name:ident, $doc:literal, $($field:ident: $ty:ty => $description:literal),+ $(,)?) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> { $(#[doc = $description] pub $field: $ty),+ }
    };
}
#[rustfmt::skip]
c_model_struct!(RmFrameBar, "C axial bar, in consistent model units.", start: usize => "Start node index.", end: usize => "End node index.", e: T => "Elastic modulus.", area: T => "Cross-section area.");
#[rustfmt::skip]
c_model_struct!(RmFrameMember, "C bending member, in consistent model units.", start: usize => "Start node index.", end: usize => "End node index.", e: T => "Elastic modulus.", area: T => "Cross-section area.", inertia: T => "Second moment of area.", release: i32 => "Release code, 0 through 3.");
#[rustfmt::skip]
c_model_struct!(RmFrameSupport, "C support, ordered x, y, rotation.", node: usize => "Node index.", fix: [i32; 3] => "Fixed flags, each 0 or 1; truss rotation must be 0.", spring: [T; 3] => "Spring stiffnesses; truss rotation must be zero.");
#[rustfmt::skip]
c_model_struct!(RmFrameNodalLoad, "C nodal load, in global axes.", node: usize => "Node index.", force: [T; 3] => "Forces Fx, Fy and moment Mz; truss moment must be zero.");
#[rustfmt::skip]
c_model_struct!(RmFrameMemberLoad, "C member load, in local axes.", member: usize => "Member index.", fef: [T; 6] => "Fixed-end forces N1, V1, M1, N2, V2, M2 before releases.");
#[rustfmt::skip]
c_model_struct!(RmFrameTruss, "C plane truss; null arrays require zero counts.", nodes: *const [T; 2] => "Node coordinates x, y.", n_nodes: usize => "Node count.", bars: *const RmFrameBar<T> => "Bar array.", n_bars: usize => "Bar count.", supports: *const RmFrameSupport<T> => "Support array.", n_supports: usize => "Support count.", loads: *const RmFrameNodalLoad<T> => "Nodal load array.", n_loads: usize => "Nodal load count.");
#[rustfmt::skip]
c_model_struct!(RmFrameFrame, "C plane frame; null arrays require zero counts.", nodes: *const [T; 2] => "Node coordinates x, y.", n_nodes: usize => "Node count.", members: *const RmFrameMember<T> => "Member array.", n_members: usize => "Member count.", supports: *const RmFrameSupport<T> => "Support array.", n_supports: usize => "Support count.", loads: *const RmFrameNodalLoad<T> => "Nodal load array.", n_loads: usize => "Nodal load count.", member_loads: *const RmFrameMemberLoad<T> => "Member load array.", n_member_loads: usize => "Member load count.");

#[cfg(feature = "std")]
mod models {
    use super::{
        Error, Fault, RM_FRAME_NULL_POINTER, RM_FRAME_PANIC, RmFrameErrorDetail, RmFrameFrame,
        RmFrameSupport, RmFrameTruss, argument_code, fault_of, finish, release_of,
    };
    use ricemath_frame::{Bar, Float, Frame, Member, MemberLoad, NodalLoad, Support, Truss};
    use std::vec::Vec;

    fn invalid_model(name: &'static str, reason: &'static str) -> Fault {
        fault_of(&Error::InvalidInput { name, reason }, &["model"])
    }
    pub(super) fn null_fault(field: &'static str, argument: &str, inputs: &[&str]) -> Fault {
        Fault {
            code: argument_code(RM_FRAME_NULL_POINTER, argument, inputs),
            field,
            reason: "the pointer is null",
            index: None,
        }
    }
    unsafe fn array<'a, T>(p: *const T, n: usize, name: &'static str) -> Result<&'a [T], Fault> {
        if n == 0 {
            return Ok(&[]);
        }
        if p.is_null() {
            return Err(null_fault(name, "model", &["model"]));
        }
        // SAFETY: conversion callers guarantee a readable array for every non-null pointer.
        Ok(unsafe { core::slice::from_raw_parts(p, n) })
    }
    macro_rules! array {
        ($m:ident, $field:ident, $n:ident) => {{
            // SAFETY: the enclosing conversion requires live aligned model arrays.
            unsafe { array($m.$field, $m.$n, stringify!($field)) }?
        }};
    }
    fn support<T: Copy>(s: &RmFrameSupport<T>) -> Result<Support<T>, Fault> {
        if !s.fix.iter().all(|&v| v == 0 || v == 1) {
            return Err(invalid_model("supports", "a fix flag must be 0 or 1"));
        }
        Ok(Support {
            node: s.node,
            fix: s.fix.map(|v| v == 1),
            spring: s.spring,
        })
    }
    macro_rules! owned {
        ($name:ident, $model:ident, $method:ident, $($field:ident: $ty:ty),+) => {
            /// Owned core arrays copied from a C model.
            #[derive(Debug)]
            pub struct $name<T> { $($field: Vec<$ty>),+ }
            impl<T> $name<T> {
                /// Borrows the converted model in consistent caller units.
                #[must_use]
                pub fn $method(&self) -> $model<'_, T> { $model { $($field: &self.$field),+ } }
            }
        };
    }
    owned!(TrussParts, Truss, truss, nodes: [T; 2], bars: Bar<T>, supports: Support<T>, loads: NodalLoad<T>);
    owned!(FrameParts, Frame, frame, nodes: [T; 2], members: Member<T>, supports: Support<T>, loads: NodalLoad<T>, member_loads: MemberLoad<T>);
    /// Copies C truss arrays without changing their order.
    /// # Errors
    /// Rejects null nonempty arrays and flags outside 0 and 1; core validation follows separately.
    /// # Safety
    /// Every non-null array must be aligned and readable for its count, within one allocation,
    /// with a byte length fitting isize, and must remain unchanged for this call.
    pub unsafe fn truss_parts<T: Float>(m: &RmFrameTruss<T>) -> Result<TrussParts<T>, Fault> {
        Ok(TrussParts {
            nodes: array!(m, nodes, n_nodes).to_vec(),
            bars: array!(m, bars, n_bars)
                .iter()
                .map(|b| Bar {
                    start: b.start,
                    end: b.end,
                    e: b.e,
                    area: b.area,
                })
                .collect(),
            supports: array!(m, supports, n_supports)
                .iter()
                .map(support)
                .collect::<Result<_, _>>()?,
            loads: array!(m, loads, n_loads)
                .iter()
                .map(|l| NodalLoad {
                    node: l.node,
                    force: l.force,
                })
                .collect(),
        })
    }
    /// Copies C frame arrays without changing their order.
    /// # Errors
    /// Rejects null nonempty arrays, invalid fix flags and release codes; core validation follows.
    /// # Safety
    /// Every non-null array must be aligned and readable for its count, within one allocation,
    /// with a byte length fitting isize, and must remain unchanged for this call.
    pub unsafe fn frame_parts<T: Float>(m: &RmFrameFrame<T>) -> Result<FrameParts<T>, Fault> {
        Ok(FrameParts {
            nodes: array!(m, nodes, n_nodes).to_vec(),
            members: array!(m, members, n_members)
                .iter()
                .map(|v| {
                    Ok(Member {
                        start: v.start,
                        end: v.end,
                        e: v.e,
                        area: v.area,
                        inertia: v.inertia,
                        release: release_of(v.release).ok_or_else(|| {
                            invalid_model("members", "the code is not 0, 1, 2 or 3")
                        })?,
                    })
                })
                .collect::<Result<_, Fault>>()?,
            supports: array!(m, supports, n_supports)
                .iter()
                .map(support)
                .collect::<Result<_, _>>()?,
            loads: array!(m, loads, n_loads)
                .iter()
                .map(|l| NodalLoad {
                    node: l.node,
                    force: l.force,
                })
                .collect(),
            member_loads: array!(m, member_loads, n_member_loads)
                .iter()
                .map(|l| MemberLoad {
                    member: l.member,
                    fef: l.fef,
                })
                .collect(),
        })
    }
    macro_rules! slice {
        (read, $p:ident, $n:ident) => {{
            // SAFETY: the boundary contract guarantees a readable aligned slice; null was rejected.
            unsafe { core::slice::from_raw_parts($p, $n) }
        }};
        (write, $p:ident, $n:ident) => {{
            // SAFETY: the boundary contract guarantees a separate writable slice; null was rejected.
            unsafe { core::slice::from_raw_parts_mut($p, $n) }
        }};
    }
    macro_rules! model_export {
        ($doc:literal, $name:ident, $t:ty, $model:ident, $parts:ident, $method:ident, $core:path, [$($p:ident: $ty:ty, $n:ident: $mode:ident),*]) => {
            #[doc = $doc]
            /// Uses consistent model units. Slices are modified as in the core Rust function.
            /// # Safety
            /// Model and non-null model arrays must be aligned and readable for their counts.
            /// Other pointers must be non-null and aligned, valid for the declared lengths,
            /// writable where mutable, and disjoint from all other arrays and the model.
            /// All slices must fit in isize bytes within one allocation, including empty slices.
            /// No concurrent access is allowed. Detail is null or a separate writable aligned struct.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $name(model: *const $model<$t>, $($p: $ty, $n: usize,)* detail: *mut RmFrameErrorDetail) -> i32 {
                let inputs = &["model", $(stringify!($p), stringify!($n)),*];
                let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                    for (name, null) in [("model", model.is_null()), $((stringify!($p), $p.is_null())),*] {
                        if null { return Err(null_fault(name, name, inputs)); }
                    }
                    // SAFETY: the caller guarantees a readable aligned model; null was rejected.
                    let model = unsafe { &*model };
                    // SAFETY: the caller guarantees readable aligned model arrays.
                    let parts = unsafe { $parts(model) }?;
                    let model = parts.$method();
                    $core(&model, $(slice!($mode, $p, $n)),*).map_err(|e| fault_of(&e, inputs))
                })).unwrap_or_else(|_| Err(Fault { code: RM_FRAME_PANIC, field: "", reason: "the library had an internal error", index: None }));
                // SAFETY: detail is null or a separate writable struct by the boundary contract.
                unsafe { finish(result, detail) }
            }
        };
    }
    macro_rules! precision {
        ($t:ty, $tc:ident, $fc:ident, $ts:ident, $bf:ident, $fs:ident, $mf:ident, $fa:ident, $fp:ident, $ti:ident, $bi:ident) => {
            model_export!("Checks a C truss model.", $tc, $t, RmFrameTruss, truss_parts, truss, Truss::check, []);
            model_export!("Checks a C frame model.", $fc, $t, RmFrameFrame, frame_parts, frame, Frame::check, []);
            model_export!("Solves truss displacements and support reactions.", $ts, $t, RmFrameTruss, truss_parts, truss, ricemath_frame::truss_solve, [work: *mut $t, work_len: write, disp: *mut $t, disp_len: write, react: *mut $t, react_len: write]);
            model_export!("Recovers axial bar forces, one per bar.", $bf, $t, RmFrameTruss, truss_parts, truss, ricemath_frame::bar_forces, [disp: *const $t, disp_len: read, out: *mut $t, out_len: write]);
            model_export!("Solves frame displacements and support reactions.", $fs, $t, RmFrameFrame, frame_parts, frame, ricemath_frame::frame_solve, [work: *mut $t, work_len: write, disp: *mut $t, disp_len: write, react: *mut $t, react_len: write]);
            model_export!("Recovers local member end forces, one six-vector per member.", $mf, $t, RmFrameFrame, frame_parts, frame, ricemath_frame::member_end_forces, [disp: *const $t, disp_len: read, out: *mut [$t; 6], out_len: write]);
            model_export!("Solves a frame with known member axial forces.", $fa, $t, RmFrameFrame, frame_parts, frame, ricemath_frame::frame::frame_solve_with_axial, [axial: *const $t, axial_len: read, work: *mut $t, work_len: write, disp: *mut $t, disp_len: write, react: *mut $t, react_len: write]);
            model_export!("Solves a frame with prescribed support displacements.", $fp, $t, RmFrameFrame, frame_parts, frame, ricemath_frame::frame::frame_solve_prescribed, [prescribed: *const $t, prescribed_len: read, work: *mut $t, work_len: write, disp: *mut $t, disp_len: write, react: *mut $t, react_len: write]);
            model_export!("Solves a truss with initial bar strains and prescribed displacements.", $ti, $t, RmFrameTruss, truss_parts, truss, ricemath_frame::truss::truss_solve_imposed, [strain: *const $t, strain_len: read, prescribed: *const $t, prescribed_len: read, work: *mut $t, work_len: write, disp: *mut $t, disp_len: write, react: *mut $t, react_len: write]);
            model_export!("Recovers axial bar forces with initial bar strains.", $bi, $t, RmFrameTruss, truss_parts, truss, ricemath_frame::truss::bar_forces_imposed, [strain: *const $t, strain_len: read, disp: *const $t, disp_len: read, out: *mut $t, out_len: write]);
        };
    }
    precision! { f64, rm_frame_truss_check, rm_frame_frame_check, rm_frame_truss_solve, rm_frame_bar_forces, rm_frame_frame_solve, rm_frame_member_end_forces, rm_frame_frame_solve_with_axial, rm_frame_frame_solve_prescribed, rm_frame_truss_solve_imposed, rm_frame_bar_forces_imposed }
    precision! { f32, rm_frame_truss_check_f32, rm_frame_frame_check_f32, rm_frame_truss_solve_f32, rm_frame_bar_forces_f32, rm_frame_frame_solve_f32, rm_frame_member_end_forces_f32, rm_frame_frame_solve_with_axial_f32, rm_frame_frame_solve_prescribed_f32, rm_frame_truss_solve_imposed_f32, rm_frame_bar_forces_imposed_f32 }
}
#[cfg(feature = "std")]
pub use models::*;
#[cfg(feature = "std")]
macro_rules! p_delta_export {
    ($name:ident, $t:ty, $($p:ident, $n:ident),+) => {
        /// P-delta frame solve; writes the iteration count. Uses consistent model units.
        /// # Safety
        /// Model and its arrays must be aligned and readable for their counts.
        /// Slice pointers must be non-null, aligned, writable and disjoint, even if empty.
        /// Each slice must fit in isize bytes within one allocation. No concurrent access.
        /// Iterations is non-null, aligned and writable; detail is null or a separate writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(model: *const RmFrameFrame<$t>, max_iter: usize, tol: $t,
            $($p: *mut $t, $n: usize,)+
            iterations: *mut usize, detail: *mut RmFrameErrorDetail) -> i32 {
            let inputs = &["model", "max_iter", "tol", $(stringify!($p), stringify!($n),)+ "iterations"];
            let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                for (name, null) in [("model", model.is_null()), $((stringify!($p), $p.is_null()),)+
                    ("iterations", iterations.is_null())] {
                    if null { return Err(models::null_fault(name, name, inputs)); }
                }
                // SAFETY: the caller guarantees a readable aligned model; null was rejected.
                let model = unsafe { &*model };
                // SAFETY: the caller guarantees readable aligned model arrays.
                let parts = unsafe { models::frame_parts(model) }?;
                let frame = parts.frame();
                // SAFETY: caller guarantees disjoint writable slices; nulls were rejected.
                let count = unsafe { ricemath_frame::frame::frame_solve_p_delta(&frame, max_iter, tol,
                    $(core::slice::from_raw_parts_mut($p, $n)),+) }.map_err(|e| fault_of(&e, inputs))?;
                // SAFETY: iterations is non-null, aligned and writable by the boundary contract.
                unsafe { iterations.write(count) };
                Ok(())
            })).unwrap_or(Err(Fault { code: RM_FRAME_PANIC, field: "",
                reason: "the library had an internal error", index: None }));
            // SAFETY: detail is null or a separate writable struct by the boundary contract.
            unsafe { finish(result, detail) }
        }
    };
}
#[cfg(feature = "std")]
#[rustfmt::skip]
p_delta_export!(rm_frame_frame_solve_p_delta, f64, axial, axial_len, work, work_len, disp, disp_len, react, react_len);
#[cfg(feature = "std")]
#[rustfmt::skip]
p_delta_export!(rm_frame_frame_solve_p_delta_f32, f32, axial, axial_len, work, work_len, disp, disp_len, react, react_len);

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, ptr};

    macro_rules! inclined_band_agree {
        ($test:ident, $t:ty, $rot:ident, $restrain:ident, $restore:ident, $half:ident, $dense:ident, $solve:ident) => {
            #[test]
            fn $test() {
                // Given the inclined and band functions, when called through C, then bits equal Rust.
                use ricemath_frame::{band, inclined};
                let bits = |v: &[$t]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                let mut t = [[0.0; 3]; 3];
                // SAFETY: live aligned array; null detail is allowed.
                let code = unsafe { $rot(0.6, 0.8, &raw mut t, ptr::null_mut()) };
                assert_eq!(code, RM_FRAME_OK);
                let want = inclined::inclined_rotation::<$t>(0.6, 0.8).unwrap();
                assert_eq!(bits(t.as_flattened()), bits(want.as_flattened()));
                let k: [$t; 9] = [10.0, 2.0, 0.0, 2.0, 20.0, 1.0, 0.0, 1.0, 5.0];
                let f: [$t; 3] = [7.0, 3.0, 1.0];
                let (mut ck, mut cf, mut rk, mut rf) = (k, f, k, f);
                // SAFETY: live separate arrays of the stated lengths.
                let code = unsafe {
                    $restrain(
                        ck.as_mut_ptr(),
                        9,
                        cf.as_mut_ptr(),
                        3,
                        0,
                        0.6,
                        0.8,
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_FRAME_OK);
                inclined::inclined_restrain(&mut rk, &mut rf, 0, 0.6, 0.8).unwrap();
                assert_eq!((bits(&ck), bits(&cf)), (bits(&rk), bits(&rf)));
                // SAFETY: live array of the stated length.
                let code = unsafe { $restore(cf.as_mut_ptr(), 3, 0, 0.6, 0.8, ptr::null_mut()) };
                assert_eq!(code, RM_FRAME_OK);
                inclined::inclined_restore(&mut rf, 0, 0.6, 0.8).unwrap();
                assert_eq!(bits(&cf), bits(&rf));
                let mut bw = 9;
                // SAFETY: live arrays of the stated lengths.
                let code = unsafe { $half(k.as_ptr(), 9, 3, &raw mut bw, ptr::null_mut()) };
                assert_eq!(
                    (code, bw),
                    (RM_FRAME_OK, band::half_bandwidth(&k, 3).unwrap())
                );
                let (mut cband, mut rband): ([$t; 6], [$t; 6]) = ([9.0; 6], [9.0; 6]);
                let code =
                    // SAFETY: live separate arrays of the stated lengths.
                    unsafe { $dense(k.as_ptr(), 9, 3, 1, cband.as_mut_ptr(), 6, ptr::null_mut()) };
                assert_eq!(code, RM_FRAME_OK);
                band::band_from_dense(&k, 3, 1, &mut rband).unwrap();
                assert_eq!(bits(&cband), bits(&rband));
                let (mut cb, mut rb) = (f, f);
                // SAFETY: live separate arrays of the stated lengths.
                let code = unsafe {
                    $solve(
                        cband.as_mut_ptr(),
                        6,
                        1,
                        cb.as_mut_ptr(),
                        3,
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_FRAME_OK);
                band::band_ldlt_solve(&mut rband, 1, &mut rb).unwrap();
                assert_eq!((bits(&cband), bits(&cb)), (bits(&rband), bits(&rb)));
                // Errors: null pointers, sizes that overflow and a bad axis pair.
                let mut detail = dirty_detail();
                // SAFETY: the null pointer is rejected before use.
                let code = unsafe { $half(ptr::null(), 9, 3, &raw mut bw, &raw mut detail) };
                assert_eq!(code, RM_FRAME_NULL_POINTER + 256);
                // SAFETY: live arrays of the stated lengths.
                let code = unsafe {
                    $solve(
                        cband.as_mut_ptr(),
                        6,
                        usize::MAX,
                        cb.as_mut_ptr(),
                        3,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, RM_FRAME_INVALID_INPUT + 256 * 3);
                let code =
                    // SAFETY: live array of the stated length.
                    unsafe { $restore(cf.as_mut_ptr(), 3, usize::MAX, 0.6, 0.8, &raw mut detail) };
                assert_eq!(code, RM_FRAME_INVALID_INPUT + 256 * 3);
                // SAFETY: live aligned array; detail is a separate writable struct.
                let code = unsafe { $rot(1.0, 1.0, &raw mut t, &raw mut detail) };
                assert_eq!((code, detail.code), (RM_FRAME_INVALID_INPUT + 256, code));
            }
        };
    }
    inclined_band_agree!(
        inclined_band_f64_agrees_with_rust,
        f64,
        rm_frame_inclined_rotation,
        rm_frame_inclined_restrain,
        rm_frame_inclined_restore,
        rm_frame_half_bandwidth,
        rm_frame_band_from_dense,
        rm_frame_band_ldlt_solve
    );
    inclined_band_agree!(
        inclined_band_f32_agrees_with_rust,
        f32,
        rm_frame_inclined_rotation_f32,
        rm_frame_inclined_restrain_f32,
        rm_frame_inclined_restore_f32,
        rm_frame_half_bandwidth_f32,
        rm_frame_band_from_dense_f32,
        rm_frame_band_ldlt_solve_f32
    );

    macro_rules! frame3d_agree {
        ($test:ident, $test2:ident, $t:ty, $rot:ident, $local:ident, $global:ident, $amp:ident, $comb:ident) => {
            #[test]
            fn $test() {
                // Given the 3-D functions, when called through C, then bits equal the Rust core.
                use ricemath_frame::frame3d as f3;
                let (e, g, a, iy, iz, j, l): ($t, $t, $t, $t, $t, $t, $t) =
                    (2e8, 8e7, 0.004, 1e-5, 2e-5, 3e-6, 3.0);
                let (s, t, up): ([$t; 3], [$t; 3], [$t; 3]) =
                    ([0.0, 0.0, 0.0], [2.0, 3.0, 6.0], [0.0, 0.0, 1.0]);
                let mut r = [[0.0; 3]; 3];
                // SAFETY: live aligned arrays; null detail is allowed.
                let code = unsafe {
                    $rot(
                        &raw const s,
                        &raw const t,
                        &raw const up,
                        &raw mut r,
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_FRAME_OK);
                assert_eq!(
                    r.map(|v| v.map(<$t>::to_bits)),
                    f3::rotation(s, t, up)
                        .unwrap()
                        .map(|v| v.map(<$t>::to_bits))
                );
                let mut m = [[0.0; 12]; 12];
                // SAFETY: live aligned arrays; null detail is allowed.
                let code = unsafe { $local(e, g, a, iy, iz, j, l, &raw mut m, ptr::null_mut()) };
                assert_eq!(code, RM_FRAME_OK);
                assert_eq!(
                    m.map(|v| v.map(<$t>::to_bits)),
                    f3::local_stiffness(e, g, a, iy, iz, j, l)
                        .unwrap()
                        .map(|v| v.map(<$t>::to_bits))
                );
                // SAFETY: live aligned arrays; null detail is allowed.
                let code = unsafe {
                    $global(
                        e,
                        g,
                        a,
                        iy,
                        iz,
                        j,
                        &raw const s,
                        &raw const t,
                        &raw const up,
                        &raw mut m,
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_FRAME_OK);
                assert_eq!(
                    m.map(|v| v.map(<$t>::to_bits)),
                    f3::global_stiffness(e, g, a, iy, iz, j, s, t, up)
                        .unwrap()
                        .map(|v| v.map(<$t>::to_bits))
                );
                let mut amp: $t = 0.0;
                // SAFETY: live aligned value; null detail is allowed.
                let code = unsafe { $amp(2.0, 100.0, 400.0, &raw mut amp, ptr::null_mut()) };
                assert_eq!(code, RM_FRAME_OK);
                assert_eq!(
                    amp.to_bits(),
                    f3::amplify_p_delta_af::<$t>(2.0, 100.0, 400.0)
                        .unwrap()
                        .to_bits()
                );
            }
            #[test]
            fn $test2() {
                use ricemath_frame::frame3d as f3;
                let (e, g, a, iy, iz, j): ($t, $t, $t, $t, $t, $t) =
                    (2e8, 8e7, 0.004, 1e-5, 2e-5, 3e-6);
                let mut m = [[0.0; 12]; 12];
                let cases: [$t; 6] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
                let factors: [$t; 2] = [1.5, -2.0];
                let mut out = [0.0; 3];
                // SAFETY: live aligned arrays of the stated lengths; null detail is allowed.
                let code = unsafe {
                    $comb(
                        cases.as_ptr(),
                        factors.as_ptr(),
                        2,
                        3,
                        out.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_FRAME_OK);
                let mut want = [0.0; 3];
                f3::combine(&[&cases[..3], &cases[3..]], &factors, &mut want).unwrap();
                assert_eq!(out.map(<$t>::to_bits), want.map(<$t>::to_bits));
                // Errors keep the code: a zero length member and a null pointer.
                let mut detail = dirty_detail();
                // SAFETY: live aligned arrays; detail is a separate writable struct.
                let code = unsafe { $local(e, g, a, iy, iz, j, 0.0, &raw mut m, &raw mut detail) };
                assert_eq!(code, detail.code);
                assert_ne!(code, RM_FRAME_OK);
                // SAFETY: null pointers are rejected before use.
                let code = unsafe {
                    $comb(
                        ptr::null(),
                        factors.as_ptr(),
                        2,
                        3,
                        out.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                };
                assert_ne!(code, RM_FRAME_OK);
            }
        };
    }
    frame3d_agree!(
        frame3d_f64_agrees_with_rust,
        frame3d_f64_combine_agrees,
        f64,
        rm_frame_frame3d_rotation,
        rm_frame_frame3d_local_stiffness,
        rm_frame_frame3d_global_stiffness,
        rm_frame_frame3d_amplify_p_delta_af,
        rm_frame_frame3d_combine
    );
    frame3d_agree!(
        frame3d_f32_agrees_with_rust,
        frame3d_f32_combine_agrees,
        f32,
        rm_frame_frame3d_rotation_f32,
        rm_frame_frame3d_local_stiffness_f32,
        rm_frame_frame3d_global_stiffness_f32,
        rm_frame_frame3d_amplify_p_delta_af_f32,
        rm_frame_frame3d_combine_f32
    );

    fn dirty_detail() -> RmFrameErrorDetail {
        RmFrameErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [65; 32],
            reason: [65; 128],
        }
    }

    fn assert_text<const N: usize>(actual: [c_char; N], expected: &str) {
        assert!(
            actual.into_iter().eq(expected
                .bytes()
                .map(|b| c_char::from_ne_bytes([b]))
                .chain(core::iter::repeat(0))
                .take(N))
        );
    }

    fn assert_detail(detail: RmFrameErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(detail.code, code);
        assert_eq!(detail.set, 0);
        assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
        assert_eq!((detail.expected_value, detail.found_value), (0.0, 0.0));
        assert_text(detail.field, field);
        assert_text(detail.reason, reason);
    }

    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmFrameErrorDetail>(), 208);
        assert_eq!(offset_of!(RmFrameErrorDetail, code), 0);
        assert_eq!(offset_of!(RmFrameErrorDetail, set), 4);
        assert_eq!(offset_of!(RmFrameErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmFrameErrorDetail, found), 16);
        assert_eq!(offset_of!(RmFrameErrorDetail, index), 24);
        assert_eq!(offset_of!(RmFrameErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmFrameErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmFrameErrorDetail, field), 48);
        assert_eq!(offset_of!(RmFrameErrorDetail, reason), 80);
        assert_eq!(
            [
                RM_FRAME_DETAIL_EXPECTED,
                RM_FRAME_DETAIL_FOUND,
                RM_FRAME_DETAIL_INDEX,
                RM_FRAME_DETAIL_EXPECTED_VALUE,
                RM_FRAME_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }

    #[test]
    fn core_fault_details() {
        for dof in [0, 3] {
            let detail = fault_of(&Error::Unstable { dof }, &[]).detail();
            assert_eq!(detail.index, u64::try_from(dof).unwrap());
            assert_eq!(detail.set, 4);
            assert_eq!(
                detail,
                RmFrameErrorDetail {
                    code: 2,
                    set: 4,
                    index: u64::try_from(dof).unwrap(),
                    ..Fault {
                        code: 0,
                        field: "",
                        reason: "",
                        index: None
                    }
                    .detail()
                }
            );
        }
        assert_detail(
            fault_of(
                &Error::InvalidInput {
                    name: "members",
                    reason: "test",
                },
                &["model", "work"],
            )
            .detail(),
            257,
            "members",
            "test",
        );
        assert_detail(
            fault_of(&Error::NoValue { reason: "overflow" }, &[]).detail(),
            3,
            "",
            "overflow",
        );
    }

    #[test]
    fn detail_text_boundaries() {
        for (text, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let detail = Fault {
                code: 1,
                field: text,
                reason: text,
                index: None,
            }
            .detail();
            assert_text(detail.field, expected);
            assert_text(detail.reason, text);
            let bytes = detail.field.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
            assert_eq!(
                CStr::from_bytes_until_nul(&bytes)
                    .unwrap()
                    .to_str()
                    .unwrap(),
                expected
            );
        }
        let text = "a".repeat(126) + "é";
        let mut bytes = [0; 128];
        copy_text(&mut bytes, &text);
        assert_text(bytes, &"a".repeat(126));
    }

    #[test]
    fn copied_text_reserves_nul_at_each_utf8_boundary() {
        // Given dirty buffers, when text is copied, then only whole UTF-8 characters precede nul.
        fn check<const N: usize>(text: &str, expected: &str) {
            let mut target = [65; N];
            copy_text(&mut target, text);
            assert_text(target, expected);
            if let Some(last) = target.last() {
                assert_eq!(*last, 0);
            }
        }

        check::<0>("aé中🦀z", "");
        check::<1>("aé中🦀z", "");
        check::<2>("aé中🦀z", "a");
        check::<3>("aé中🦀z", "a");
        check::<4>("aé中🦀z", "aé");
        check::<5>("aé中🦀z", "aé");
        check::<6>("aé中🦀z", "aé");
        check::<7>("aé中🦀z", "aé中");
        check::<8>("aé中🦀z", "aé中");
        check::<9>("aé中🦀z", "aé中");
        check::<10>("aé中🦀z", "aé中");
        check::<11>("aé中🦀z", "aé中🦀");
        check::<12>("aé中🦀z", "aé中🦀z");
        check::<16>("aé中🦀z", "aé中🦀z");
        check::<4>("", "");
    }

    #[test]
    fn reason_buffer_exact_capacity_keeps_final_nul() {
        // Given 127 or 128 ASCII bytes, when copied, then reason holds 127 bytes and final nul.
        let expected = "a".repeat(127);
        for text in [&expected, &(expected.clone() + "b")] {
            let mut reason = [65; 128];
            copy_text(&mut reason, text);
            assert_text(reason, &expected);
            assert_eq!(reason[127], 0);
        }
    }

    macro_rules! check {
        ($call:expr => $out:ident == $expected:expr; $map:expr) => {
            // SAFETY: test arrays are live and aligned, with no concurrent access.
            let status = unsafe { $call };
            assert_eq!(status, RM_FRAME_OK);
            assert_eq!($out.map($map), $expected.unwrap().map($map));
        };
    }
    macro_rules! fails {
        ($call:expr => $out:ident; $code:expr) => {
            let before = $out;
            // SAFETY: non-null pointers are live aligned arrays; null pointers are rejected.
            let status = unsafe { $call };
            assert_eq!(status, $code);
            assert_eq!($out, before);
        };
    }
    macro_rules! precision {
        ($test:ident, $t:ty, $local:ident, $global:ident, $truss:ident, $released:ident, $fixed:ident, $load:ident, $projected:ident) => {
            mod $test {
                use super::*;
                fn failed_case(case: u8) -> RmFrameErrorDetail {
                    let mut detail = dirty_detail();
                    let mut matrix: [[$t; 6]; 6] = [[17.0; 6]; 6];
                    let mut vector: [$t; 6] = [17.0; 6];
                    let fef: [$t; 6] = [0.0; 6];
                    let (code, field, reason) = match case {
                        0 => (1025, "l", "must be finite and greater than 0"),
                        1 => (769, "release", "the code is not 0, 1, 2 or 3"),
                        2 => (1284, "out", "the pointer is null"),
                        _ => (516, "fef", "the pointer is null"),
                    };
                    for pointer in [&raw mut detail, ptr::null_mut()] {
                        // SAFETY: arrays and detail are separate live aligned objects; nulls are rejected.
                        let status = unsafe { match case {
                            0 => $local(2.0, 3.0, 4.0, 0.0, &raw mut matrix, pointer),
                            1 => $fixed(2.0, &raw const fef, 4, &raw mut vector, pointer),
                            2 => $local(2.0, 3.0, 4.0, 5.0, ptr::null_mut(), pointer),
                            _ => $fixed(2.0, ptr::null(), 0, &raw mut vector, pointer),
                        } };
                        assert_eq!(status, code);
                        assert_eq!(matrix, [[17.0; 6]; 6]);
                        assert_eq!(vector, [17.0; 6]);
                        assert_detail(detail, code, field, reason);
                    }
                    detail
                }
                #[test]
                fn details_and_success_clear() {
                    for case in 0..4 {
                        let mut detail = failed_case(case);
                        let mut matrix: [[$t; 6]; 6] = [[17.0; 6]; 6];
                        // SAFETY: matrix and detail are separate writable aligned objects.
                        let status = unsafe { $local(2.0, 3.0, 4.0, 5.0, &raw mut matrix, &raw mut detail) };
                        assert_eq!(status, 0);
                        assert_detail(detail, 0, "", "");
                    }
                }
                #[cfg(feature = "std")]
                #[test]
                fn concurrent_details() {
                    let threads = [0, 1, 2, 3].map(|case| std::thread::spawn(move || failed_case(case)));
                    for (case, thread) in (0..4).zip(threads) {
                        assert_eq!(thread.join().unwrap(), failed_case(case));
                    }
                }
                #[test]
                fn core_bits() {
                    let (e, a, i, l): ($t, $t, $t, $t) = (2e8, 0.004, 1e-5, 4.0);
                    let (start, end): ([$t; 2], [$t; 2]) = ([0.0, 0.0], [3.0, 4.0]);
                    let fef: [$t; 6] = [0.0, 5.0, 3.0, 0.0, 5.0, -3.0];
                    let mut matrix = [[0.0; 6]; 6];
                    check! { $local(e, a, i, l, &raw mut matrix, ptr::null_mut()) => matrix == ricemath_frame::frame_local_stiffness(e, a, i, l); |r: [$t; 6]| r.map(<$t>::to_bits) }
                    check! { $global(e, a, i, &raw const start, &raw const end, &raw mut matrix, ptr::null_mut()) => matrix == ricemath_frame::frame_global_stiffness(e, a, i, start, end); |r: [$t; 6]| r.map(<$t>::to_bits) }
                    let mut truss = [[0.0; 4]; 4];
                    check! { $truss(e, a, &raw const start, &raw const end, &raw mut truss, ptr::null_mut()) => truss == ricemath_frame::truss_global_stiffness(e, a, start, end); |r: [$t; 4]| r.map(<$t>::to_bits) }
                    let mut vector = [0.0; 6];
                    for code in 0..4 {
                        let release = release_of(code).unwrap();
                        check! { $released(e, a, i, l, code, &raw mut matrix, ptr::null_mut()) => matrix == ricemath_frame::released_local_stiffness(e, a, i, l, release); |r: [$t; 6]| r.map(<$t>::to_bits) }
                        check! { $fixed(l, &raw const fef, code, &raw mut vector, ptr::null_mut()) => vector == ricemath_frame::released_fixed_end(l, fef, release); <$t>::to_bits }
                    }
                    let mut pair = [0.0; 2];
                    check! { $load(1.0, -2.0, &raw const start, &raw const end, &raw mut pair, ptr::null_mut()) => pair == ricemath_frame::local_load(1.0, -2.0, start, end); <$t>::to_bits }
                    check! { $projected(-2.0, &raw const start, &raw const end, &raw mut pair, ptr::null_mut()) => pair == ricemath_frame::projected_load(-2.0, start, end); <$t>::to_bits }
                }
                #[test]
                fn errors_preserve_output() {
                    let (e, a, i, l): ($t, $t, $t, $t) = (2e8, 0.004, 1e-5, 4.0);
                    let (start, end): ([$t; 2], [$t; 2]) = ([0.0, 0.0], [3.0, 4.0]);
                    let fef: [$t; 6] = [0.0, 5.0, 3.0, 0.0, 5.0, -3.0];
                    let mut matrix = [[17.0; 6]; 6];
                    fails! { $local(e, a, i, 0.0, &raw mut matrix, ptr::null_mut()) => matrix; 1025 }
                    assert_eq!(error_code(&ricemath_frame::frame_local_stiffness(e, a, i, 0.0).unwrap_err(), &["e", "a", "i", "l", "out"]), 1025);
                    fails! { $released(e, a, i, l, 4, &raw mut matrix, ptr::null_mut()) => matrix; 1281 }
                    let mut vector = [17.0; 6];
                    fails! { $fixed(l, &raw const fef, 4, &raw mut vector, ptr::null_mut()) => vector; 769 }
                    let mut pair = [17.0; 2];
                    fails! { $load(1.0, -2.0, &raw const start, &raw const start, &raw mut pair, ptr::null_mut()) => pair; 1025 }
                    fails! { $local(e, a, i, l, ptr::null_mut(), ptr::null_mut()) => matrix; 1284 }
                    fails! { $global(e, a, i, ptr::null(), &raw const end, &raw mut matrix, ptr::null_mut()) => matrix; 1028 }
                    fails! { $global(e, a, i, ptr::null(), ptr::null(), ptr::null_mut(), ptr::null_mut()) => matrix; 1028 }
                    fails! { $released(0.0, a, i, l, 4, ptr::null_mut(), ptr::null_mut()) => matrix; 1540 }
                    fails! { $fixed(l, ptr::null(), 4, &raw mut vector, ptr::null_mut()) => vector; 516 }
                    fails! { $projected(-2.0, &raw const start, ptr::null(), &raw mut pair, ptr::null_mut()) => pair; 772 }
                    fails! { $local(<$t>::MAX, <$t>::MAX, i, l, &raw mut matrix, ptr::null_mut()) => matrix; 3 }
                }
            }
        };
    }
    precision! { f64_boundary, f64, rm_frame_frame_local_stiffness, rm_frame_frame_global_stiffness, rm_frame_truss_global_stiffness, rm_frame_released_local_stiffness, rm_frame_released_fixed_end, rm_frame_local_load, rm_frame_projected_load }
    precision! { f32_boundary, f32, rm_frame_frame_local_stiffness_f32, rm_frame_frame_global_stiffness_f32, rm_frame_truss_global_stiffness_f32, rm_frame_released_local_stiffness_f32, rm_frame_released_fixed_end_f32, rm_frame_local_load_f32, rm_frame_projected_load_f32 }

    macro_rules! load_precision {
        ($test:ident, $t:ty, $uniform:ident, $partial:ident, $point:ident, $couple:ident, $linear:ident, $axial:ident, $axial_point:ident, $thermal:ident, $forces:ident, $deflection:ident, $solve:ident) => {
            mod $test {
                use super::*;
                #[test]
                fn core_bits() {
                    let (w, p, m, n, a, b, l, x): ($t, $t, $t, $t, $t, $t, $t, $t) = (10.0, 20.0, 8.0, 3.0, 1.0, 3.0, 4.0, 1.5);
                    let (e, i, alpha, dt, dt_grad, depth): ($t, $t, $t, $t, $t, $t) = (2e8, 1e-5, 1.2e-5, 30.0, 10.0, 0.3);
                    let mut out = [17.0; 6];
                    check! { $uniform(w, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_uniform(w, l); <$t>::to_bits }
                    check! { $partial(w, a, b, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_partial_uniform(w, a, b, l); <$t>::to_bits }
                    check! { $point(p, a, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_point(p, a, l); <$t>::to_bits }
                    check! { $couple(m, a, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_couple(m, a, l); <$t>::to_bits }
                    check! { $linear(5.0, 15.0, a, b, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_linear(5.0, 15.0, a, b, l); <$t>::to_bits }
                    check! { $axial(n, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_axial_uniform(n, l); <$t>::to_bits }
                    check! { $axial_point(p, a, l, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_axial_point(p, a, l); <$t>::to_bits }
                    check! { $thermal(e, 0.004, i, alpha, dt, dt_grad, depth, &raw mut out, ptr::null_mut()) => out == ricemath_frame::fef_thermal(e, 0.004, i, alpha, dt, dt_grad, depth); <$t>::to_bits }
                    let q: [$t; 6] = [0.0, 20.0, 10.0, 0.0, 20.0, -10.0];
                    let d: [$t; 6] = [0.0, 0.0, 0.001, 0.0, 0.0, -0.001];
                    let mut forces = [17.0; 3];
                    check! { $forces(&raw const q, w, n, l, x, &raw mut forces, ptr::null_mut()) => forces == ricemath_frame::section_forces(q, w, n, l, x); <$t>::to_bits }
                    let mut disp = [17.0; 2];
                    check! { $deflection(&raw const d, e, i, w, l, x, &raw mut disp, ptr::null_mut()) => disp == ricemath_frame::section_deflection(d, e, i, w, l, x); <$t>::to_bits }
                    let mut detail = dirty_detail();
                    let mut matrix: [$t; 4] = [4.0, 2.0, 2.0, 3.0];
                    let mut rhs: [$t; 2] = [6.0, 5.0];
                    let (mut expected_a, mut expected_b) = (matrix, rhs);
                    ricemath_frame::linalg::ldlt_solve(&mut expected_a, &mut expected_b).unwrap();
                    // SAFETY: arrays and detail are separate live aligned writable objects.
                    assert_eq!(unsafe { $solve(matrix.as_mut_ptr(), 4, rhs.as_mut_ptr(), 2, &raw mut detail) }, 0);
                    assert_eq!(matrix.map(<$t>::to_bits), expected_a.map(<$t>::to_bits));
                    assert_eq!(rhs.map(<$t>::to_bits), expected_b.map(<$t>::to_bits));
                    assert_detail(detail, 0, "", "");
                }
                #[test]
                fn errors_and_details() {
                    let mut out: [$t; 6] = [17.0; 6];
                    fails! { $uniform(10.0, 0.0, &raw mut out, ptr::null_mut()) => out; 513 }
                    let w: $t = 10.0;
                    let error = ricemath_frame::fef_partial_uniform(w, 1.0, 5.0, 4.0).unwrap_err();
                    fails! { $partial(10.0, 1.0, 5.0, 4.0, &raw mut out, ptr::null_mut()) => out; error_code(&error, &["w", "a", "b", "l"]) }
                    let mut q: [$t; 6] = [0.0, 20.0, 10.0, 0.0, 20.0, -10.0];
                    let mut forces: [$t; 3] = [17.0; 3];
                    fails! { $forces(&raw const q, 10.0, 3.0, 4.0, 5.0, &raw mut forces, ptr::null_mut()) => forces; 1281 }
                    q[1] = <$t>::NAN;
                    fails! { $forces(&raw const q, 10.0, 3.0, 4.0, 1.5, &raw mut forces, ptr::null_mut()) => forces; 257 }
                    fails! { $forces(ptr::null(), 10.0, 3.0, 4.0, 1.5, &raw mut forces, ptr::null_mut()) => forces; 260 }
                    let mut disp: [$t; 2] = [17.0; 2];
                    fails! { $deflection(ptr::null(), 2e8, 1e-5, 10.0, 4.0, 1.5, &raw mut disp, ptr::null_mut()) => disp; 260 }
                    let mut detail = dirty_detail();
                    for pointer in [&raw mut detail, ptr::null_mut()] {
                        fails! { $thermal(2e8, 0.004, 1e-5, 1.2e-5, 30.0, 10.0, 0.3, ptr::null_mut(), pointer) => out; 2052 }
                        assert_detail(detail, 2052, "out", "the pointer is null");
                    }
                    for pointer in [&raw mut detail, ptr::null_mut()] {
                        let mut matrix: [$t; 4] = [1.0, 2.0, 2.0, 1.0];
                        let mut rhs: [$t; 2] = [6.0, 5.0];
                        // SAFETY: arrays and detail are separate live aligned writable objects.
                        assert_eq!(unsafe { $solve(matrix.as_mut_ptr(), 4, rhs.as_mut_ptr(), 2, pointer) }, 2);
                        assert_eq!(detail.set, RM_FRAME_DETAIL_INDEX);
                        assert_eq!(detail.index, 1);
                        assert_text(detail.field, "");
                    }
                    let mut matrix: [$t; 4] = [4.0, 2.0, 2.0, 3.0];
                    let mut rhs: [$t; 2] = [6.0, 5.0];
                    fails! { $solve(matrix.as_mut_ptr(), 3, rhs.as_mut_ptr(), 2, ptr::null_mut()) => rhs; 257 }
                    assert_eq!(matrix, [4.0, 2.0, 2.0, 3.0]);
                    fails! { $solve(ptr::null_mut(), 4, rhs.as_mut_ptr(), 2, ptr::null_mut()) => rhs; 260 }
                    fails! { $solve(matrix.as_mut_ptr(), 4, ptr::null_mut(), 2, ptr::null_mut()) => matrix; 772 }
                }
            }
        };
    }
    load_precision! { f64_loads, f64, rm_frame_fef_uniform, rm_frame_fef_partial_uniform, rm_frame_fef_point, rm_frame_fef_couple, rm_frame_fef_linear, rm_frame_fef_axial_uniform, rm_frame_fef_axial_point, rm_frame_fef_thermal, rm_frame_section_forces, rm_frame_section_deflection, rm_frame_ldlt_solve }
    load_precision! { f32_loads, f32, rm_frame_fef_uniform_f32, rm_frame_fef_partial_uniform_f32, rm_frame_fef_point_f32, rm_frame_fef_couple_f32, rm_frame_fef_linear_f32, rm_frame_fef_axial_uniform_f32, rm_frame_fef_axial_point_f32, rm_frame_fef_thermal_f32, rm_frame_section_forces_f32, rm_frame_section_deflection_f32, rm_frame_ldlt_solve_f32 }

    #[cfg(target_pointer_width = "64")]
    macro_rules! model_layout {
        ($test:ident, $t:ty, $bar:expr, $member:expr, $support:expr, $nodal:expr, $load:expr, $area:expr, $release:expr, $spring:expr) => {
            #[test]
            fn $test() {
                use core::mem::{offset_of, size_of};
                assert_eq!(size_of::<RmFrameBar<$t>>(), $bar);
                assert_eq!(offset_of!(RmFrameBar<$t>, e), 16);
                assert_eq!(offset_of!(RmFrameBar<$t>, area), $area);
                assert_eq!(size_of::<RmFrameMember<$t>>(), $member);
                assert_eq!(offset_of!(RmFrameMember<$t>, release), $release);
                assert_eq!(size_of::<RmFrameSupport<$t>>(), $support);
                assert_eq!(offset_of!(RmFrameSupport<$t>, fix), 8);
                assert_eq!(offset_of!(RmFrameSupport<$t>, spring), $spring);
                assert_eq!(size_of::<RmFrameNodalLoad<$t>>(), $nodal);
                assert_eq!(offset_of!(RmFrameNodalLoad<$t>, force), 8);
                assert_eq!(size_of::<RmFrameMemberLoad<$t>>(), $load);
                assert_eq!(offset_of!(RmFrameMemberLoad<$t>, fef), 8);
                assert_eq!(size_of::<RmFrameTruss<$t>>(), 64);
                assert_eq!(size_of::<RmFrameFrame<$t>>(), 80);
            }
        };
    }
    #[cfg(target_pointer_width = "64")]
    model_layout!(model_layout_f64, f64, 32, 48, 48, 32, 56, 24, 40, 24);
    #[cfg(target_pointer_width = "64")]
    model_layout!(model_layout_f32, f32, 24, 32, 32, 24, 32, 20, 28, 20);

    #[cfg(feature = "std")]
    #[rustfmt::skip]
    macro_rules! model_precision {
        ($test:ident, $t:ty, $tc:ident, $fc:ident, $ts:ident, $bf:ident, $fs:ident, $mf:ident) => {
            mod $test {
                use super::*;
                use ricemath_frame::{Bar, Frame, Member, MemberLoad, NodalLoad, Support, Truss};
                #[test]
                fn truss_core_bits_and_errors() {
                    let nodes: [[$t; 2]; 3] = [[0.0, 0.0], [4.0, 0.0], [2.0, 3.0]];
                    let mut bars = [(0, 1), (1, 2), (0, 2)].map(|(start, end)| RmFrameBar { start, end, e: 2e8, area: 0.004 });
                    let mut supports = [ RmFrameSupport { node: 0, fix: [1, 1, 0], spring: [0.0; 3] }, RmFrameSupport { node: 1, fix: [0, 1, 0], spring: [0.0; 3] }, ];
                    let loads = [RmFrameNodalLoad { node: 2, force: [10.0, -20.0, 0.0] }];
                    let model = RmFrameTruss { nodes: nodes.as_ptr(), n_nodes: 3, bars: bars.as_ptr(), n_bars: 3, supports: supports.as_ptr(), n_supports: 2, loads: loads.as_ptr(), n_loads: 1 };
                    let cb = bars.map(|b| Bar { start: b.start, end: b.end, e: b.e, area: b.area });
                    let cs = supports.map(|s| Support { node: s.node, fix: s.fix.map(|v| v == 1), spring: s.spring });
                    let cl = loads.map(|l| NodalLoad { node: l.node, force: l.force });
                    let core = Truss { nodes: &nodes, bars: &cb, supports: &cs, loads: &cl };
                    let (mut work, mut disp, mut react, mut out) = ([17.0; 42], [17.0; 6], [17.0; 6], [17.0; 3]);
                    let (mut cw, mut cd, mut cr, mut co) = (work, disp, react, out);
                    ricemath_frame::truss_solve(&core, &mut cw, &mut cd, &mut cr).unwrap();
                    ricemath_frame::bar_forces(&core, &cd, &mut co).unwrap();
                    let mut detail = dirty_detail();
                    // SAFETY: model arrays are live; all writable arrays and detail are separate.
                    unsafe {
                        assert_eq!($tc(&raw const model, &raw mut detail), 0);
                        assert_detail(detail, 0, "", "");
                        assert_eq!($ts(&raw const model, work.as_mut_ptr(), 42, disp.as_mut_ptr(), 6, react.as_mut_ptr(), 6, ptr::null_mut()), 0);
                        assert_eq!($bf(&raw const model, disp.as_ptr(), 6, out.as_mut_ptr(), 3, ptr::null_mut()), 0);
                    }
                    assert_eq!(disp.map(<$t>::to_bits), cd.map(<$t>::to_bits));
                    assert_eq!(react.map(<$t>::to_bits), cr.map(<$t>::to_bits));
                    assert_eq!(out.map(<$t>::to_bits), co.map(<$t>::to_bits));
                    out = [17.0; 3];
                    fails! { $bf(&raw const model, disp.as_ptr(), 5, out.as_mut_ptr(), 3, ptr::null_mut()) => out; 513 }
                    fails! { $bf(&raw const model, disp.as_ptr(), 6, out.as_mut_ptr(), 2, ptr::null_mut()) => out; 1025 }
                    truss_errors(model, &mut bars, &mut supports, core);
                }
                fn truss_errors(model: RmFrameTruss<$t>, bars: &mut [RmFrameBar<$t>; 3], supports: &mut [RmFrameSupport<$t>; 2], core: Truss<'_, $t>) {
                    for case in 0..9 {
                        let mut model = model;
                        bars[0].start = 0;
                        supports[0].fix[0] = 1;
                        model.bars = bars.as_ptr();
                        model.supports = supports.as_ptr();
                        let (mut work, mut disp, mut react) = ([17.0; 42], [17.0; 6], [17.0; 6]);
                        let (mut wl, mut dl) = (42, 6);
                        match case {
                            0 => bars[0].start = 7,
                            1 => supports[0].fix[0] = 2,
                            2 => model.n_supports = 0,
                            3 => wl = 41,
                            4 => dl = 5,
                            5 => model.bars = ptr::null(),
                            6 | 7 => {},
                            _ => { model.loads = ptr::null(); model.n_loads = 0; }
                        }
                        let mp = if case == 6 { ptr::null() } else { &raw const model };
                        let rp = if case == 7 { ptr::null_mut() } else { react.as_mut_ptr() };
                        let mut detail = dirty_detail();
                        // SAFETY: arrays remain live; nulls are rejected before dereferencing.
                        let code = unsafe { $ts(mp, work.as_mut_ptr(), wl, disp.as_mut_ptr(), dl, rp, 6, &raw mut detail) };
                        assert_eq!(code, [257, 257, 2, 513, 1025, 260, 260, 1540, 0][case]);
                        if case < 8 { assert_eq!(disp, [17.0; 6]); assert_eq!(react, [17.0; 6]); }
                        if !matches!(case, 2 | 8) { assert_eq!(work, [17.0; 42]); }
                        if matches!(case, 0 | 1 | 5) { assert_text(detail.field, if case == 1 { "supports" } else { "bars" }); }
                        if case == 2 {
                            let Error::Unstable { dof } = ricemath_frame::truss_solve(&Truss { supports: &[], ..core }, &mut work, &mut disp, &mut react).unwrap_err() else { panic!("expected mechanism") };
                            assert_eq!(detail.index, u64::try_from(dof).unwrap());
                            assert_eq!(detail.set, RM_FRAME_DETAIL_INDEX);
                        }
                    }
                }
                #[test]
                fn frame_core_bits_and_errors() {
                    let mut detail = dirty_detail();
                    let nodes: [[$t; 2]; 4] = [[0.0, 0.0], [0.0, 3.0], [4.0, 3.0], [4.0, 0.0]];
                    let mut members = [(0, 1, 0), (1, 2, 1), (2, 3, 0)].map(|(start, end, release)| { RmFrameMember { start, end, e: 2e8, area: 0.01, inertia: 1e-4, release } });
                    let supports = [0, 3].map(|node| RmFrameSupport { node, fix: [1; 3], spring: [0.0; 3] });
                    let loads = [RmFrameNodalLoad { node: 1, force: [5.0, 0.0, 0.0] }];
                    let ml = [RmFrameMemberLoad { member: 1, fef: ricemath_frame::fef_uniform(-10.0, 4.0).unwrap() }];
                    let mut model = RmFrameFrame { nodes: nodes.as_ptr(), n_nodes: 4, members: members.as_ptr(), n_members: 3, supports: supports.as_ptr(), n_supports: 2, loads: loads.as_ptr(), n_loads: 1, member_loads: ml.as_ptr(), n_member_loads: 1 };
                    let cm = members.map(|m| Member { start: m.start, end: m.end, e: m.e, area: m.area, inertia: m.inertia, release: if m.release == 1 { Release::Start } else { Release::Neither } });
                    let cs = supports.map(|s| Support { node: s.node, fix: [true; 3], spring: s.spring });
                    let cl = loads.map(|l| NodalLoad { node: l.node, force: l.force });
                    let cml = ml.map(|l| MemberLoad { member: l.member, fef: l.fef });
                    let core = Frame { nodes: &nodes, members: &cm, supports: &cs, loads: &cl, member_loads: &cml };
                    let (mut work, mut disp, mut react, mut out) = ([17.0; 156], [17.0; 12], [17.0; 12], [[17.0; 6]; 3]);
                    let (mut cw, mut cd, mut cr, mut co) = (work, disp, react, out);
                    ricemath_frame::frame_solve(&core, &mut cw, &mut cd, &mut cr).unwrap();
                    ricemath_frame::member_end_forces(&core, &cd, &mut co).unwrap();
                    // SAFETY: all model arrays are live and output arrays are separate.
                    unsafe {
                        assert_eq!($fc(&raw const model, ptr::null_mut()), 0);
                        assert_eq!($fs(&raw const model, work.as_mut_ptr(), 156, disp.as_mut_ptr(), 12, react.as_mut_ptr(), 12, ptr::null_mut()), 0);
                        assert_eq!($mf(&raw const model, disp.as_ptr(), 12, out.as_mut_ptr(), 3, ptr::null_mut()), 0);
                    }
                    assert_eq!(disp.map(<$t>::to_bits), cd.map(<$t>::to_bits));
                    assert_eq!(react.map(<$t>::to_bits), cr.map(<$t>::to_bits));
                    assert_eq!( out.map(|r| r.map(<$t>::to_bits)), co.map(|r| r.map(<$t>::to_bits)) );
                    out = [[17.0; 6]; 3];
                    fails! { $mf(&raw const model, disp.as_ptr(), 11, out.as_mut_ptr(), 3, ptr::null_mut()) => out; 513 }
                    fails! { $mf(&raw const model, disp.as_ptr(), 12, out.as_mut_ptr(), 2, ptr::null_mut()) => out; 1025 }
                    for case in 0..4 {
                        (work, disp, react) = ([17.0; 156], [17.0; 12], [17.0; 12]);
                        let mp = if case == 2 { ptr::null() } else { &raw const model };
                        let rp = if case == 3 { ptr::null_mut() } else { react.as_mut_ptr() };
                        // SAFETY: arrays remain live and separate; nulls are rejected.
                        let code = unsafe { $fs(mp, work.as_mut_ptr(), if case == 0 { 155 } else { 156 }, disp.as_mut_ptr(), if case == 1 { 11 } else { 12 }, rp, 12, ptr::null_mut()) };
                        assert_eq!(code, [513, 1025, 260, 1540][case]);
                        assert_eq!((work, disp, react), ([17.0; 156], [17.0; 12], [17.0; 12]));
                    }
                    members[1].release = 9;
                    model.members = members.as_ptr();
                    fails! { $fc(&raw const model, &raw mut detail) => out; 257 }
                    assert_text(detail.field, "members");
                    fails! { $fs(&raw const model, work.as_mut_ptr(), 156, disp.as_mut_ptr(), 12, react.as_mut_ptr(), 12, &raw mut detail) => disp; 257 }
                    assert_eq!(react, [17.0; 12]);
                }
            }
        };
    }
    #[cfg(feature = "std")]
    model_precision! { f64_models, f64, rm_frame_truss_check, rm_frame_frame_check, rm_frame_truss_solve, rm_frame_bar_forces, rm_frame_frame_solve, rm_frame_member_end_forces }
    #[cfg(feature = "std")]
    model_precision! { f32_models, f32, rm_frame_truss_check_f32, rm_frame_frame_check_f32, rm_frame_truss_solve_f32, rm_frame_bar_forces_f32, rm_frame_frame_solve_f32, rm_frame_member_end_forces_f32 }

    #[test]
    fn work_length_and_details() {
        let mut out = 17;
        let mut detail = dirty_detail();
        // SAFETY: out and detail are separate live aligned writable objects.
        let status = unsafe { rm_frame_work_len(6, &raw mut out, &raw mut detail) };
        assert_eq!(status, 0);
        assert_eq!(out, 42);
        assert_detail(detail, 0, "", "");
        for n in [usize::MAX, usize::MAX / 2] {
            for pointer in [&raw mut detail, ptr::null_mut()] {
                fails! { rm_frame_work_len(n, &raw mut out, pointer) => out; 257 }
                assert_eq!(detail.code, 257);
                assert_eq!(detail.set, 0);
                assert_text(detail.field, "n");
            }
        }
        fails! { rm_frame_work_len(6, ptr::null_mut(), ptr::null_mut()) => out; 516 }
        // SAFETY: out is a live aligned writable object; detail is optional.
        let status = unsafe { rm_frame_work_len(0, &raw mut out, ptr::null_mut()) };
        assert_eq!(status, 0);
        assert_eq!(out, 0);
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_becomes_status() {
        let mut detail = dirty_detail();
        let result = invoke::<()>(&[], || panic!("test panic"));
        // SAFETY: detail is a live aligned writable object.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 5);
        assert_detail(detail, 5, "", "the library had an internal error");
    }

    #[test]
    fn codes_and_version() {
        assert_eq!(error_code(&Error::Unstable { dof: 3 }, &[]), 2);
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 3);
        for name in [
            "nodes",
            "bars",
            "members",
            "supports",
            "loads",
            "member_loads",
        ] {
            let error = Error::InvalidInput {
                name,
                reason: "test",
            };
            assert_eq!(error_code(&error, &["model", "work"]), 257);
        }
        let error = Error::InvalidInput {
            name: "x",
            reason: "test",
        };
        assert_eq!(error_code(&error, &[]), 1);
        assert_eq!(rm_frame_error_kind(1281), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"unstable"),
            (3, c"no_value"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (1281, c"invalid_input"),
            (99, c"unknown"),
        ] {
            // SAFETY: the function returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_frame_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the function returns a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_frame_version()) };
        assert_eq!(version.to_bytes(), ricemath_frame::VERSION.as_bytes());
        for (code, release) in [
            (0, Release::Neither),
            (1, Release::Start),
            (2, Release::End),
            (3, Release::Both),
        ] {
            assert_eq!(release_of(code), Some(release));
        }
        assert_eq!(release_of(4), None);
        assert_eq!(release_of(-1), None);
    }
}
