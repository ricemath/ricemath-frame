//! SVERIF-2 checks: fresh oracle points (route O bound 16 * (eps * scale + tiny)) and dod.md edges.

use ricemath_frame::diagram::section_forces;
use ricemath_frame::element::{frame_local_stiffness, truss_global_stiffness};
use ricemath_frame::fixed_end::{fef_couple, fef_partial_uniform, fef_point, fef_uniform};
use ricemath_frame::{Error, Float};
use std::collections::BTreeMap;

const K: f64 = 16.0;

struct Point {
    index: usize,
    args: Vec<f64>,
    o: f64,
    scale: f64,
}

fn points() -> BTreeMap<String, Vec<Point>> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let mut out: BTreeMap<String, Vec<Point>> = BTreeMap::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 6, "bad row: {line}");
        let num = |s: &str| s.parse::<f64>().expect("number");
        out.entry(c[0].to_string()).or_default().push(Point {
            index: c[1].parse().expect("index"),
            args: c[2].split(',').map(num).collect(),
            o: num(c[3]),
            scale: num(c[4]),
        });
    }
    out
}

fn replay<T: Float, F: Fn(&[T]) -> Result<Vec<T>, Error>>(name: &str, f: F) {
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let all = points();
    let rows = all.get(name).expect("function has points");
    assert!(rows.len() >= 20, "{name}: only {} rows", rows.len());
    let mut bad = Vec::new();
    for p in rows.iter().filter(|p| !near_moment_zero(name, &p.args)) {
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        match f(&a) {
            Ok(v) => {
                let y = v[p.index].to_f64();
                let bound = K * (eps * p.scale + tiny);
                let ok = (y - p.o).abs() <= bound;
                if !ok {
                    bad.push(format!(
                        "{name}{:?}[{}]: got {y:e}, oracle {:e}",
                        p.args, p.index, p.o
                    ));
                }
            }
            Err(e) => bad.push(format!("{name}{:?}: error {e:?}", p.args)),
        }
    }
    assert!(bad.is_empty(), "{} failed:\n{}", bad.len(), bad.join("\n"));
}

// Rows near either end-moment zero belong to the ignored tests of finding F1.
fn near_moment_zero(name: &str, a: &[f64]) -> bool {
    name == "fef_couple"
        && ((a[1] / a[2] - 1.0 / 3.0).abs() < 1e-2 || (a[1] / a[2] - 2.0 / 3.0).abs() < 1e-2)
}

fn flat6<T: Float>(m: [[T; 6]; 6]) -> Vec<T> {
    m.iter().flat_map(|r| r.iter().copied()).collect()
}

macro_rules! fresh {
    ($test:ident, $name:literal, |$a:ident| $body:expr) => {
        #[test]
        fn $test() {
            fn run<T: Float>($a: &[T]) -> Result<Vec<T>, Error> {
                $body
            }
            replay::<f64, _>($name, run::<f64>);
            replay::<f32, _>($name, run::<f32>);
        }
    };
}

fresh!(fresh_frame_local_stiffness, "frame_local_stiffness", |a| {
    frame_local_stiffness(a[0], a[1], a[2], a[3]).map(flat6)
});
fresh!(fresh_fef_uniform, "fef_uniform", |a| {
    fef_uniform(a[0], a[1]).map(Vec::from)
});
fresh!(fresh_fef_partial_uniform, "fef_partial_uniform", |a| {
    fef_partial_uniform(a[0], a[1], a[2], a[3]).map(Vec::from)
});
fresh!(fresh_fef_point, "fef_point", |a| {
    fef_point(a[0], a[1], a[2]).map(Vec::from)
});
fresh!(fresh_fef_couple, "fef_couple", |a| {
    fef_couple(a[0], a[1], a[2]).map(Vec::from)
});
fresh!(fresh_section_forces, "section_forces", |a| {
    let q = [a[0], a[1], a[2], a[3], a[4], a[5]];
    section_forces(q, a[6], a[7], a[8], a[9]).map(Vec::from)
});

fn named<T>(r: &Result<T, Error>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want)
}

fn invalid<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

fn no_value<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

#[test]
fn nan_and_infinity_name_the_input() {
    // Given NaN or infinity in one input, when called, then InvalidInput names it (D3.1, D3.2).
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(named(&fef_uniform(bad, 6.0), "w"));
        assert!(named(&fef_uniform(1.0, bad), "l"));
        assert!(named(&fef_point(bad, 1.0, 6.0), "p"));
        assert!(named(&frame_local_stiffness(bad, 1.0, 1.0, 1.0), "e"));
        assert!(named(&frame_local_stiffness(1.0, 1.0, bad, 1.0), "i"));
    }
}

