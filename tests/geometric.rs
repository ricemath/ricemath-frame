//! Given geometric fixture rows, replay both precisions and check independent properties.
use ricemath_frame::element::{
    frame_global_geometric_stiffness as global, frame_local_geometric_stiffness as local,
};
use ricemath_frame::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let args: Vec<_> = fields[1].split(',').collect();
        let entry: usize = args[0].parse().unwrap();
        let a: Vec<T> = args[1..]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let result = if fields[0] == "frame_local_geometric_stiffness" {
            local(a[0], a[1])
        } else {
            assert_eq!(fields[0], "frame_global_geometric_stiffness");
            global(a[0], [a[1], a[2]], [a[3], a[4]])
        };
        if fields[2] != "-" {
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => assert_eq!(name, fields[2]),
                Error::NoValue { .. } => assert_eq!(fields[2], "NoValue"),
                other => assert_eq!(other.to_string(), fields[2]),
            }
            counts[2] += 1;
            continue;
        }
        let v: Vec<f64> = fields[3..].iter().map(|s| s.parse().unwrap()).collect();
        let y = result.unwrap()[entry / 6][entry % 6].to_f64();
        assert!(
            (y - v[0]).abs() <= v[2] * T::EPSILON.to_f64() * v[1],
            "{line}: {y}"
        );
        assert!((v[3] - v[0]).abs() <= 1e-9 * v[1], "{line}");
        counts[usize::from(fields[0].contains("global"))] += 1;
    }
    assert_eq!(counts, [20, 21, 4]);
}

#[test]
fn fixture_bounds_and_errors() {
    replay::<f64>(include_str!("data/geometric.tsv"));
    replay::<f32>(include_str!("data/geometric_f32.tsv"));
}

fn bits<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

fn properties<T: Float>() {
    let z = T::ZERO;
    let l = T::from_f64(5.0);
    for rotated in [false, true] {
        let matrix = |n| {
            let end = [-T::TWO, T::from_f64(6.0)];
            if rotated {
                global(n, [T::ONE, T::TWO], end)
            } else {
                local(n, l)
            }
            .unwrap()
        };
        for n in [T::from_f64(-1000.0), T::from_f64(25000.0)] {
            let (k, doubled, zero) = (matrix(n), matrix(T::TWO * n), matrix(z));
            for r in 0..6 {
                for c in 0..6 {
                    assert_eq!(bits(k[r][c]), bits(k[c][r]));
                    assert_eq!(bits(doubled[r][c]), bits(T::TWO * k[r][c]));
                    assert_eq!(bits(zero[r][c].abs()), 0);
                }
                for c in [0, 1] {
                    let force = (k[r][c] + k[r][c + 3]).abs();
                    let scale = k[r][c].abs() + k[r][c + 3].abs();
                    assert!(force <= T::from_f64(4.0) * T::EPSILON * scale);
                }
            }
        }
    }
}

#[test]
fn symmetry_translation_linearity_and_zero() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn extreme_lengths_and_overflow() {
    for l in [1e-20_f32, 1e20] {
        let k = local(1e-10_f32, l).unwrap();
        assert!(k[1][1].is_finite() && k[2][2].is_finite());
        assert_eq!(k, global(1e-10_f32, [0.0, 0.0], [l, 0.0]).unwrap());
    }
    assert!(matches!(local(f32::MAX, 0.01), Err(Error::NoValue { .. })));
    assert!(matches!(
        local(1.0_f64, f64::INFINITY),
        Err(Error::InvalidInput { name: "l", .. })
    ));
    assert!(matches!(
        global(f64::NAN, [f64::NAN, 0.0], [0.0, 0.0]),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        global(1.0_f32, [0.0, 0.0], [f32::INFINITY, 0.0]),
        Err(Error::InvalidInput { name: "end", .. })
    ));
}
