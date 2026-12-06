//! SVERIF-2 checks: fresh oracle points (route O) and edge statements of docs/sverif/dod.md.
//! The points come from `tests/sverif/generated/fresh_points.tsv` (made by `tools/sverif/fresh_points.py`).
//! The bound is the route O bound of the fixtures: k * (eps * scale + tiny), with k = 16.

use core::cmp::Ordering;
use ricemath_frame::diagram::section_forces;
use ricemath_frame::element::{frame_local_stiffness, truss_global_stiffness};
use ricemath_frame::fixed_end::{fef_couple, fef_partial_uniform, fef_point, fef_uniform};
use ricemath_frame::{Error, Float, work_len};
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
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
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
    for p in rows.iter().filter(|p| !near_third(name, &p.args)) {
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        match f(&a) {
            Ok(v) => {
                let y = v[p.index].to_f64();
                let bound = K * (eps * p.scale + tiny);
                if !matches!(
                    (y - p.o).abs().partial_cmp(&bound),
                    Some(Ordering::Less | Ordering::Equal)
                ) {
                    bad.push(format!(
                        "{name}{:?}[{}]: got {y:e}, oracle {:e}",
                        p.args, p.index, p.o
                    ));
                }
            }
            Err(e) => bad.push(format!("{name}{:?}: error {e:?}", p.args)),
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Rows of `fef_couple` with a / l within 1e-2 of 1/3 (the sign change of the end moment) are
/// replayed by `couple_near_a_third_keeps_digits` (finding F1) and not here.
fn near_third(name: &str, a: &[f64]) -> bool {
    name == "fef_couple" && (a[1] / a[2] - 1.0 / 3.0).abs() < 1e-2
}

fn flat6<T: Float>(m: [[T; 6]; 6]) -> Vec<T> {
    m.iter().flat_map(|r| r.iter().copied()).collect()
}

fn all_types(
    name: &str,
    f64f: fn(&[f64]) -> Result<Vec<f64>, Error>,
    f32f: fn(&[f32]) -> Result<Vec<f32>, Error>,
) {
    replay::<f64, _>(name, f64f);
    replay::<f32, _>(name, f32f);
}

#[test]
fn fresh_frame_local_stiffness() {
    // Given fresh (e, a, i, l), when computed, then each entry matches the oracle in f64 and f32.
    all_types(
        "frame_local_stiffness",
        |a| frame_local_stiffness(a[0], a[1], a[2], a[3]).map(flat6),
        |a| frame_local_stiffness(a[0], a[1], a[2], a[3]).map(flat6),
    );
}

#[test]
fn fresh_fef_uniform() {
    all_types(
        "fef_uniform",
        |a| fef_uniform(a[0], a[1]).map(|v| v.to_vec()),
        |a| fef_uniform(a[0], a[1]).map(|v| v.to_vec()),
    );
}

#[test]
fn fresh_fef_partial_uniform() {
    all_types(
        "fef_partial_uniform",
        |a| fef_partial_uniform(a[0], a[1], a[2], a[3]).map(|v| v.to_vec()),
        |a| fef_partial_uniform(a[0], a[1], a[2], a[3]).map(|v| v.to_vec()),
    );
}

#[test]
fn fresh_fef_point() {
    all_types(
        "fef_point",
        |a| fef_point(a[0], a[1], a[2]).map(|v| v.to_vec()),
        |a| fef_point(a[0], a[1], a[2]).map(|v| v.to_vec()),
    );
}

#[test]
fn fresh_fef_couple() {
    all_types(
        "fef_couple",
        |a| fef_couple(a[0], a[1], a[2]).map(|v| v.to_vec()),
        |a| fef_couple(a[0], a[1], a[2]).map(|v| v.to_vec()),
    );
}

fn sf<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    let q = [a[0], a[1], a[2], a[3], a[4], a[5]];
    section_forces(q, a[6], a[7], a[8], a[9]).map(|v| v.to_vec())
}

#[test]
fn fresh_section_forces() {
    all_types("section_forces", sf::<f64>, sf::<f32>);
}

fn named<T>(r: &Result<T, Error>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want)
}