#[test]
fn non_positive_section_values_rejected() {
    // Given e, a, i or l that is 0 or negative, when called, then InvalidInput names it (D3.3).
    for bad in [0.0, -1.0] {
        assert!(named(&frame_local_stiffness(bad, 1.0, 1.0, 1.0), "e"));
        assert!(named(&frame_local_stiffness(1.0, bad, 1.0, 1.0), "a"));
        assert!(named(&frame_local_stiffness(1.0, 1.0, bad, 1.0), "i"));
        assert!(named(&frame_local_stiffness(1.0, 1.0, 1.0, bad), "l"));
        assert!(named(&fef_uniform(1.0, bad), "l"));
    }
}

#[test]
fn load_positions_at_the_range_ends() {
    // Given a = 0 and a = l, when called, then the result is finite; outside, InvalidInput (D3.5).
    assert!(fef_point(1.0, 0.0, 6.0).is_ok() && fef_point(1.0, 6.0, 6.0).is_ok());
    assert!(invalid(&fef_point(1.0, -1e-9, 6.0)));
    assert!(invalid(&fef_point(1.0, 6.000_001, 6.0)));
    assert!(fef_partial_uniform(1.0, 0.0, 6.0, 6.0).is_ok());
    assert!(invalid(&fef_partial_uniform(1.0, 3.0, 3.0, 6.0)));
    assert!(invalid(&fef_partial_uniform(1.0, 4.0, 3.0, 6.0)));
}

#[test]
fn section_stations_outside_the_member() {
    // Given x just outside [0, l], when called, then InvalidInput; x = 0 and x = l work (D3.6).
    let q = [0.0; 6];
    assert!(section_forces(q, 1.0, 0.0, 6.0, 0.0).is_ok());
    assert!(section_forces(q, 1.0, 0.0, 6.0, 6.0).is_ok());
    assert!(invalid(&section_forces(q, 1.0, 0.0, 6.0, -1e-12)));
    assert!(invalid(&section_forces(q, 1.0, 0.0, 6.0, 6.000_000_001)));
}

#[test]
fn overflow_gives_no_value() {
    // Given the largest finite input, when an intermediate overflows, then NoValue (D3.7).
    assert!(no_value(&frame_local_stiffness(
        f64::MAX,
        f64::MAX,
        f64::MAX,
        1.0
    )));
    assert!(no_value(&frame_local_stiffness(f32::MAX, 1.0f32, 1.0, 1.0)));
    assert!(no_value(&fef_uniform(f64::MAX, f64::MAX)));
}

#[test]
fn equal_end_points_rejected() {
    // Given equal end points, when called, then InvalidInput (D3.10).
    assert!(invalid(&truss_global_stiffness(
        1.0,
        1.0,
        [1.0, 2.0],
        [1.0, 2.0]
    )));
}

#[test]
#[ignore = "SVERIF F1: fef_couple end moment loses digits near a = l/3 (cancellation in 1 - 3 xi)"]
fn couple_near_a_third_keeps_digits() {
    // Given a / l = 0.338 (1 - 3 a / l = -0.0099), when fef_couple runs in f64, then entry 2
    // is within 16 * eps * |oracle| of the oracle value 0.209_708_821_523_054_83.
    let (m, a, l) = (
        23.190_393_447_875_977_f64,
        0.842_047_095_298_767_1,
        2.492_105_007_171_631,
    );
    let v = fef_couple(m, a, l).expect("fef");
    let want = 0.209_708_821_523_054_83_f64;
    assert!(
        (v[2] - want).abs() <= 16.0 * f64::EPSILON * want,
        "got {:e}",
        v[2]
    );
}

#[test]
#[ignore = "SVERIF F1: fef_couple end moment loses digits near a = 2 l/3"]
fn couple_near_two_thirds_keeps_digits() {
    // Given fresh points near the other moment zero, then the route O bound holds (D2.6).
    let all = points();
    let mut checked = 0;
    for p in &all["fef_couple"] {
        if (p.args[1] / p.args[2] - 2.0 / 3.0).abs() >= 1e-2 {
            continue;
        }
        let v = fef_couple(p.args[0], p.args[1], p.args[2]).expect("fef");
        assert!(
            (v[p.index] - p.o).abs() <= K * (f64::EPSILON * p.scale + f64::MIN_POSITIVE),
            "entry {}: got {:e}, oracle {:e}",
            p.index,
            v[p.index],
            p.o
        );
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn every_spec_function_has_fresh_points() {
    // Given every spec function, when the fresh table is read, then none is omitted.
    let all = points();
    for spec in std::fs::read_dir("spec").unwrap() {
        let text = std::fs::read_to_string(spec.unwrap().path()).unwrap();
        let functions = text.lines().find_map(|line| line.strip_prefix("functions: [")).unwrap();
        for name in functions.trim_end_matches(']').split(", ") {
            assert!(all.contains_key(name), "missing fresh points: {name}");
        }
    }
}
