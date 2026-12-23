//! The `_u` and `_propagate` C functions: numbers with an uncertainty.
//!
//! They call the `_propagate` functions of the core crate and add no formula. An error writes
//! nothing to the outputs. A warning or an unavailable output gives status 0 and a `note`.

use super::{
    Fault, RM_FRAME_INVALID_INPUT, RM_FRAME_NULL_POINTER, RM_FRAME_PANIC, RM_FRAME_UNKNOWN_ERROR,
    RmFrameErrorDetail, argument_code, fault_of, finish, release_of,
};
use core::ffi::c_char;
use ricemath_frame::Float;
use ricemath_frame::uncertain::{PropagatedMany, UncertainError, Warning};

/// A `std_dev` is negative, infinite or NaN.
pub const RM_FRAME_BAD_STD_DEV: i32 = 7;
/// The correlation matrix is not valid.
pub const RM_FRAME_BAD_CORRELATION: i32 = 8;
/// The only output is unavailable.
pub const RM_FRAME_UNAVAILABLE: i32 = 9;
/// Note kind: nothing to report.
pub const RM_FRAME_NOTE_NONE: i32 = 0;
/// Note kind: an input is near the end of its range; the result is valid.
pub const RM_FRAME_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable; value and `std_dev` are NaN.
pub const RM_FRAME_NOTE_UNAVAILABLE: i32 = 2;

/// An input with its standard deviation. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// An output with its standard deviation and a note. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Returns a static text for a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_frame_note_text(note: i32) -> *const c_char {
    match note & 255 {
        RM_FRAME_NOTE_NONE => c"nothing to report",
        RM_FRAME_NOTE_NEAR_LIMIT => {
            c"near_limit: the nominal value plus or minus 2 std_dev of an input leaves its range; the result is valid"
        }
        RM_FRAME_NOTE_UNAVAILABLE => {
            c"unavailable: no correct std_dev exists for this output; value and std_dev are NaN"
        }
        _ => c"unknown note",
    }
    .as_ptr()
}

/// Names of the error kinds that this file adds, for `rm_frame_error_kind_name`.
pub(crate) fn kind_name(kind: i32) -> Option<&'static core::ffi::CStr> {
    match kind {
        RM_FRAME_BAD_STD_DEV => Some(c"bad_std_dev"),
        RM_FRAME_BAD_CORRELATION => Some(c"bad_correlation"),
        RM_FRAME_UNAVAILABLE => Some(c"unavailable"),
        _ => None,
    }
}

fn note_of(warning: Option<Warning>, names: &[&str]) -> i32 {
    warning.map_or(RM_FRAME_NOTE_NONE, |w| {
        let at = names.iter().position(|n| *n == w.input).unwrap_or(0);
        i32::try_from(at + 1)
            .ok()
            .and_then(|k| k.checked_mul(256))
            .map_or(RM_FRAME_NOTE_NEAR_LIMIT, |k| RM_FRAME_NOTE_NEAR_LIMIT + k)
    })
}

fn fault_u(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: argument_code(RM_FRAME_BAD_STD_DEV, input, names),
            field: input,
            reason: "std_dev is negative, infinite or NaN",
            index: None,
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_FRAME_BAD_CORRELATION,
            field: "corr",
            reason,
            index: None,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_FRAME_UNAVAILABLE,
            field: "",
            reason: u.reason,
            index: None,
        },
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault {
            code: RM_FRAME_UNKNOWN_ERROR,
            field: "",
            reason: "an unrecognized uncertain error",
            index: None,
        },
    }
}

fn guard<R>(
    names: &[&str],
    call: impl FnOnce() -> Result<R, UncertainError>,
) -> Result<R, Fault> {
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
    result.map_err(|e| fault_u(&e, names))
}

fn null_fault(name: &'static str, names: &[&str]) -> Fault {
    Fault {
        code: argument_code(RM_FRAME_NULL_POINTER, name, names),
        field: name,
        reason: "the pointer is null",
        index: None,
    }
}

