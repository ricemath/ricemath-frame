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

fn invoke<T>(inputs: &[&str], call: impl FnOnce() -> Result<T, Error>) -> Result<T, i32> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call))
        .map_err(|_| RM_FRAME_PANIC)?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| error_code(&e, inputs))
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
    let mut k = 0;
    while k < ricemath_frame::VERSION.len() {
        bytes[k] = ricemath_frame::VERSION.as_bytes()[k];
        k += 1;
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
     [$($pointer:ident),*], [$($release:ident)?], [$($value:ident),*], [$($input:ident),*]) => {
        #[doc = $doc]
        /// Returns a status code; the output is written only on success.
        /// # Safety
        /// Each non-null pointer must be aligned and valid for its declared array.
        /// Inputs must be readable and the output writable, without concurrent access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $out) -> i32 {
            let inputs = &[$(stringify!($arg),)* "out"];
            $(if $pointer.is_null() {
                return argument_code(RM_FRAME_NULL_POINTER, stringify!($pointer), inputs);
            })*
            if out.is_null() { return argument_code(RM_FRAME_NULL_POINTER, "out", inputs); }
            $(let Some($release) = release_of($release) else {
                return argument_code(RM_FRAME_INVALID_INPUT, stringify!($release), inputs);
            };)?
            $(// SAFETY: the caller guarantees a readable aligned array; null was rejected.
            let $pointer = unsafe { *$pointer };)*
            match invoke(inputs, || $core($($value),*)) {
                Ok(value) => {
                    // SAFETY: the caller guarantees a writable aligned array; null was rejected.
                    unsafe { *out = value };
                    RM_FRAME_OK
                }
                Err(code) => code,
            }
        }
    };
}

