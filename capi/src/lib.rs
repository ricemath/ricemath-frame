//! Thin C layer over `ricemath-frame`, with no formulas of its own.
//! Functions return a status code and write an entire output array only on success.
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

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, ptr};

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
