//! Batch functions: each lane has the bits or the error of the scalar function.
mod common;

use ricemath_frame::{
    BatchError, Error, Float, Lane, batch_kernel, fef_couple, fef_couple_batch, fef_point,
    fef_point_batch, fef_uniform, fef_uniform_batch,
};

fn same<T: Float>(a: &Lane<T>, b: &Lane<T>) {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            for (u, v) in x.iter().zip(y) {
                assert_eq!(u.to_f64().to_bits(), v.to_f64().to_bits());
            }
        }
        (Err(x), Err(y)) => assert_eq!(x, y),
        _ => panic!("ok and error differ"),
    }
}

/// Inputs for lane `i`: a mix of good values, with one bad lane for each special value.
fn pick<T: Float>(i: usize, n: usize, base: [f64; 3], conv: fn(f64) -> T) -> [T; 3] {
    let k = f64::from(u16::try_from(i).unwrap());
    let mut v = [base[0] + k * 0.5, base[1] + k * 0.01, base[2] + k * 0.25];
    if n > 3 && i == 1 {
        v[0] = f64::NAN;
    }
    if n > 3 && i == 2 {
        v[2] = f64::INFINITY;
    }
    if n > 3 && i == 3 {
        v[2] = -1.0;
    }
    [conv(v[0]), conv(v[1]), conv(v[2])]
}

fn check<T: Float>(conv: fn(f64) -> T) {
    for n in [0_usize, 1, 63, 64, 65, 200] {
        let rows: Vec<[T; 3]> = (0..n).map(|i| pick(i, n, [-7.0, 0.5, 4.0], conv)).collect();
        let c0: Vec<T> = rows.iter().map(|r| r[0]).collect();
        let c1: Vec<T> = rows.iter().map(|r| r[1]).collect();
        let c2: Vec<T> = rows.iter().map(|r| r[2]).collect();
        let fill: Lane<T> = Err(Error::NoValue { reason: "unset" });
        let mut out = vec![fill; n];
        fef_uniform_batch(&c0, &c2, &mut out).unwrap();
        for i in 0..n {
            same(&out[i], &fef_uniform(c0[i], c2[i]));
        }
        fef_point_batch(&c0, &c1, &c2, &mut out).unwrap();
        for i in 0..n {
            same(&out[i], &fef_point(c0[i], c1[i], c2[i]));
        }
        fef_couple_batch(&c0, &c1, &c2, &mut out).unwrap();
        for i in 0..n {
            same(&out[i], &fef_couple(c0[i], c1[i], c2[i]));
        }
        if n > 3 {
            assert!(out[1].is_err() && out[2].is_err() && out[3].is_err());
            assert!(out[0].is_ok() && out[4].is_ok());
        }
    }
}

#[test]
fn lanes_equal_scalar_f64() {
    check::<f64>(f64::from_f64);
}

#[test]
fn lanes_equal_scalar_f32() {
    check::<f32>(f32::from_f64);
}

fn lane_at<T: Float>(out: &Lane<T>, want: &Lane<T>, index: T) -> Result<T, Error> {
    same(out, want);
    out.map(|v| common::at(v, index))
}

