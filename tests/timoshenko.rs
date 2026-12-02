//! Timoshenko stiffness behavior tests.
use ricemath_frame::release::{timoshenko_global_stiffness, timoshenko_local_stiffness};
use ricemath_frame::{Error, Float};
use std::fs;
use std::path::PathBuf;

fn replay<T: Float>(file: &str, function: &str, global: bool) {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "data", file]
        .iter()
        .collect();
    let text = fs::read_to_string(path).unwrap();
    let mut count = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] != function {
            continue;
        }
        let values: Vec<T> = fields[1]
            .split_whitespace()
            .map(|value| T::from_f64(value.parse().unwrap()))
            .collect();
        let entry: usize = fields[1]
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let result = if global {
            timoshenko_global_stiffness(
                values[1],
                values[2],
                values[3],
                values[4],
                values[5],
                [values[6], values[7]],
                [values[8], values[9]],
            )
        } else {
            timoshenko_local_stiffness(
                values[1], values[2], values[3], values[4], values[5], values[6],
            )
        };
        if fields[2] != "-" {
            match result {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, fields[2], "{line}"),
                other => panic!("{line}: expected invalid input, got {other:?}"),
            }
            count += 1;
            continue;
        }
        let result = result.unwrap();
        let row = entry / 6;
        let column = entry % 6;
        let got = result[row][column].to_f64();
        let oracle: f64 = fields[3].parse().unwrap();
        let scale: f64 = fields[4].parse().unwrap();
        let k: f64 = fields[5].parse().unwrap();
        let tolerance = k * (T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64());
        assert!((got - oracle).abs() <= tolerance, "{line}: got {got:e}");
        let route_x: f64 = fields[6].parse().unwrap();
        assert!(
            (got - route_x).abs() <= tolerance + (route_x - oracle).abs(),
            "{line}: X route differs, got {got:e}, expected {route_x:e}"
        );
        count += 1;
    }
    assert!(count > 0, "no rows for {function}");
}
fn check<T: Float>() {
    let k = timoshenko_local_stiffness(
        T::from_f64(200.0),
        T::from_f64(80.0),
        T::from_f64(2.0),
        T::from_f64(1.5),
        T::from_f64(3.0),
        T::from_f64(4.0),
    )
    .unwrap();
    for r in 0..6 {
        for s in 0..6 {
            assert!((k[r][s] - k[s][r]).abs().to_f64() < 1e-4);
        }
    }
    let rigid = timoshenko_local_stiffness(200.0, 1.0e30, 2.0, 1.5, 3.0, 4.0).unwrap();
    let eb = ricemath_frame::element::frame_local_stiffness(200.0, 2.0, 3.0, 4.0).unwrap();
    for r in 0..6 {
        for s in 0..6 {
            assert!((rigid[r][s] - eb[r][s]).abs() < 1e-10);
        }
    }
    let g = timoshenko_global_stiffness(200.0_f64, 80.0, 2.0, 1.5, 3.0, [0.0, 0.0], [0.0, 4.0])
        .unwrap();
    assert!(g[0][0] > 0.0);
}
#[test]
fn f64_and_f32_properties() {
    check::<f64>();
    check::<f32>();
}
#[test]
fn errors_name_inputs() {
    assert!(matches!(
        timoshenko_local_stiffness(0.0_f64, 1.0, 1.0, 1.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
}

#[test]
fn generated_rows_match_oracle_and_float_route() {
    replay::<f64>("timoshenko.tsv", "timoshenko_local_stiffness", false);
    replay::<f32>("timoshenko_f32.tsv", "timoshenko_local_stiffness", false);
    replay::<f64>("timoshenko.tsv", "timoshenko_global_stiffness", true);
    replay::<f32>("timoshenko_f32.tsv", "timoshenko_global_stiffness", true);
}
