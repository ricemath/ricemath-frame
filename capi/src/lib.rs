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
                let mut matrix = [[17.0; 6]; 6];
                // SAFETY: all pointers refer to live, aligned arrays of the declared types.
                assert_eq!(unsafe { $local(e, a, i, l, &raw mut matrix) }, 0);
                assert_eq!(matrix.map(|r| r.map(<$t>::to_bits)), ricemath_frame::frame_local_stiffness(e, a, i, l).unwrap().map(|r| r.map(<$t>::to_bits)));
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(unsafe { $global(e, a, i, &raw const start, &raw const end, &raw mut matrix) }, 0);
                assert_eq!(matrix.map(|r| r.map(<$t>::to_bits)), ricemath_frame::frame_global_stiffness(e, a, i, start, end).unwrap().map(|r| r.map(<$t>::to_bits)));
                let mut truss = [[17.0; 4]; 4];
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(unsafe { $truss(e, a, &raw const start, &raw const end, &raw mut truss) }, 0);
                assert_eq!(truss.map(|r| r.map(<$t>::to_bits)), ricemath_frame::truss_global_stiffness(e, a, start, end).unwrap().map(|r| r.map(<$t>::to_bits)));
                let mut vector = [17.0; 6];
                for code in 0..4 {
                    let release = release_of(code).unwrap();
                    // SAFETY: output is a live, aligned array.
                    assert_eq!(unsafe { $released(e, a, i, l, code, &raw mut matrix) }, 0);
                    assert_eq!(matrix.map(|r| r.map(<$t>::to_bits)), ricemath_frame::released_local_stiffness(e, a, i, l, release).unwrap().map(|r| r.map(<$t>::to_bits)));
                    // SAFETY: input and output are live, aligned arrays.
                    assert_eq!(unsafe { $fixed(l, &raw const fef, code, &raw mut vector) }, 0);
                    assert_eq!(vector.map(<$t>::to_bits), ricemath_frame::released_fixed_end(l, fef, release).unwrap().map(<$t>::to_bits));
                }
                let mut pair = [17.0; 2];
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(unsafe { $load(1.0, -2.0, &raw const start, &raw const end, &raw mut pair) }, 0);
                assert_eq!(pair.map(<$t>::to_bits), ricemath_frame::local_load(1.0, -2.0, start, end).unwrap().map(<$t>::to_bits));
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(unsafe { $projected(-2.0, &raw const start, &raw const end, &raw mut pair) }, 0);
                assert_eq!(pair.map(<$t>::to_bits), ricemath_frame::projected_load(-2.0, start, end).unwrap().map(<$t>::to_bits));
                matrix = [[17.0; 6]; 6];
                // SAFETY: output is a live, aligned array.
                assert_eq!(unsafe { $local(e, a, i, 0.0, &raw mut matrix) }, 1025);
                assert_eq!(matrix.map(|r| r.map(<$t>::to_bits)), [[17.0 as $t; 6]; 6].map(|r| r.map(<$t>::to_bits)));
                assert_eq!(error_code(&ricemath_frame::frame_local_stiffness(e, a, i, 0.0).unwrap_err(), &["e", "a", "i", "l", "out"]), 1025);
                // SAFETY: output is a live, aligned array; invalid release is rejected.
                assert_eq!(unsafe { $released(e, a, i, l, 4, &raw mut matrix) }, 1281);
                assert_eq!(matrix.map(|r| r.map(<$t>::to_bits)), [[17.0 as $t; 6]; 6].map(|r| r.map(<$t>::to_bits)));
                vector = [17.0; 6];
                // SAFETY: input and output are live, aligned arrays.
                assert_eq!(unsafe { $fixed(l, &raw const fef, 4, &raw mut vector) }, 769);
                assert_eq!(vector.map(<$t>::to_bits), [17.0 as $t; 6].map(<$t>::to_bits));
                pair = [17.0; 2];
                // SAFETY: inputs and output are live, aligned arrays.
                assert_eq!(unsafe { $load(1.0, -2.0, &raw const start, &raw const start, &raw mut pair) }, 1025);
                assert_eq!(pair.map(<$t>::to_bits), [17.0 as $t; 2].map(<$t>::to_bits));
                // SAFETY: null output is checked before use.
                assert_eq!(unsafe { $local(e, a, i, l, ptr::null_mut()) }, 1284);
                // SAFETY: null start is checked before use; other pointers are valid.
                assert_eq!(unsafe { $global(e, a, i, ptr::null(), &raw const end, &raw mut matrix) }, 1028);
                assert_eq!(matrix.map(|r| r.map(<$t>::to_bits)), [[17.0 as $t; 6]; 6].map(|r| r.map(<$t>::to_bits)));
            }
        };
    }
    precision!(f64_boundary, f64, rm_frame_frame_local_stiffness, rm_frame_frame_global_stiffness, rm_frame_truss_global_stiffness, rm_frame_released_local_stiffness, rm_frame_released_fixed_end, rm_frame_local_load, rm_frame_projected_load);
    precision!(f32_boundary, f32, rm_frame_frame_local_stiffness_f32, rm_frame_frame_global_stiffness_f32, rm_frame_truss_global_stiffness_f32, rm_frame_released_local_stiffness_f32, rm_frame_released_fixed_end_f32, rm_frame_local_load_f32, rm_frame_projected_load_f32);

    #[test]
    fn codes_and_version() {
        assert_eq!(error_code(&Error::Unstable { dof: 3 }, &[]), 2);
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 3);
        for name in ["nodes", "bars", "members", "supports", "loads", "member_loads"] {
            assert_eq!(error_code(&Error::InvalidInput { name, reason: "test" }, &["model", "work"]), 257);
        }
        assert_eq!(error_code(&Error::InvalidInput { name: "x", reason: "test" }, &[]), 1);
        assert_eq!(rm_frame_error_kind(1281), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"unstable"), (3, c"no_value"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (1281, c"invalid_input"), (99, c"unknown")] {
            // SAFETY: the function returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_frame_error_kind_name(code)) }, name);
        }
        // SAFETY: the function returns a static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_frame_version()) }.to_bytes(), ricemath_frame::VERSION.as_bytes());
        for (code, release) in [(0, Release::Neither), (1, Release::Start), (2, Release::End), (3, Release::Both)] {
            assert_eq!(release_of(code), Some(release));
        }
        assert_eq!(release_of(4), None);
        assert_eq!(release_of(-1), None);
    }
}
