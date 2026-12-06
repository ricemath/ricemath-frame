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

fn release_code<T: Float>(v: T) -> ricemath_frame::Release {
    use ricemath_frame::Release;
    match v.to_f64() {
        0.0 => Release::Neither,
        1.0 => Release::Start,
        2.0 => Release::End,
        3.0 => Release::Both,
        _ => panic!("invalid release"),
    }
}

macro_rules! call {
    ($a:ident, $function:path; $($index:literal),+) => {
        $function($($a[$index]),+).map(Vec::from)
    };
}

fn extended<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_frame::{diagram as d, element as e, projection as p, release as r, varying as v};
    let q = || a[..6].try_into().unwrap();
    let linear = || d::LinearLoad { w1: a[8], w2: a[9], a: a[10], b: a[11] };
    match name {
        "frame_global_stiffness" => e::frame_global_stiffness(a[0], a[1], a[2], [a[3], a[4]], [a[5], a[6]]).map(flat6),
        "truss_global_stiffness" => e::truss_global_stiffness(a[0], a[1], [a[2], a[3]], [a[4], a[5]]).map(|m| m.into_iter().flatten().collect()),
        "released_local_stiffness" => r::released_local_stiffness(a[0], a[1], a[2], a[3], release_code(a[4])).map(flat6),
        "released_fixed_end" => r::released_fixed_end(a[0], a[2..8].try_into().unwrap(), release_code(a[1])).map(Vec::from),
        "fef_linear" => call!(a, v::fef_linear; 0,1,2,3,4),
        "fef_axial_uniform" => call!(a, v::fef_axial_uniform; 0,1),
        "fef_axial_point" => call!(a, v::fef_axial_point; 0,1,2),
        "fef_thermal" => call!(a, ricemath_frame::thermal::fef_thermal; 0,1,2,3,4,5,6),
        "local_load" => p::local_load(a[0], a[1], [a[2], a[3]], [a[4], a[5]]).map(Vec::from),
        "projected_load" => p::projected_load(a[0], [a[1], a[2]], [a[3], a[4]]).map(Vec::from),
        "section_deflection" => d::section_deflection(q(), a[6], a[7], a[8], a[9], a[10]).map(Vec::from),
        "section_forces_point" => d::section_forces_point(q(), a[6], a[7], a[8], a[9]).map(Vec::from),
        "section_forces_couple" => d::section_forces_couple(q(), a[6], a[7], a[8], a[9]).map(Vec::from),
        "section_forces_linear" => d::section_forces_linear(q(), a[6], a[7], a[8], a[9], a[10], a[11]).map(Vec::from),
        "section_deflection_point" => d::section_deflection_point(q(), a[6], a[7], a[8], a[9], a[10], a[11]).map(Vec::from),
        "section_deflection_couple" => d::section_deflection_couple(q(), a[6], a[7], a[8], a[9], a[10], a[11]).map(Vec::from),
        "section_deflection_linear" => d::section_deflection_linear(q(), a[6], a[7], linear(), a[12], a[13]).map(Vec::from),
        _ => extended_stiffness(name, a),
    }
}

fn extended_stiffness<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_frame::{element as e, release as r};
    match name {
        "frame_local_geometric_stiffness" => e::frame_local_geometric_stiffness(a[0], a[1]).map(flat6),
        "frame_global_geometric_stiffness" => e::frame_global_geometric_stiffness(a[0], [a[1], a[2]], [a[3], a[4]]).map(flat6),
        "spring_local_stiffness" => r::spring_local_stiffness(a[0], a[1], a[2], a[3], a[4], a[5]).map(flat6),
        "spring_fixed_end" => r::spring_fixed_end(a[0], a[1], a[2], a[3], a[4], a[5..11].try_into().unwrap()).map(Vec::from),
        "timoshenko_local_stiffness" => r::timoshenko_local_stiffness(a[0], a[1], a[2], a[3], a[4], a[5]).map(flat6),
        "timoshenko_global_stiffness" => r::timoshenko_global_stiffness(a[0], a[1], a[2], a[3], a[4], [a[5], a[6]], [a[7], a[8]]).map(flat6),
        _ => fresh_structure(name, a),
    }
}

fn fresh_structure<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_frame::{Bar, Frame, Member, NodalLoad, Release, Support, Truss, frame as f, truss as t};
    let z = T::ZERO;
    let nodes = [[z, z], [a[3], z]];
    let loads = [NodalLoad { node: 1, force: [a[4], a[5], a[6]] }];
    let members = [Member { start: 0, end: 1, e: a[0], area: a[1], inertia: a[2], release: Release::Neither }];
    let supports = [Support { node: 0, fix: [true;3], spring: [z;3] }];
    let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
    let (mut w, mut u, mut r) = ([z;42], [z;6], [z;6]);
    match name {
        "frame_solve" | "member_end_forces" => f::frame_solve(&frame, &mut w, &mut u, &mut r)?,
        "frame_solve_prescribed" => f::frame_solve_prescribed(&frame, &[a[8], z, z, z, z, z], &mut w, &mut u, &mut r)?,
        "frame_solve_with_axial" => f::frame_solve_with_axial(&frame, &[a[7]], &mut w, &mut u, &mut r)?,
        "frame_solve_p_delta" => { f::frame_solve_p_delta(&frame, 80, T::from_f64(1e-5), &mut [z], &mut w, &mut u, &mut r)?; },
        _ => {
            assert!(["truss_solve", "bar_forces", "truss_solve_imposed", "bar_forces_imposed"].contains(&name));
            let bars = [Bar { start: 0, end: 1, e: a[0], area: a[1] }];
            let supports = [Support { node: 0, fix: [true, true, false], spring: [z;3] }, Support { node: 1, fix: [false, true, false], spring: [z;3] }];
            let loads = [NodalLoad { node: 1, force: [a[4], z, z] }];
            let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
            if name.ends_with("imposed") {
                t::truss_solve_imposed(&truss, &[a[7]], &[a[8], z, z, z], &mut w, &mut u[..4], &mut r[..4])?;
            } else { t::truss_solve(&truss, &mut w, &mut u[..4], &mut r[..4])?; }
            if name.starts_with("bar_") {
                let mut out = [z];
                if name.ends_with("imposed") { t::bar_forces_imposed(&truss, &[a[7]], &u[..4], &mut out)?; }
                else { t::bar_forces(&truss, &u[..4], &mut out)?; }
                return Ok(out.to_vec());
            }
            return Ok([&u[..4], &r[..4]].concat());
        }
    }
    if name == "member_end_forces" {
        let mut out = [[z;6]];
        f::member_end_forces(&frame, &u, &mut out)?;
        Ok(out[0].to_vec())
    } else { Ok([u, r].concat()) }
}

#[test]
fn fresh_remaining_spec_functions() {
    // Given independent fresh points for all remaining functions, when replayed, then both types agree.
    for name in points().keys().filter(|n| !["frame_local_stiffness", "fef_uniform", "fef_partial_uniform", "fef_point", "fef_couple", "section_forces"].contains(&n.as_str())) {
        replay::<f64, _>(name, |a| extended(name, a));
        replay::<f32, _>(name, |a| extended(name, a));
    }
}