/// The fault of a release code that is not 0, 1, 2 or 3.
pub(crate) fn release_fault(inputs: usize) -> Fault {
    Fault {
        code: RM_FRAME_INVALID_INPUT
            .saturating_add(i32::try_from(inputs + 1).unwrap_or(0).saturating_mul(256)),
        field: "release",
        reason: "the code is not 0, 1, 2 or 3",
        index: None,
    }
}

unsafe fn read_arr<T: Float, const N: usize>(p: *const T) -> [T; N] {
    // SAFETY: the caller guarantees a readable array of N entries; null was rejected.
    let s = unsafe { core::slice::from_raw_parts(p, N) };
    core::array::from_fn(|i| s.get(i).copied().unwrap_or(T::ZERO))
}

unsafe fn read_corr<T: Float, const N: usize>(p: *const T) -> [[T; N]; N] {
    // SAFETY: the caller guarantees a readable matrix of N x N entries; null was rejected.
    let s = unsafe { core::slice::from_raw_parts(p, N * N) };
    core::array::from_fn(|i| {
        core::array::from_fn(|j| s.get(i * N + j).copied().unwrap_or(T::ZERO))
    })
}

fn field_of<T: Float>(
    f: &ricemath_frame::uncertain::Field<T>,
    names: &[&str],
) -> (T, T, i32) {
    match f {
        Ok(u) => (u.value, u.std_dev, note_of(u.warning, names)),
        Err(_) => (
            T::from_f64(f64::NAN),
            T::from_f64(f64::NAN),
            RM_FRAME_NOTE_UNAVAILABLE,
        ),
    }
}

/// The body of a `_u` function.
///
/// # Safety
/// `out` is null or valid for `M` entries; `detail` is null or valid for one struct.
pub(crate) unsafe fn u_impl<T: Float, const N: usize, const M: usize>(
    names: &[&'static str; N],
    inputs: [RmMeasured<T>; N],
    out: *mut RmMeasuredOut<T>,
    detail: *mut RmFrameErrorDetail,
    call: impl FnOnce([T; N], [T; N]) -> Result<PropagatedMany<T, M, N>, UncertainError>,
) -> i32 {
    let result = (|| {
        if out.is_null() {
            return Err(Fault {
                code: RM_FRAME_NULL_POINTER
                    .saturating_add(i32::try_from(N + 1).unwrap_or(0).saturating_mul(256)),
                field: "out",
                reason: "the pointer is null",
                index: None,
            });
        }
        let values = inputs.map(|m| m.value);
        let std_dev = inputs.map(|m| m.std_dev);
        let p = guard(names, || call(values, std_dev))?;
        // SAFETY: the caller guarantees M writable entries; null was rejected.
        let dst = unsafe { core::slice::from_raw_parts_mut(out, M) };
        for (d, f) in dst.iter_mut().zip(p.outputs.iter()) {
            let (value, std_dev, note) = field_of(f, names);
            *d = RmMeasuredOut {
                value,
                std_dev,
                note,
            };
        }
        Ok(())
    })();
    // SAFETY: the caller guarantees that detail is null or a separate writable struct.
    unsafe { finish(result, detail) }
}

/// The names of the pointer arguments of a `_propagate` function.
const P_NAMES: [&str; 8] = [
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_note",
    "out_grad",
    "detail",
];

/// The pointer arguments of a `_propagate` function.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PPointers<T> {
    pub(crate) value: *const T,
    pub(crate) std_dev: *const T,
    pub(crate) corr: *const T,
    pub(crate) out_value: *mut T,
    pub(crate) out_std_dev: *mut T,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut T,
}