fn fixture_rows<T: Float>() {
    let none: Lane<T> = Err(Error::NoValue { reason: "unset" });
    let uniform = common::replay::<T, _>("fef_uniform", |a| {
        let mut out = [none; 8];
        fef_uniform_batch(&[a[1]; 8], &[a[2]; 8], &mut out).unwrap();
        lane_at(&out[0], &fef_uniform(a[1], a[2]), a[0])
    });
    let point = common::replay::<T, _>("fef_point", |a| {
        let mut out = [none; 8];
        fef_point_batch(&[a[1]; 8], &[a[2]; 8], &[a[3]; 8], &mut out).unwrap();
        lane_at(&out[0], &fef_point(a[1], a[2], a[3]), a[0])
    });
    let couple = common::replay::<T, _>("fef_couple", |a| {
        let mut out = [none; 8];
        fef_couple_batch(&[a[1]; 8], &[a[2]; 8], &[a[3]; 8], &mut out).unwrap();
        lane_at(&out[0], &fef_couple(a[1], a[2], a[3]), a[0])
    });
    // The batch lane and the scalar function agree, so each report equals the scalar one.
    assert!(uniform.counts().0 > 0 && point.counts().0 > 0 && couple.counts().0 > 0);
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

#[test]
fn wrong_lengths_write_nothing() {
    let mark: Lane<f64> = Err(Error::NoValue { reason: "unset" });
    let one = [1.0_f64];
    let two = [1.0_f64, 2.0];
    let want = Err(BatchError::LengthMismatch {
        expected: 2,
        got: 1,
    });
    let mut out = [mark, mark];
    assert_eq!(fef_uniform_batch(&one, &two, &mut out), want);
    assert_eq!(fef_uniform_batch(&two, &one, &mut out), want);
    assert_eq!(fef_point_batch(&one, &two, &two, &mut out), want);
    assert_eq!(fef_point_batch(&two, &one, &two, &mut out), want);
    assert_eq!(fef_point_batch(&two, &two, &one, &mut out), want);
    assert_eq!(fef_couple_batch(&one, &two, &two, &mut out), want);
    assert_eq!(fef_couple_batch(&two, &one, &two, &mut out), want);
    assert_eq!(fef_couple_batch(&two, &two, &one, &mut out), want);
    assert_eq!(out, [mark, mark]);
    let mut short = [mark];
    assert_eq!(
        fef_uniform_batch(&two, &two, &mut short),
        Err(BatchError::LengthMismatch {
            expected: 1,
            got: 2
        })
    );
    assert_eq!(short, [mark]);
}

#[test]
fn kernel_name_matches_dispatch() {
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") && option_env!("RICEMATH_FORCE_SCALAR").is_none() {
        assert_eq!(batch_kernel(), "avx2");
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = if option_env!("RICEMATH_FORCE_SCALAR").is_none() {
        "neon"
    } else {
        expected
    };
    assert_eq!(batch_kernel(), expected);
    assert_eq!(
        BatchError::LengthMismatch {
            expected: 2,
            got: 1
        }
        .to_string(),
        "length mismatch: expected 2, got 1"
    );
}

// Given the feature and vector hardware, when full vectors and tails run, then scalar bits match.
#[test]
fn vector_edges_match_scalar() {
    for n in [1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17] {
        let loads = [-0.0, 0.0, -1e-300, 1e300, -7.0, 3.25, f64::MAX, f64::NAN];
        let lengths = [1.0, 3.0, 1e-200, 1e200, 0.0, -1.0, f64::INFINITY];
        for load in loads {
            for length in lengths {
                for position in [-0.0, 0.0, length / 3.0, length, -1.0, f64::NAN] {
                    edges::<f64>(n, load, position, length);
                    edges::<f32>(n, load, position, length);
                }
            }
        }
    }
}

fn edges<T: Float>(n: usize, p: f64, a: f64, l: f64) {
    let (p, a, l) = (T::from_f64(p), T::from_f64(a), T::from_f64(l));
    let mut out = vec![Ok([T::ZERO; 6]); n];
    let (ps, positions, lengths) = (vec![p; n], vec![a; n], vec![l; n]);
    fef_uniform_batch(&ps, &lengths, &mut out).unwrap();
    for lane in &out {
        same(lane, &fef_uniform(p, l));
    }
    fef_point_batch(&ps, &positions, &lengths, &mut out).unwrap();
    for lane in &out {
        same(lane, &fef_point(p, a, l));
    }
    fef_couple_batch(&ps, &positions, &lengths, &mut out).unwrap();
    for lane in &out {
        same(lane, &fef_couple(p, a, l));
    }
}

// Given ARM64 and simd, when dispatch runs, then NEON is used unless scalar is forced.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[test]
fn arm64_kernel_selection() {
    let expected = if option_env!("RICEMATH_FORCE_SCALAR").is_some() {
        "scalar"
    } else {
        "neon"
    };
    assert_eq!(batch_kernel(), expected);
}
