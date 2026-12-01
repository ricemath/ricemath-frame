//! Fixture replay and route P checks for member end releases.
mod common;

use ricemath_frame::element::frame_local_stiffness;
use ricemath_frame::release::{released_fixed_end, released_local_stiffness};
use ricemath_frame::{Error, Float, Release};

fn stiffness<T: Float>(a: &[T]) -> Result<T, Error> {
    released_local_stiffness(a[1], a[2], a[3], a[4], common::release(a[5]))
        .map(|k| common::at2(k, a[0]))
}

fn fixed_end<T: Float>(a: &[T]) -> Result<T, Error> {
    released_fixed_end(
        a[1],
        [a[3], a[4], a[5], a[6], a[7], a[8]],
        common::release(a[2]),
    )
    .map(|v| common::at(v, a[0]))
}

#[test]
fn stiffness_replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("released_local_stiffness", stiffness).counts(),
        (578, 2, 576)
    );
}

#[test]
fn stiffness_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("released_local_stiffness", stiffness).counts(),
        (578, 2, 576)
    );
}

#[test]
fn fixed_end_replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("released_fixed_end", fixed_end).counts(),
        (122, 2, 120)
    );
}

#[test]
fn fixed_end_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("released_fixed_end", fixed_end).counts(),
        (122, 2, 120)
    );
}

fn close(actual: f64, expected: f64, scale: f64) {
    let ulp = f64::from_bits(scale.to_bits() + 1) - scale;
    assert!(
        (actual - expected).abs() <= 8.0 * ulp,
        "{actual} != {expected}"
    );
}

#[test]
fn neither_preserves_bits() {
    for (e, a, i, l) in [(2e8, 0.004, 8e-5, 4.0), (3e4, 0.09, 6.75e-4, 3.0)] {
        let k = released_local_stiffness(e, a, i, l, Release::Neither).unwrap();
        let original = frame_local_stiffness(e, a, i, l).unwrap();
        for (x, y) in k.iter().flatten().zip(original.iter().flatten()) {
            assert_eq!(f64::to_bits(*x), f64::to_bits(*y));
        }
    }
    let f = [-0.0_f64, 2.5, -7.0, 3.0, -11.0, 13.0];
    let out = released_fixed_end(3.0, f, Release::Neither).unwrap();
    for (x, y) in out.into_iter().zip(f) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn released_rows_columns_and_symmetry() {
    for (release, indices) in [
        (Release::Start, &[2][..]),
        (Release::End, &[5][..]),
        (Release::Both, &[2, 5][..]),
    ] {
        for l in [0.75, 3.0, 1e13] {
            let k = released_local_stiffness(2e8, 0.004, 8e-5, l, release).unwrap();
            for r in 0..6 {
                for c in 0..6 {
                    if indices.contains(&r) || indices.contains(&c) {
                        assert_eq!(f64::to_bits(k[r][c]), 0);
                    }
                    close(k[r][c], k[c][r], k[r][c].abs().max(k[c][r].abs()));
                }
            }
        }
    }
}

#[test]
fn start_bending_matches_closed_form() {
    for (e, i, l) in [(2e8, 8e-5, 4.0), (3e4, 6.75e-4, 3.0), (7.0, 0.25, 0.75)] {
        let k = released_local_stiffness(e, 0.004, i, l, Release::Start).unwrap();
        let q = 3.0 * e * i / l / l / l;
        let expected = [
            [1.0, 0.0, -1.0, l],
            [0.0; 4],
            [-1.0, 0.0, 1.0, -l],
            [l, 0.0, -l, l * l],
        ];
        for (r, row) in [1, 2, 4, 5].into_iter().zip(expected) {
            for (c, value) in [1, 2, 4, 5].into_iter().zip(row) {
                close(k[r][c], q * value, (q * value).abs());
            }
        }
    }
}

#[test]
fn fixed_end_releases_preserve_equilibrium() {
    for release in [
        Release::Neither,
        Release::Start,
        Release::End,
        Release::Both,
    ] {
        for l in [0.75, 3.0, 1e13] {
            for f in [
                [7.0_f64, -11.0, 13.0, -17.0, 19.0, -23.0],
                [0.0; 6],
                [1e-12, 2e-12, -3e-12, 4e-12, -5e-12, 6e-12],
            ] {
                let out = released_fixed_end(l, f, release).unwrap();
                if matches!(release, Release::Start | Release::Both) {
                    assert_eq!(out[2].to_bits(), 0);
                }
                if matches!(release, Release::End | Release::Both) {
                    assert_eq!(out[5].to_bits(), 0);
                }
                close(
                    out[1] + out[4],
                    f[1] + f[4],
                    f[1].abs()
                        .max(f[4].abs())
                        .max(out[1].abs())
                        .max(out[4].abs()),
                );
                close(
                    out[2] + out[5] + l * out[4],
                    f[2] + f[5] + l * f[4],
                    f[2].abs().max(f[5].abs()).max((l * f[4]).abs()),
                );
                assert_eq!(out[0].to_bits(), f[0].to_bits());
                assert_eq!(out[3].to_bits(), f[3].to_bits());
            }
        }
    }
}

#[test]
fn invalid_inputs_and_overflow() {
    for (args, name) in [
        ([0.0, 1.0, 1.0, 1.0], "e"),
        ([1.0, f64::NAN, 1.0, 1.0], "a"),
        ([1.0, 1.0, -1.0, 1.0], "i"),
        ([1.0, 1.0, 1.0, 0.0], "l"),
    ] {
        assert!(
            matches!(released_local_stiffness(args[0], args[1], args[2], args[3], Release::Both), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
    assert!(matches!(
        released_fixed_end(0.0, [f64::NAN; 6], Release::Neither),
        Err(Error::InvalidInput { name: "l", .. })
    ));
    for j in 0..6 {
        let mut f = [0.0_f64; 6];
        f[j] = f64::NAN;
        assert!(matches!(
            released_fixed_end(1.0, f, Release::Both),
            Err(Error::InvalidInput { name: "fef", .. })
        ));
    }
    assert!(matches!(
        released_local_stiffness(1e300_f64, 1e10, 1.0, 1.0, Release::Neither),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        released_fixed_end(0.25, [f64::MAX; 6], Release::Start),
        Err(Error::NoValue { .. })
    ));
}