/// The body of a `_propagate` function.
///
/// # Safety
/// Each non-null pointer is valid for its array; `detail` is null or valid for one struct.
pub(crate) unsafe fn p_impl<T: Float, const N: usize, const M: usize>(
    names: &[&'static str; N],
    ptrs: PPointers<T>,
    detail: *mut RmFrameErrorDetail,
    call: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<PropagatedMany<T, M, N>, UncertainError>,
) -> i32 {
    let PPointers {
        value,
        std_dev,
        corr,
        out_value,
        out_std_dev,
        out_note,
        out_grad,
    } = ptrs;
    let result = (|| {
        for (is_null, name) in [
            (value.is_null(), "value"),
            (std_dev.is_null(), "std_dev"),
            (out_value.is_null(), "out_value"),
            (out_std_dev.is_null(), "out_std_dev"),
            (out_note.is_null(), "out_note"),
        ] {
            if is_null {
                return Err(null_fault(name, &P_NAMES));
            }
        }
        // SAFETY: the pointers are not null and the caller guarantees N readable entries.
        let values = unsafe { read_arr::<T, N>(value) };
        // SAFETY: as above.
        let sd = unsafe { read_arr::<T, N>(std_dev) };
        let matrix = if corr.is_null() {
            None
        } else {
            // SAFETY: the pointer is not null and the caller guarantees N x N entries.
            Some(unsafe { read_corr::<T, N>(corr) })
        };
        let p = guard(names, || call(values, sd, matrix.as_ref()))?;
        // SAFETY: the pointer is not null and the caller guarantees M writable entries.
        let ov = unsafe { core::slice::from_raw_parts_mut(out_value, M) };
        // SAFETY: as above.
        let os = unsafe { core::slice::from_raw_parts_mut(out_std_dev, M) };
        // SAFETY: as above.
        let on = unsafe { core::slice::from_raw_parts_mut(out_note, M) };
        for (((a, b), c), f) in ov
            .iter_mut()
            .zip(os.iter_mut())
            .zip(on.iter_mut())
            .zip(p.outputs.iter())
        {
            (*a, *b, *c) = field_of(f, names);
        }
        if !out_grad.is_null() {
            // SAFETY: the pointer is not null and the caller guarantees M x N writable entries.
            let og = unsafe { core::slice::from_raw_parts_mut(out_grad, M * N) };
            for (d, g) in og.iter_mut().zip(p.gradient.iter().flatten()) {
                *d = *g;
            }
        }
        Ok(())
    })();
    // SAFETY: the caller guarantees that detail is null or a separate writable struct.
    unsafe { finish(result, detail) }
}

/// Writes the `_u` and `_propagate` C functions of one precision.
macro_rules! uncertain_export {
    ($t:ty, $u:ident, $p:ident, $core:path, [$($x:ident),+], [$($rel:ident)?]) => {
        /// Gives the result with its standard deviation. See `ricemath_frame_uncertain.h`.
        /// # Safety
        /// `out` is null or valid for the outputs; `detail` is null or a writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u(
            $($x: RmMeasured<$t>,)+ $($rel: i32,)? out: *mut RmMeasuredOut<$t>,
            detail: *mut RmFrameErrorDetail,
        ) -> i32 {
            let names = [$(stringify!($x)),+];
            $(let Some($rel) = release_of($rel) else {
                // SAFETY: the caller guarantees that detail is null or a writable struct.
                return unsafe {
                    finish(Err(release_fault(names.len())), detail)
                };
            };)?
            // SAFETY: the caller guarantees the pointers as documented.
            unsafe {
                u_impl(&names, [$($x),+], out, detail, |v, s| $core(v, s, None $(, $rel)?))
            }
        }

        /// Gives the result, its standard deviation and the gradient from arrays.
        /// # Safety
        /// Each non-null pointer is valid for its array; `detail` is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(
            value: *const $t, std_dev: *const $t, corr: *const $t, $($rel: i32,)?
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmFrameErrorDetail,
        ) -> i32 {
            let names = [$(stringify!($x)),+];
            $(let Some($rel) = release_of($rel) else {
                // SAFETY: the caller guarantees that detail is null or a writable struct.
                return unsafe { finish(Err(release_fault(names.len())), detail) };
            };)?
            // SAFETY: the caller guarantees the pointers as documented.
            unsafe {
                let ptrs = PPointers { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad };
                p_impl(&names, ptrs, detail, |v, s, c| $core(v, s, c $(, $rel)?))
            }
        }
    };
}

include!("uncertain_exports.rs");
