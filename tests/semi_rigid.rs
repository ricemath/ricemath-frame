//! Independent oracle replay and limiting cases for rotational end springs.
use ricemath_frame::element::frame_local_stiffness;
use ricemath_frame::release::{
    released_fixed_end, released_local_stiffness, spring_fixed_end, spring_local_stiffness,
};
use ricemath_frame::{Error, Float, Release};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let columns: Vec<_> = line.split('\t').collect();
        assert_eq!(columns.len(), 7);
        let mut args = columns[1].split_whitespace();
        let entry: usize = args.next().unwrap().parse().unwrap();
        let a: Vec<T> = args.map(|s| T::from_f64(s.parse().unwrap())).collect();
        let result = match columns[0] {
            "spring_local_stiffness" => spring_local_stiffness(a[0], a[1], a[2], a[3], a[4], a[5])
                .map(|k| k[entry / 6][entry % 6]),
            "spring_fixed_end" => {
                spring_fixed_end(a[0], a[1], a[2], a[3], a[4], a[5..].try_into().unwrap())
                    .map(|f| f[entry])
            }
            _ => panic!("unknown function"),
        };
        if columns[2] == "-" {
            let n: Vec<f64> = columns[3..].iter().map(|s| s.parse().unwrap()).collect();
            let y = result.unwrap().to_f64();
            assert!(
                (y - n[0]).abs() <= n[2] * T::EPSILON.to_f64() * n[1],
                "{line}: {y}"
            );
            assert!((n[3] - n[0]).abs() <= 1e-9 * n[1]);
            counts[usize::from(columns[0] == "spring_fixed_end")] += 1;
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == columns[2]),
                "{line}: {result:?}"
            );
            counts[2] += 1;
        }
    }
    assert_eq!(counts, [42, 12, 6]);
}

#[test]
fn invalid_fixed_end_and_extreme_springs() {
    for (args, name) in [
        ([0.0, 1.0, 1.0, 0.0, 0.0], "e"),
        ([1.0, 0.0, 1.0, 0.0, 0.0], "i"),
        ([1.0, 1.0, 0.0, 0.0, 0.0], "l"),
        ([1.0, 1.0, 1.0, -1.0, 0.0], "k1"),
        ([1.0, 1.0, 1.0, 0.0, -1.0], "k2"),
        ([1.0, 1.0, 1.0, 0.0, 0.0], "fef"),
    ] {
        assert!(
            matches!(spring_fixed_end(args[0], args[1], args[2], args[3], args[4], [f64::NAN; 6]), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
    let k = spring_local_stiffness(8.0, 2.0, 1.0, 1.0, f64::MAX / 2.0, 0.0).unwrap();
    let hinge = released_local_stiffness(8.0, 2.0, 1.0, 1.0, Release::End).unwrap();
    for (x, y) in k.iter().flatten().zip(hinge.iter().flatten()) {
        assert!((x - y).abs() <= 8.0 * f64::EPSILON * 96.0);
    }
    assert!(matches!(
        spring_local_stiffness(f64::MAX, 2.0, 1.0, 1.0, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        spring_fixed_end(f32::MAX, 1.0, 1.0, 0.0, 0.0, [1.0; 6]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/semi_rigid.tsv"));
    replay::<f32>(include_str!("data/semi_rigid_f32.tsv"));
}

#[test]
fn hinge_and_rigid_limits() {
    let f = [0.0, -6.0, -1.0, 0.0, -6.0, 1.0];
    for l in [0.75, 1.0, 4.0] {
        let c = 8.0 / l;
        for (k1, k2, release) in [
            (0.0, 0.0, Release::Both),
            (1e15 * c, 0.0, Release::End),
            (1e15 * c, 1e15 * c, Release::Neither),
        ] {
            let k = spring_local_stiffness(8.0, 2.0, 1.0, l, k1, k2).unwrap();
            let expected = released_local_stiffness(8.0, 2.0, 1.0, l, release).unwrap();
            let out = spring_fixed_end(8.0, 1.0, l, k1, k2, f).unwrap();
            let target = released_fixed_end(l, f, release).unwrap();
            let scale = frame_local_stiffness(8.0, 2.0, 1.0, l)
                .unwrap()
                .iter()
                .flatten()
                .copied()
                .map(f64::abs)
                .fold(0.0, f64::max);
            let tol = if k1 == 0.0 { 8.0 * f64::EPSILON } else { 1e-12 };
            for r in 0..6 {
                assert!((out[r] - target[r]).abs() <= tol * 12.0);
                for s in 0..6 {
                    assert!((k[r][s] - expected[r][s]).abs() <= tol * scale);
                    assert_eq!(k[r][s].to_bits(), k[s][r].to_bits());
                }
            }
        }
    }
}
