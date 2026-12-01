//! Section forces under a point load and a partial linear load: replay of the data files
//! (routes O and X) and the independent properties (route P).

use ricemath_frame::diagram::{section_forces, section_forces_linear, section_forces_point};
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
    let v = match function {
        "section_forces_point" => section_forces_point(q, a[7], a[8], a[9], a[10]),
        "section_forces_linear" => section_forces_linear(q, a[7], a[8], a[9], a[10], a[11], a[12]),
        other => panic!("unknown function {other}"),
    };
    v.map(|r| r[entry])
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
    replay::<f64>(include_str!("data/diagram_loads.tsv"), 60);
}

#[test]
fn replays_f32() {
    replay::<f32>(include_str!("data/diagram_loads_f32.tsv"), 60);
}

const Q: [f64; 6] = [2.0, 4.0, 3.0, 1.0, -2.0, 0.5];

#[test]
fn full_span_uniform_linear_equals_section_forces() {
    let eps = f64::EPSILON;
    for w in [-3.0, 0.0, 1.5, 7.0] {
        for x in [0.0, 0.25, 1.0, 2.5, 4.0] {
            let got = section_forces_linear(Q, w, w, 0.0, 4.0, 4.0, x).unwrap();
            let want = section_forces(Q, w, 0.0, 4.0, x).unwrap();
            let scale = 2.0 + 4.0 * 4.0 + 3.0 + w.abs() * 16.0;
            for e in 0..3 {
                assert!(
                    (got[e] - want[e]).abs() <= 8.0 * eps * scale,
                    "w {w} x {x} entry {e}: {} vs {}",
                    got[e],
                    want[e]
                );
            }
        }
    }
}

#[test]
fn zero_point_load_equals_no_load() {
    for a in [0.0, 0.3, 2.0, 4.0] {
        for x in [0.0, 0.3, 1.0, 3.0, 4.0] {
            let got = section_forces_point(Q, 0.0, a, 4.0, x).unwrap();
            let want = section_forces(Q, 0.0, 0.0, 4.0, x).unwrap();
            assert_eq!(got, want, "a {a} x {x}");
        }
    }
}

#[test]
fn station_at_the_point_load_is_left_of_it() {
    let at = section_forces_point(Q, 3.0, 2.0, 4.0, 2.0).unwrap();
    let after = section_forces_point(Q, 3.0, 2.0, 4.0, 2.0 + 2.0_f64.powi(-20)).unwrap();
    assert_eq!(at[1].to_bits(), Q[1].to_bits());
    assert!((after[1] - (Q[1] + 3.0)).abs() < 1e-12);
}

#[test]
fn moment_derivative_is_shear() {
    let h = 1e-6;
    let slope = |m: &dyn Fn(f64) -> f64, x: f64| (m(x + h) - m(x - h)) / (2.0 * h);
    for x in [1.0, 2.0, 3.5] {
        let m = |s: f64| section_forces_linear(Q, -2.0, 5.0, 0.5, 3.0, 4.0, s).unwrap()[2];
        let v = section_forces_linear(Q, -2.0, 5.0, 0.5, 3.0, 4.0, x).unwrap()[1];
        assert!(
            (slope(&m, x) - v).abs() < 1e-7 * (1.0 + v.abs()),
            "linear x {x}"
        );
    }
    for x in [1.0, 3.0] {
        let m = |s: f64| section_forces_point(Q, 3.0, 2.0, 4.0, s).unwrap()[2];
        let v = section_forces_point(Q, 3.0, 2.0, 4.0, x).unwrap()[1];
        assert!(
            (slope(&m, x) - v).abs() < 1e-7 * (1.0 + v.abs()),
            "point x {x}"
        );
    }
}
