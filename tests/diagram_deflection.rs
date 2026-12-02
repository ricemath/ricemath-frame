//! Additional section results: generated routes O and X and independent properties P.

use ricemath_frame::diagram::{
    LinearLoad, section_deflection, section_deflection_couple, section_deflection_linear,
    section_deflection_point, section_forces_couple,
};
use ricemath_frame::{Error, Float};

const COLUMNS: &str = "function\targs\terror\to\tscale\tk\tx";

struct Row {
    function: String,
    args: Vec<f64>,
    error: Option<String>,
    o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn parse(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(COLUMNS), "column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "bad row {l:?}");
            let value = f[2] == "-";
            Row {
                function: f[0].to_string(),
                args: f[1].split(',').map(num).collect(),
                error: (!value).then(|| f[2].to_string()),
                o: if value { num(f[3]) } else { f64::NAN },
                scale: if value { num(f[4]) } else { f64::NAN },
                k: if value { num(f[5]) } else { f64::NAN },
                x: (value && f[6] != "-").then(|| num(f[6])),
            }
        })
        .collect()
}

fn call<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    let entry: usize = format!("{}", a[0].to_f64())
        .parse()
        .expect("the entry is a count");
    let q = [a[1], a[2], a[3], a[4], a[5], a[6]];
    match function {
        "section_forces_couple" => {
            section_forces_couple(q, a[7], a[8], a[9], a[10]).map(|v| v[entry])
        }
        "section_deflection_point" => {
            section_deflection_point(q, a[7], a[8], a[9], a[10], a[11], a[12]).map(|v| v[entry])
        }
        "section_deflection_couple" => {
            section_deflection_couple(q, a[7], a[8], a[9], a[10], a[11], a[12]).map(|v| v[entry])
        }
        "section_deflection_linear" => section_deflection_linear(
            q,
            a[7],
            a[8],
            LinearLoad {
                w1: a[9],
                w2: a[10],
                a: a[11],
                b: a[12],
            },
            a[13],
            a[14],
        )
        .map(|v| v[entry]),
        other => panic!("unknown function {other}"),
    }
}

fn replay<T: Float>(text: &str, min_rows: usize) {
    let rows = parse(text);
    assert!(rows.len() >= min_rows, "too few rows: {}", rows.len());
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let mut failures = Vec::new();
    let (mut errors, mut routes_x) = (0, 0);
    for (i, r) in rows.iter().enumerate() {
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = call(&r.function, &a);
        if let Some(want) = &r.error {
            errors += 1;
            if want == "NoValue" {
                assert!(matches!(got, Err(Error::NoValue { .. })));
                continue;
            }
            let name = want.strip_prefix("InvalidInput:").expect("error name");
            if !matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name) {
                failures.push(format!(
                    "row {i}: expected InvalidInput:{name}, got {got:?}"
                ));
            }
            continue;
        }
        let Ok(y) = got else {
            failures.push(format!("row {i}: unexpected error {got:?}"));
            continue;
        };
        let y = y.to_f64();
        let bound = r.k * (eps * r.scale + tiny);
        if (y - r.o).abs() > bound {
            failures.push(format!(
                "row {i}: got {y:e}, oracle {:e}, bound {bound:e}",
                r.o
            ));
        }
        if let Some(x) = r.x {
            routes_x += 1;
            if (y - x).abs() > bound + (x - r.o).abs() {
                failures.push(format!("row {i}: route X {x:e}, got {y:e}"));
            }
        }
    }
    assert!(errors >= 8, "error rows: {errors}");
    assert!(routes_x > 0, "no route X rows");
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
}

#[test]
fn replays_f64() {
    replay::<f64>(include_str!("data/diagram_deflection.tsv"), 60);
}

#[test]
fn replays_f32() {
    replay::<f32>(include_str!("data/diagram_deflection_f32.tsv"), 60);
}

#[test]
fn fixed_ends_midpoint_and_uniform_equivalence() {
    let d = [0.0; 6];
    for x in [0.0, 4.0] {
        for a in [0.0, 1.0, 2.0, 4.0] {
            assert_eq!(
                section_deflection_point(d, 8.0, 2.0, 3.0, a, 4.0, x).unwrap(),
                [0.0; 2]
            );
            assert_eq!(
                section_deflection_couple(d, 8.0, 2.0, 3.0, a, 4.0, x).unwrap(),
                [0.0; 2]
            );
        }
        assert_eq!(
            section_deflection_linear(
                d,
                8.0,
                2.0,
                LinearLoad {
                    w1: -2.0,
                    w2: 5.0,
                    a: 0.5,
                    b: 3.0
                },
                4.0,
                x
            )
            .unwrap(),
            [0.0; 2]
        );
    }
    let v = section_deflection_point(d, 8.0, 2.0, 3.0, 2.0, 4.0, 2.0).unwrap()[1];
    assert!((v - 3.0 * 64.0 / (192.0 * 16.0)).abs() < 1e-15);
    for x in [0.0, 0.4, 1.0, 2.0, 3.6, 4.0] {
        let d = [1.0, 0.2, -0.1, 2.0, -0.3, 0.15];
        let got = section_deflection_linear(
            d,
            8.0,
            2.0,
            LinearLoad {
                w1: 3.0,
                w2: 3.0,
                a: 0.0,
                b: 4.0,
            },
            4.0,
            x,
        )
        .unwrap();
        let want = section_deflection(d, 8.0, 2.0, 3.0, 4.0, x).unwrap();
        assert!((got[1] - want[1]).abs() < 1e-13);
    }
}

#[test]
fn couple_jump_and_moment_derivative() {
    let q = [2.0, 4.0, 3.0, 1.0, -2.0, 0.5];
    let at = section_forces_couple(q, 3.0, 2.0, 4.0, 2.0).unwrap();
    let h = 1e-6;
    let after = section_forces_couple(q, 3.0, 2.0, 4.0, 2.0 + h).unwrap();
    assert!((after[2] - at[2] + 3.0 - 4.0 * h).abs() < 1e-14);
    for x in [1.0, 3.0] {
        let m = |s| section_forces_couple(q, 3.0, 2.0, 4.0, s).unwrap()[2];
        assert!(((m(x + h) - m(x - h)) / (2.0 * h) - q[1]).abs() < 1e-8);
    }
}