macro_rules! s4m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $i:ident, $l:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $i: f64, $l: f64), [[f64; 6]; 6], [], [], [$e, $a, $i, $l], []);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $i: f32, $l: f32), [[f32; 6]; 6], [], [], [$e, $a, $i, $l], []);
    };
}
macro_rules! s3p2m6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $i:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $i: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [[f64; 6]; 6], [$start, $end], [], [$e, $a, $i, $start, $end], []);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $i: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [[f32; 6]; 6], [$start, $end], [], [$e, $a, $i, $start, $end], []);
    };
}
macro_rules! s2p2m4 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [[f64; 4]; 4], [$start, $end], [], [$e, $a, $start, $end], []);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [[f32; 4]; 4], [$start, $end], [], [$e, $a, $start, $end], []);
    };
}
macro_rules! s4rm6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $e:ident, $a:ident, $i:ident, $l:ident, $release:ident) => {
        export!($doc, $f64, $core, f64, ($e: f64, $a: f64, $i: f64, $l: f64, $release: i32), [[f64; 6]; 6], [], [$release], [$e, $a, $i, $l, $release], []);
        export!($doc, $f32, $core, f32, ($e: f32, $a: f32, $i: f32, $l: f32, $release: i32), [[f32; 6]; 6], [], [$release], [$e, $a, $i, $l, $release], []);
    };
}
macro_rules! s1v6rv6 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $l:ident, $fef:ident, $release:ident) => {
        export!($doc, $f64, $core, f64, ($l: f64, $fef: *const [f64; 6], $release: i32), [f64; 6], [$fef], [$release], [$l, $fef, $release], []);
        export!($doc, $f32, $core, f32, ($l: f32, $fef: *const [f32; 6], $release: i32), [f32; 6], [$fef], [$release], [$l, $fef, $release], []);
    };
}
macro_rules! s2p2v2 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $qx:ident, $qy:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($qx: f64, $qy: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [f64; 2], [$start, $end], [], [$qx, $qy, $start, $end], []);
        export!($doc, $f32, $core, f32, ($qx: f32, $qy: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [f32; 2], [$start, $end], [], [$qx, $qy, $start, $end], []);
    };
}
macro_rules! s1p2v2 {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $qy:ident, $start:ident, $end:ident) => {
        export!($doc, $f64, $core, f64, ($qy: f64, $start: *const [f64; 2], $end: *const [f64; 2]), [f64; 2], [$start, $end], [], [$qy, $start, $end], []);
        export!($doc, $f32, $core, f32, ($qy: f32, $start: *const [f32; 2], $end: *const [f32; 2]), [f32; 2], [$start, $end], [], [$qy, $start, $end], []);
    };
}
s4m6!(
    "Local stiffness matrix of a frame member, row-major 6 x 6.",
    rm_frame_frame_local_stiffness,
    rm_frame_frame_local_stiffness_f32,
    ricemath_frame::element::frame_local_stiffness,
    e,
    a,
    i,
    l
);
s3p2m6!(
    "Global stiffness matrix of a frame member, row-major 6 x 6.",
    rm_frame_frame_global_stiffness,
    rm_frame_frame_global_stiffness_f32,
    ricemath_frame::element::frame_global_stiffness,
    e,
    a,
    i,
    start,
    end
);
s2p2m4!(
    "Global stiffness matrix of a truss bar, row-major 4 x 4.",
    rm_frame_truss_global_stiffness,
    rm_frame_truss_global_stiffness_f32,
    ricemath_frame::element::truss_global_stiffness,
    e,
    a,
    start,
    end
);
s4rm6!(
    "Released local stiffness, row-major 6 x 6.",
    rm_frame_released_local_stiffness,
    rm_frame_released_local_stiffness_f32,
    ricemath_frame::release::released_local_stiffness,
    e,
    a,
    i,
    l,
    release
);
s1v6rv6!(
    "Released fixed-end forces.",
    rm_frame_released_fixed_end,
    rm_frame_released_fixed_end_f32,
    ricemath_frame::release::released_fixed_end,
    l,
    fef,
    release
);
s2p2v2!(
    "Local components of a global load.",
    rm_frame_local_load,
    rm_frame_local_load_f32,
    ricemath_frame::projection::local_load,
    qx,
    qy,
    start,
    end
);
s1p2v2!(
    "Local components of a projected load.",
    rm_frame_projected_load,
    rm_frame_projected_load_f32,
    ricemath_frame::projection::projected_load,
    qy,
    start,
    end
);

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, ptr};

    macro_rules! precision {
        ($test:ident, $t:ty, $local:ident, $global:ident, $truss:ident, $released:ident, $fixed:ident, $load:ident, $projected:ident) => {
            #[test]
            fn $test() {
                let (e, a, i, l): ($t, $t, $t, $t) = (2e8, 0.004, 1e-5, 4.0);
                let (start, end): ([$t; 2], [$t; 2]) = ([0.0, 0.0], [3.0, 4.0]);
                let fef: [$t; 6] = [0.0, 5.0, 3.0, 0.0, 5.0, -3.0];
                let marker: $t = 17.0;
                let mut matrix = [[marker; 6]; 6];
                // SAFETY: all pointers refer to live, aligned arrays of the declared types.
                assert_eq!(unsafe { $local(e, a, i, l, &raw mut matrix) }, 0);
                assert_eq!(
                    matrix.map(|r| r.map(<$t>::to_bits)),
                    ricemath_frame::frame_local_stiffness(e, a, i, l)
                        .unwrap()
                        .map(|r| r.map(<$t>::to_bits))
                );
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(
                    unsafe { $global(e, a, i, &raw const start, &raw const end, &raw mut matrix) },
                    0
                );
                assert_eq!(
                    matrix.map(|r| r.map(<$t>::to_bits)),
                    ricemath_frame::frame_global_stiffness(e, a, i, start, end)
                        .unwrap()
                        .map(|r| r.map(<$t>::to_bits))
                );
                let mut truss = [[17.0; 4]; 4];
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(
                    unsafe { $truss(e, a, &raw const start, &raw const end, &raw mut truss) },
                    0
                );
                assert_eq!(
                    truss.map(|r| r.map(<$t>::to_bits)),
                    ricemath_frame::truss_global_stiffness(e, a, start, end)
                        .unwrap()
                        .map(|r| r.map(<$t>::to_bits))
                );
                let mut vector = [17.0; 6];
                for code in 0..4 {
                    let release = release_of(code).unwrap();
                    // SAFETY: output is a live, aligned array.
                    assert_eq!(unsafe { $released(e, a, i, l, code, &raw mut matrix) }, 0);
                    assert_eq!(
                        matrix.map(|r| r.map(<$t>::to_bits)),
                        ricemath_frame::released_local_stiffness(e, a, i, l, release)
                            .unwrap()
                            .map(|r| r.map(<$t>::to_bits))
                    );
                    // SAFETY: input and output are live, aligned arrays.
                    assert_eq!(
                        unsafe { $fixed(l, &raw const fef, code, &raw mut vector) },
                        0
                    );
                    assert_eq!(
                        vector.map(<$t>::to_bits),
                        ricemath_frame::released_fixed_end(l, fef, release)
                            .unwrap()
                            .map(<$t>::to_bits)
                    );
                }
                let mut pair = [17.0; 2];
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(
                    unsafe { $load(1.0, -2.0, &raw const start, &raw const end, &raw mut pair) },
                    0
                );
                assert_eq!(
                    pair.map(<$t>::to_bits),
                    ricemath_frame::local_load(1.0, -2.0, start, end)
                        .unwrap()
                        .map(<$t>::to_bits)
                );
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(
                    unsafe { $projected(-2.0, &raw const start, &raw const end, &raw mut pair) },
                    0
                );
                assert_eq!(
                    pair.map(<$t>::to_bits),
                    ricemath_frame::projected_load(-2.0, start, end)
                        .unwrap()
                        .map(<$t>::to_bits)
                );
                matrix = [[17.0; 6]; 6];
                // SAFETY: output is a live, aligned array.
                assert_eq!(unsafe { $local(e, a, i, 0.0, &raw mut matrix) }, 1025);
                assert_eq!(
                    matrix.map(|r| r.map(<$t>::to_bits)),
                    [[marker; 6]; 6].map(|r| r.map(<$t>::to_bits))
                );
                assert_eq!(
                    error_code(
                        &ricemath_frame::frame_local_stiffness(e, a, i, 0.0).unwrap_err(),
                        &["e", "a", "i", "l", "out"]
                    ),
                    1025
                );
                // SAFETY: output is a live, aligned array; invalid release is rejected.
                assert_eq!(unsafe { $released(e, a, i, l, 4, &raw mut matrix) }, 1281);
                assert_eq!(
                    matrix.map(|r| r.map(<$t>::to_bits)),
                    [[marker; 6]; 6].map(|r| r.map(<$t>::to_bits))
                );
                vector = [17.0; 6];
                // SAFETY: input and output are live, aligned arrays.
                assert_eq!(
                    unsafe { $fixed(l, &raw const fef, 4, &raw mut vector) },
                    769
                );
                assert_eq!(vector.map(<$t>::to_bits), [marker; 6].map(<$t>::to_bits));
                pair = [17.0; 2];
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(
                    unsafe { $load(1.0, -2.0, &raw const start, &raw const start, &raw mut pair) },
                    1025
                );
                assert_eq!(pair.map(<$t>::to_bits), [marker; 2].map(<$t>::to_bits));
                // SAFETY: null output is checked before use.
                assert_eq!(unsafe { $local(e, a, i, l, ptr::null_mut()) }, 1284);
                // SAFETY: null start is checked before use; other pointers are valid.
                assert_eq!(
                    unsafe { $global(e, a, i, ptr::null(), &raw const end, &raw mut matrix) },
                    1028
                );
                assert_eq!(
                    matrix.map(|r| r.map(<$t>::to_bits)),
                    [[marker; 6]; 6].map(|r| r.map(<$t>::to_bits))
                );
            }
        };
    }
    precision!(
        f64_boundary,
        f64,
        rm_frame_frame_local_stiffness,
        rm_frame_frame_global_stiffness,
        rm_frame_truss_global_stiffness,
        rm_frame_released_local_stiffness,
        rm_frame_released_fixed_end,
        rm_frame_local_load,
        rm_frame_projected_load
    );
    precision!(
        f32_boundary,
        f32,
        rm_frame_frame_local_stiffness_f32,
        rm_frame_frame_global_stiffness_f32,
        rm_frame_truss_global_stiffness_f32,
        rm_frame_released_local_stiffness_f32,
        rm_frame_released_fixed_end_f32,
        rm_frame_local_load_f32,
        rm_frame_projected_load_f32
    );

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
            assert_eq!(
                error_code(
                    &Error::InvalidInput {
                        name,
                        reason: "test"
                    },
                    &["model", "work"]
                ),
                257
            );
        }
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "x",
                    reason: "test"
                },
                &[]
            ),
            1
        );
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
            assert_eq!(
                unsafe { CStr::from_ptr(rm_frame_error_kind_name(code)) },
                name
            );
        }
        // SAFETY: the function returns a static nul-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_frame_version()) }.to_bytes(),
            ricemath_frame::VERSION.as_bytes()
        );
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
