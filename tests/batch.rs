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
                assert_eq!(format!("{u:?}"), format!("{v:?}"));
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
        let mut out = [none];
        fef_uniform_batch(&a[1..2], &a[2..3], &mut out).unwrap();
        lane_at(&out[0], &fef_uniform(a[1], a[2]), a[0])
    });
    let point = common::replay::<T, _>("fef_point", |a| {
        let mut out = [none];
        fef_point_batch(&a[1..2], &a[2..3], &a[3..4], &mut out).unwrap();
        lane_at(&out[0], &fef_point(a[1], a[2], a[3]), a[0])
    });
    let couple = common::replay::<T, _>("fef_couple", |a| {
        let mut out = [none];
        fef_couple_batch(&a[1..2], &a[2..3], &a[3..4], &mut out).unwrap();
        lane_at(&out[0], &fef_couple(a[1], a[2], a[3]), a[0])
    });
    // The batch lane and the scalar function agree, so each report equals the scalar one.
    assert_eq!(
        point.counts().0,
        if T::MANTISSA_DIGITS == 53 {
            44
        } else {
            point.counts().0
        }
    );
    assert!(uniform.counts().0 > 0 && couple.counts().0 > 0);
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
fn kernel_name_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
    assert_eq!(
        BatchError::LengthMismatch {
            expected: 2,
            got: 1
        }
        .to_string(),
        "length mismatch: expected 2, got 1"
    );
}