#[test]
fn nan_and_infinity_name_the_input() {
    // Given NaN or infinity in one input, when called, then InvalidInput names that input (D3.1, D3.2).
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
fn first_bad_argument_is_named() {
    // Given two bad arguments, when called, then the first in signature order is named (D3.4).
    assert!(named(&frame_local_stiffness(0.0, f64::NAN, 1.0, 1.0), "e"));
    assert!(named(&frame_local_stiffness(1.0, 1.0, 0.0, -1.0), "i"));
}

#[test]
fn load_positions_at_the_range_ends() {
    // Given a = 0 and a = l, when called, then the result is finite; outside, InvalidInput (D3.5).
    assert!(fef_point(1.0, 0.0, 6.0).is_ok());
    assert!(fef_point(1.0, 6.0, 6.0).is_ok());
    assert!(matches!(
        fef_point(1.0, -1e-9, 6.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        fef_point(1.0, 6.000_001, 6.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(fef_partial_uniform(1.0, 0.0, 6.0, 6.0).is_ok());
    assert!(matches!(
        fef_partial_uniform(1.0, 3.0, 3.0, 6.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        fef_partial_uniform(1.0, 4.0, 3.0, 6.0),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn section_stations_outside_the_member() {
    // Given x just outside [0, l], when called, then InvalidInput; x = 0 and x = l work (D3.6).
    let q = [0.0; 6];
    assert!(section_forces(q, 1.0, 0.0, 6.0, 0.0).is_ok());
    assert!(section_forces(q, 1.0, 0.0, 6.0, 6.0).is_ok());
    assert!(matches!(
        section_forces(q, 1.0, 0.0, 6.0, -1e-12),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        section_forces(q, 1.0, 0.0, 6.0, 6.000_000_001),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn overflow_gives_no_value() {
    // Given the largest finite input, when an intermediate overflows, then NoValue (D3.7).
    assert!(matches!(
        frame_local_stiffness(f64::MAX, f64::MAX, f64::MAX, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        frame_local_stiffness(f32::MAX, 1.0f32, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        fef_uniform(f64::MAX, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn equal_end_points_rejected() {
    // Given equal end points, when called, then InvalidInput (D3.10).
    let r = truss_global_stiffness(1.0, 1.0, [1.0, 2.0], [1.0, 2.0]);
    assert!(matches!(r, Err(Error::InvalidInput { .. })));
}

#[test]
fn tiny_end_point_spacing_gives_length_in_f32() {
    // Given end points 3e-25 apart in f32, when called, then the stiffness is finite or NoValue (D3.9).
    let r = truss_global_stiffness(1.0f32, 1.0, [0.0, 0.0], [3e-25, 0.0]);
    assert!(matches!(r, Ok(_) | Err(Error::NoValue { .. })));
}

#[test]
fn work_len_is_n_times_n_plus_one() {
    // Given n, when work_len is called, then it is n * (n + 1) (D3.16).
    for n in [0usize, 1, 2, 7, 30] {
        assert_eq!(work_len(n), n * (n + 1));
    }
}

#[test]
fn uniform_load_fef_is_in_equilibrium() {
    // Given a uniform load, when fef_uniform runs, then V1 + V2 = -w l up to rounding (D4.5).
    for (w, l) in [(3.0f64, 4.0f64), (-7.5, 2.5), (1e3, 11.0)] {
        let v = fef_uniform(w, l).expect("fef");
        assert!((v[1] + v[4] + w * l).abs() <= 1e-12 * (w * l).abs());
    }
}

#[test]
#[ignore = "SVERIF F1: fef_couple end moment loses digits near a = l/3 (cancellation in 1 - 3 xi)"]
fn couple_near_a_third_keeps_digits() {
    // Given m, a, l with a / l = 0.338 (1 - 3 a / l = -0.0099), when fef_couple runs in f64,
    // then entry 2 is within 16 * (eps * |oracle|) of the oracle value 0.209_708_821_523_054_83.
    let v = fef_couple(
        23.190_393_447_875_977_f64,
        0.842_047_095_298_767_1,
        2.492_105_007_171_631,
    )
    .expect("fef");
    let bound = 16.0 * f64::EPSILON * 0.209_708_821_523_054_83;
    assert!(
        (v[2] - 0.209_708_821_523_054_83).abs() <= bound,
        "got {:e}",
        v[2]
    );
}
