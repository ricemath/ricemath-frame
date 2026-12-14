//! Given fixture inputs, batch calls preserve scalar bits and errors in each lane.
mod common;

use ricemath_frame::{
    BatchError, Error, Float, batch_kernel, fef_point, fef_point_batch, fef_uniform,
    fef_uniform_batch,
};

fn same<T: Float>(got: Result<[T; 6], Error>, expected: Result<[T; 6], Error>) {
    match (got, expected) {
        (Ok(got), Ok(expected)) => {
            for (g, e) in got.into_iter().zip(expected) {
                // Conversion is exact for f32 and preserves the sign of zero.
                assert_eq!(g.to_f64().to_bits(), e.to_f64().to_bits());
            }
        }
        (got, expected) => assert_eq!(got, expected),
    }
}

fn fixtures<T: Float>() {
    for name in ["fef_uniform", "fef_point"] {
        let rows: Vec<_> = common::rows::<T>()
            .into_iter()
            .filter(|r| r.function == name)
            .collect();
        for n in [0, 1, 63, 64, 65, 200] {
            // Rotate the fixture start so every row occurs even for one lane.
            for start in 0..rows.len() {
                let mut load = Vec::new();
                let mut position = Vec::new();
                let mut length = Vec::new();
                for row in rows.iter().cycle().skip(start).take(n) {
                    let a: Vec<_> = row.args.iter().copied().map(T::from_f64).collect();
                    load.push(a[1]);
                    position.push(if name == "fef_point" { a[2] } else { T::ZERO });
                    length.push(if name == "fef_point" { a[3] } else { a[2] });
                }
                let mut out = vec![
                    Err(Error::NoValue {
                        reason: "unwritten lane"
                    });
                    n
                ];
                if name == "fef_uniform" {
                    assert_eq!(fef_uniform_batch(&load, &length, &mut out), Ok(()));
                } else {
                    assert_eq!(fef_point_batch(&load, &position, &length, &mut out), Ok(()));
                }
                for (((got, q), a), l) in out.into_iter().zip(load).zip(position).zip(length) {
                    same(
                        got,
                        if name == "fef_uniform" {
                            fef_uniform(q, l)
                        } else {
                            fef_point(q, a, l)
                        },
                    );
                }
            }
        }
        let report = common::replay::<T, _>(name, |a| {
            let mut out = [Err(Error::NoValue {
                reason: "unwritten lane",
            })];
            if name == "fef_uniform" {
                assert_eq!(fef_uniform_batch(&[a[1]], &[a[2]], &mut out), Ok(()));
            } else {
                assert_eq!(fef_point_batch(&[a[1]], &[a[2]], &[a[3]], &mut out), Ok(()));
            }
            out[0].map(|v| common::at(v, a[0]))
        });
        assert!(report.counts().0 > 0);
    }
}

fn isolated_errors<T: Float>() {
    for bad in [f64::NAN, f64::INFINITY, -1.0, f64::MAX] {
        for index in [0, 63, 64, 199] {
            let mut l = [T::TWO; 200];
            l[index] = T::from_f64(bad);
            let mut out = [Err(Error::NoValue {
                reason: "unwritten lane",
            }); 200];
            assert_eq!(fef_uniform_batch(&[T::TWO; 200], &l, &mut out), Ok(()));
            for (got, length) in out.into_iter().zip(l) {
                same(got, fef_uniform(T::TWO, length));
            }
            assert_eq!(
                fef_point_batch(&[T::TWO; 200], &[T::ONE; 200], &l, &mut out),
                Ok(())
            );
            for (got, length) in out.into_iter().zip(l) {
                same(got, fef_point(T::TWO, T::ONE, length));
            }
        }
    }
}

#[test]
fn fixture_bits_and_isolated_errors_f64() {
    fixtures::<f64>();
    isolated_errors::<f64>();
}
#[test]
fn fixture_bits_and_isolated_errors_f32() {
    fixtures::<f32>();
    isolated_errors::<f32>();
}

// Given any mismatched slice, when called, then the typed error leaves output intact.
#[test]
fn lengths_are_checked_before_writes() {
    for n in [0, 1, 3] {
        let v = vec![1.0_f64; n];
        let mut out = [Err(Error::NoValue {
            reason: "unwritten lane",
        }); 2];
        for (result, name) in [
            (fef_uniform_batch(&[1.0; 2], &v, &mut out), "l"),
            (fef_point_batch(&[1.0; 2], &v, &[2.0; 2], &mut out), "a"),
            (fef_point_batch(&[1.0; 2], &[1.0; 2], &v, &mut out), "l"),
        ] {
            assert_eq!(
                result,
                Err(BatchError {
                    name,
                    expected: 2,
                    actual: n
                })
            );
            assert_eq!(
                out,
                [Err(Error::NoValue {
                    reason: "unwritten lane"
                }); 2]
            );
        }
        let mut dst = vec![
            Err(Error::NoValue {
                reason: "unwritten lane"
            });
            n
        ];
        for result in [
            fef_uniform_batch(&[1.0; 2], &[2.0; 2], &mut dst),
            fef_point_batch(&[1.0; 2], &[1.0; 2], &[2.0; 2], &mut dst),
        ] {
            assert_eq!(
                result,
                Err(BatchError {
                    name: "out",
                    expected: 2,
                    actual: n
                })
            );
            assert!(dst.iter().all(|r| *r
                == Err(Error::NoValue {
                    reason: "unwritten lane"
                })));
        }
    }
    assert_eq!(batch_kernel(), "scalar");
}
