//! SVERIF checks: independent fresh decimal references, input edges and mechanics properties.

mod outside_program;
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
    let mut checked = 0;
    for p in rows {
        checked += 1;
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
    assert!(checked > 0, "{name}: no active rows");
    assert!(bad.is_empty(), "{} failed:\n{}", bad.len(), bad.join("\n"));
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
            (v[p.index] - p.o).abs() <= K * (f64::EPSILON * p.o.abs() + f64::MIN_POSITIVE),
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
        let functions = text
            .lines()
            .find_map(|line| line.strip_prefix("functions: ["))
            .unwrap();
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
    let linear = || d::LinearLoad {
        w1: a[8],
        w2: a[9],
        a: a[10],
        b: a[11],
    };
    match name {
        "frame_global_stiffness" => {
            e::frame_global_stiffness(a[0], a[1], a[2], [a[3], a[4]], [a[5], a[6]]).map(flat6)
        }
        "truss_global_stiffness" => truss_global_stiffness(a[0], a[1], [a[2], a[3]], [a[4], a[5]])
            .map(|m| m.into_iter().flatten().collect()),
        "released_local_stiffness" => {
            r::released_local_stiffness(a[0], a[1], a[2], a[3], release_code(a[4])).map(flat6)
        }
        "released_fixed_end" => {
            r::released_fixed_end(a[0], a[2..8].try_into().unwrap(), release_code(a[1]))
                .map(Vec::from)
        }
        "fef_linear" => call!(a, v::fef_linear; 0,1,2,3,4),
        "fef_axial_uniform" => call!(a, v::fef_axial_uniform; 0,1),
        "fef_axial_point" => call!(a, v::fef_axial_point; 0,1,2),
        "fef_thermal" => call!(a, ricemath_frame::thermal::fef_thermal; 0,1,2,3,4,5,6),
        "local_load" => p::local_load(a[0], a[1], [a[2], a[3]], [a[4], a[5]]).map(Vec::from),
        "projected_load" => p::projected_load(a[0], [a[1], a[2]], [a[3], a[4]]).map(Vec::from),
        "section_deflection" => {
            d::section_deflection(q(), a[6], a[7], a[8], a[9], a[10]).map(Vec::from)
        }
        "section_forces_point" => {
            d::section_forces_point(q(), a[6], a[7], a[8], a[9]).map(Vec::from)
        }
        "section_forces_couple" => {
            d::section_forces_couple(q(), a[6], a[7], a[8], a[9]).map(Vec::from)
        }
        "section_forces_linear" => {
            d::section_forces_linear(q(), a[6], a[7], a[8], a[9], a[10], a[11]).map(Vec::from)
        }
        "section_deflection_point" => {
            d::section_deflection_point(q(), a[6], a[7], a[8], a[9], a[10], a[11]).map(Vec::from)
        }
        "section_deflection_couple" => {
            d::section_deflection_couple(q(), a[6], a[7], a[8], a[9], a[10], a[11]).map(Vec::from)
        }
        "section_deflection_linear" => {
            d::section_deflection_linear(q(), a[6], a[7], linear(), a[12], a[13]).map(Vec::from)
        }
        _ => extended_stiffness(name, a),
    }
}

fn extended_stiffness<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_frame::{element as e, release as r};
    match name {
        "frame_local_geometric_stiffness" => {
            e::frame_local_geometric_stiffness(a[0], a[1]).map(flat6)
        }
        "frame_global_geometric_stiffness" => {
            e::frame_global_geometric_stiffness(a[0], [a[1], a[2]], [a[3], a[4]]).map(flat6)
        }
        "spring_local_stiffness" => {
            r::spring_local_stiffness(a[0], a[1], a[2], a[3], a[4], a[5]).map(flat6)
        }
        "spring_fixed_end" => {
            r::spring_fixed_end(a[0], a[1], a[2], a[3], a[4], a[5..11].try_into().unwrap())
                .map(Vec::from)
        }
        "timoshenko_local_stiffness" => {
            r::timoshenko_local_stiffness(a[0], a[1], a[2], a[3], a[4], a[5]).map(flat6)
        }
        "timoshenko_global_stiffness" => {
            r::timoshenko_global_stiffness(a[0], a[1], a[2], a[3], a[4], [a[5], a[6]], [a[7], a[8]])
                .map(flat6)
        }
        _ => fresh_structure(name, a),
    }
}

fn fresh_structure<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame as f};
    let z = T::ZERO;
    let nodes = [[z, z], [a[3], z]];
    let loads = [NodalLoad {
        node: 1,
        force: [a[4], a[5], a[6]],
    }];
    let members = [Member {
        start: 0,
        end: 1,
        e: a[0],
        area: a[1],
        inertia: a[2],
        release: Release::Neither,
    }];
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [z; 3],
    }];
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: if name == "frame_mechanism" {
            &[]
        } else {
            &supports
        },
        loads: &loads,
        member_loads: &[],
    };
    let (mut w, mut u, mut r) = ([z; 42], [z; 6], [z; 6]);
    match name {
        "frame_solve" | "member_end_forces" | "frame_mechanism" => {
            f::frame_solve(&frame, &mut w, &mut u, &mut r)?;
        }
        "frame_solve_prescribed" => {
            f::frame_solve_prescribed(&frame, &[a[8], z, z, z, z, z], &mut w, &mut u, &mut r)?;
        }
        "frame_solve_with_axial" => {
            f::frame_solve_with_axial(&frame, &[a[7]], &mut w, &mut u, &mut r)?;
        }
        "frame_solve_p_delta" => {
            f::frame_solve_p_delta(
                &frame,
                80,
                T::from_f64(1e-5),
                &mut [z],
                &mut w,
                &mut u,
                &mut r,
            )?;
        }
        _ => return fresh_truss(name, a),
    }
    if name == "member_end_forces" {
        let mut out = [[z; 6]];
        f::member_end_forces(&frame, &u, &mut out)?;
        Ok(out[0].to_vec())
    } else {
        Ok([u, r].concat())
    }
}

fn fresh_truss<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_frame::{Bar, NodalLoad, Support, Truss, truss as t};
    let z = T::ZERO;
    let nodes = [[z, z], [a[3], z]];
    let (mut w, mut u, mut r) = ([z; 20], [z; 4], [z; 4]);
    assert!(
        [
            "truss_solve",
            "bar_forces",
            "truss_solve_imposed",
            "bar_forces_imposed"
        ]
        .contains(&name)
    );
    let bars = [Bar {
        start: 0,
        end: 1,
        e: a[0],
        area: a[1],
    }];
    let supports = [
        Support {
            node: 0,
            fix: [true, true, false],
            spring: [z; 3],
        },
        Support {
            node: 1,
            fix: [false, true, false],
            spring: [z; 3],
        },
    ];
    let loads = [NodalLoad {
        node: 1,
        force: [a[4], z, z],
    }];
    let truss = Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &supports,
        loads: &loads,
    };
    if name.ends_with("imposed") {
        t::truss_solve_imposed(
            &truss,
            &[a[7]],
            &[a[8], z, z, z],
            &mut w,
            &mut u[..4],
            &mut r[..4],
        )?;
    } else {
        t::truss_solve(&truss, &mut w, &mut u[..4], &mut r[..4])?;
    }
    if name.starts_with("bar_") {
        let mut out = [z];
        if name.ends_with("imposed") {
            t::bar_forces_imposed(&truss, &[a[7]], &u[..4], &mut out)?;
        } else {
            t::bar_forces(&truss, &u[..4], &mut out)?;
        }
        return Ok(out.to_vec());
    }
    Ok([&u[..4], &r[..4]].concat())
}

#[test]
fn fresh_remaining_spec_functions() {
    // Given independent fresh points for all remaining functions, when replayed, then both types agree.
    for name in points().keys().filter(|n| {
        ![
            "frame_local_stiffness",
            "fef_uniform",
            "fef_partial_uniform",
            "fef_point",
            "fef_couple",
            "section_forces",
            "ldlt_spd",
        ]
        .contains(&n.as_str())
    }) {
        replay::<f64, _>(name, |a| extended(name, a));
        replay::<f32, _>(name, |a| extended(name, a));
    }
}

fn small_frame(release: ricemath_frame::Release) -> ricemath_frame::Member<f64> {
    ricemath_frame::Member {
        start: 0,
        end: 1,
        e: 128.0,
        area: 2.0,
        inertia: 0.5,
        release,
    }
}

#[test]
fn solver_work_lengths_and_iteration_edges() {
    // Given valid models and work one entry short, when each solver runs, then it names work.
    use ricemath_frame::{Frame, NodalLoad, Release, Support, frame as f};
    let nodes = [[0.0, 0.0], [4.0, 0.0]];
    let members = [small_frame(Release::Neither)];
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let loads = [NodalLoad {
        node: 1,
        force: [-1.0, -2.0, 0.0],
    }];
    let model = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (mut w, mut u, mut r) = ([0.0; 42], [0.0; 6], [0.0; 6]);
    for len in [0, 41, 42] {
        for mode in 0..4 {
            let result = match mode {
                0 => f::frame_solve(&model, &mut w[..len], &mut u, &mut r),
                1 => f::frame_solve_prescribed(&model, &[0.0; 6], &mut w[..len], &mut u, &mut r),
                2 => f::frame_solve_with_axial(&model, &[0.0], &mut w[..len], &mut u, &mut r),
                _ => f::frame_solve_p_delta(
                    &model,
                    80,
                    1e-9,
                    &mut [0.0],
                    &mut w[..len],
                    &mut u,
                    &mut r,
                )
                .map(|_| ()),
            };
            assert!(
                if len == ricemath_frame::work_len(6) {
                    result.is_ok()
                } else {
                    named(&result, "work")
                },
                "mode={mode}, len={len}: {result:?}"
            );
        }
    }
    // Given invalid iteration controls, when P-Delta runs, then it rejects the named argument.
    assert!(named(
        &f::frame_solve_p_delta(&model, 0, 1e-9, &mut [0.0], &mut w, &mut u, &mut r),
        "max_iter"
    ));
    for tol in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(named(
            &f::frame_solve_p_delta(&model, 80, tol, &mut [0.0], &mut w, &mut u, &mut r),
            "tol"
        ));
    }
    assert!(no_value(&f::frame_solve_p_delta(
        &model,
        1,
        1e-15,
        &mut [0.0],
        &mut w,
        &mut u,
        &mut r
    )));
    assert!(matches!(
        f::frame_solve_with_axial(&model, &[-100.0], &mut w, &mut u, &mut r),
        Err(Error::Unstable { .. })
    ));
}

#[test]
fn truss_work_boundaries() {
    // Given short or exact truss workspace, when solving, then only the exact length succeeds.
    use ricemath_frame::{Bar, NodalLoad, Support, Truss, truss as t};
    let nodes = [[0.0, 0.0], [4.0, 0.0]];
    let supports = [Support {
        node: 0,
        fix: [true, true, false],
        spring: [0.0; 3],
    }];
    let (mut w, mut u, mut r) = ([0.0; 20], [0.0; 4], [0.0; 4]);
    let bars = [Bar {
        start: 0,
        end: 1,
        e: 128.0,
        area: 2.0,
    }];
    let supports = [
        supports[0],
        Support {
            node: 1,
            fix: [false, true, false],
            spring: [0.0; 3],
        },
    ];
    let supports = [
        Support {
            fix: [true, true, false],
            ..supports[0]
        },
        supports[1],
    ];
    let loads = [NodalLoad {
        node: 1,
        force: [1.0, 0.0, 0.0],
    }];
    let truss = Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &supports,
        loads: &loads,
    };
    for len in [0, 19, 20] {
        for imposed in [false, true] {
            let result = if imposed {
                t::truss_solve_imposed(
                    &truss,
                    &[0.0],
                    &[0.0; 4],
                    &mut w[..len],
                    &mut u[..4],
                    &mut r[..4],
                )
            } else {
                t::truss_solve(&truss, &mut w[..len], &mut u[..4], &mut r[..4])
            };
            assert!(if len == ricemath_frame::work_len(4) {
                result.is_ok()
            } else {
                named(&result, "work")
            });
        }
    }
}

#[test]
fn free_prescriptions_and_loaded_double_release() {
    // Given a free or spring-only dof, when prescribed nonzero, then InvalidInput names prescribed.
    use ricemath_frame::{Frame, MemberLoad, Release, Support, frame as f};
    let nodes = [[0.0, 0.0], [4.0, 0.0]];
    let members = [small_frame(Release::Neither)];
    for spring in [0.0, 2.0] {
        let supports = [
            Support {
                node: 0,
                fix: [true; 3],
                spring: [0.0; 3],
            },
            Support {
                node: 1,
                fix: [false; 3],
                spring: [0.0, spring, 0.0],
            },
        ];
        let model = Frame {
            nodes: &nodes,
            members: &members,
            supports: &supports,
            loads: &[],
            member_loads: &[],
        };
        assert!(named(
            &f::frame_solve_prescribed(
                &model,
                &[0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
                &mut [0.0; 42],
                &mut [0.0; 6],
                &mut [0.0; 6]
            ),
            "prescribed"
        ));
    }
    // Given a loaded member with Both releases, when forces are recovered, then both moments vanish.
    let members = [small_frame(Release::Both)];
    let supports = [
        Support {
            node: 0,
            fix: [true; 3],
            spring: [0.0; 3],
        },
        Support {
            node: 1,
            fix: [true; 3],
            spring: [0.0; 3],
        },
    ];
    let loads = [MemberLoad {
        member: 0,
        fef: fef_uniform(-3.0, 4.0).unwrap(),
    }];
    let model = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &[],
        member_loads: &loads,
    };
    let (mut w, mut u, mut r, mut out) = ([0.0; 42], [0.0; 6], [0.0; 6], [[0.0; 6]]);
    f::frame_solve(&model, &mut w, &mut u, &mut r).unwrap();
    f::member_end_forces(&model, &u, &mut out).unwrap();
    assert_eq!(out[0][2].to_bits(), 0.0_f64.to_bits());
    assert_eq!(out[0][5].to_bits(), 0.0_f64.to_bits());
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a:e} != {b:e}");
}

#[test]
fn stiffness_rigid_modes_energy_and_load_properties() {
    // Given fresh elastic matrices, when tested, then symmetry, three rigid modes and nonnegative energy hold.
    for j in 1..20 {
        let l = f64::from(j) / 4.0 + 1.0;
        let k = frame_local_stiffness(128.0, 2.0, 0.5, l).unwrap();
        for i in 0..6 {
            for c in 0..6 {
                assert_eq!(k[i][c].to_bits(), k[c][i].to_bits());
            }
        }
        for v in [
            [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0, 0.0, l, 1.0],
        ] {
            for row in k {
                close(row.iter().zip(v).map(|(a, b)| a * b).sum(), 0.0);
            }
        }
        let v = [1.0, -2.0, 3.0, 2.0, -1.0, 0.5];
        let energy: f64 = (0..6)
            .flat_map(|i| (0..6).map(move |c| v[i] * k[i][c] * v[c]))
            .sum();
        assert!(energy > 0.0);
        // Given a split distributed load, when summed, then total force and moment equal the whole.
        let a = fef_partial_uniform(-3.0, 0.0, l / 4.0, l).unwrap();
        let b = fef_partial_uniform(-3.0, l / 4.0, l, l).unwrap();
        let full = fef_uniform(-3.0, l).unwrap();
        for i in 0..6 {
            close(a[i] + b[i], full[i]);
        }
        close(full[1] + full[4], 3.0 * l);
        close(full[2] + full[5] + l * full[4], 3.0 * l * l / 2.0);
        // Given geometric and shear matrices, when scaled, then their invariants and limits hold.
        let kg = ricemath_frame::element::frame_local_geometric_stiffness(3.0, l).unwrap();
        let twice = ricemath_frame::element::frame_local_geometric_stiffness(6.0, l).unwrap();
        let shear =
            ricemath_frame::release::timoshenko_local_stiffness(128.0, 1e20, 2.0, 1.0, 0.5, l)
                .unwrap();
        for i in 0..6 {
            for c in 0..6 {
                close(kg[i][c], kg[c][i]);
                close(twice[i][c], 2.0 * kg[i][c]);
                close(shear[i][c], k[i][c]);
            }
        }
    }
}

#[test]
fn solver_superposition_scaling_equilibrium_and_repeatability() {
    // Given fresh cantilevers, when loads or E change, then linearity, equilibrium and monotonicity hold.
    let mut previous = f64::INFINITY;
    for j in 1..20 {
        let a = [
            128.0,
            2.0,
            f64::from(j) / 4.0,
            4.0,
            3.0,
            -2.0,
            1.0,
            0.0,
            0.0,
        ];
        let out = fresh_structure("frame_solve", &a).unwrap();
        let repeat = fresh_structure("frame_solve", &a).unwrap();
        assert_eq!(
            out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            repeat.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        assert!(out[4].abs() < previous);
        previous = out[4].abs();
        let mut doubled = a;
        doubled[4..7].iter_mut().for_each(|v| *v *= 2.0);
        let sum = fresh_structure("frame_solve", &doubled).unwrap();
        let mut stiffer = a;
        stiffer[0] *= 2.0;
        let scaled = fresh_structure("frame_solve", &stiffer).unwrap();
        for i in 0..12 {
            close(sum[i], 2.0 * out[i]);
            close(scaled[i], if i < 6 { out[i] / 2.0 } else { out[i] });
        }
        close(out[6] + a[4], 0.0);
        close(out[7] + a[5], 0.0);
        close(out[8] + a[6] + 4.0 * a[5], 0.0);
        let q = fresh_structure("member_end_forces", &a).unwrap();
        close(q[0] + q[3], 0.0);
        close(q[1] + q[4], 0.0);
        close(q[2] + q[5] + 4.0 * q[4], 0.0);
        let prescribed = fresh_structure("frame_solve_prescribed", &a).unwrap();
        assert_eq!(
            out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            prescribed.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        let mut tension = a;
        tension[7] = 1.0;
        let mut compression = a;
        compression[7] = -1.0;
        assert!(
            fresh_structure("frame_solve_with_axial", &tension).unwrap()[4].abs() < out[4].abs()
        );
        assert!(
            fresh_structure("frame_solve_with_axial", &compression).unwrap()[4].abs()
                > out[4].abs()
        );
    }
}

#[test]
fn section_derivatives_jumps_and_end_values() {
    // Given a point load, when crossing it, then shear jumps by p and moment stays continuous.
    use ricemath_frame::diagram::{section_deflection, section_forces_point};
    let q = [0.0, 2.0, 3.0, 0.0, 0.0, 0.0];
    let (p, a, l, h) = (-3.0, 1.5, 4.0, 1e-5);
    let left = section_forces_point(q, p, a, l, a).unwrap();
    let right = section_forces_point(q, p, a, l, a + h).unwrap();
    close(right[1] - left[1], p);
    close(right[2] - left[2], h * right[1]);
    for x in [0.5, 2.5, 3.0] {
        let before = section_forces(q, -3.0, 0.0, l, x - h).unwrap();
        let after = section_forces(q, -3.0, 0.0, l, x + h).unwrap();
        let here = section_forces(q, -3.0, 0.0, l, x).unwrap();
        close((after[2] - before[2]) / (2.0 * h), here[1]);
        close((after[1] - before[1]) / (2.0 * h), -3.0);
    }
    let d = [0.125, -0.25, 0.5, 1.0, 2.0, -1.0];
    for (x, start) in [(0.0, 0), (l, 3)] {
        let value = section_deflection(d, 128.0, 0.5, -3.0, l, x).unwrap();
        close(value[0], d[start]);
        close(value[1], d[start + 1]);
    }
}

fn geometry_solution(nodes: [[f64; 2]; 2], force: [f64; 3], reverse: bool) -> (Vec<f64>, [f64; 6]) {
    use ricemath_frame::{Frame, NodalLoad, Release, Support, frame as f};
    let mut member = small_frame(Release::Neither);
    if reverse {
        member.start = 1;
        member.end = 0;
    }
    let members = [member];
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let loads = [NodalLoad { node: 1, force }];
    let model = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (mut w, mut u, mut r, mut q) = ([0.0; 42], [0.0; 6], [0.0; 6], [[0.0; 6]]);
    f::frame_solve(&model, &mut w, &mut u, &mut r).unwrap();
    f::member_end_forces(&model, &u, &mut q).unwrap();
    ([u, r].concat(), q[0])
}

#[test]
fn mirror_rotation_reversal_and_independent_superposition() {
    // Given a cantilever, when mirrored, rotated, translated or reversed, then transformed results agree.
    let (base, q) = geometry_solution([[0.0, 0.0], [3.0, 4.0]], [3.0, -2.0, 1.0], false);
    let (mirrored, _) = geometry_solution([[0.0, 0.0], [3.0, -4.0]], [3.0, 2.0, -1.0], false);
    let (rotated, qr) = geometry_solution([[0.0, 0.0], [-4.0, 3.0]], [2.0, 3.0, 1.0], false);
    let (shifted, _) = geometry_solution(
        [[1e8, 1e8], [1e8 + 3.0, 1e8 + 4.0]],
        [3.0, -2.0, 1.0],
        false,
    );
    let (_, reversed) = geometry_solution([[0.0, 0.0], [3.0, 4.0]], [3.0, -2.0, 1.0], true);
    let (a, _) = geometry_solution([[0.0, 0.0], [3.0, 4.0]], [3.0, 0.0, 0.0], false);
    let (b, _) = geometry_solution([[0.0, 0.0], [3.0, 4.0]], [0.0, -2.0, 1.0], false);
    for i in 0..12 {
        close(mirrored[i], base[i] * if i % 3 == 0 { 1.0 } else { -1.0 });
        close(shifted[i], base[i]);
        close(a[i] + b[i], base[i]);
    }
    for i in [0, 3, 6, 9] {
        close(rotated[i], -base[i + 1]);
        close(rotated[i + 1], base[i]);
        close(rotated[i + 2], base[i + 2]);
    }
    for i in 0..6 {
        close(qr[i], q[i]);
        close(
            reversed[i],
            q[(i + 3) % 6] * if i % 3 == 2 { 1.0 } else { -1.0 },
        );
    }
}

#[test]
fn section_curvature_and_end_force_signs() {
    // Given fixed-end uniform loading, when differentiated, then EI v'' equals M and end signs agree.
    let (e, inertia, w, l, x, h) = (128.0, 0.5, -3.0, 4.0, 1.25, 1e-3);
    let q = fef_uniform(w, l).unwrap();
    let start = section_forces(q, w, 0.0, l, 0.0).unwrap();
    let end = section_forces(q, w, 0.0, l, l).unwrap();
    close(start[0], -q[0]);
    close(start[1], q[1]);
    close(start[2], -q[2]);
    close(end[0], q[3]);
    close(end[1], -q[4]);
    close(end[2], q[5]);
    let y =
        |x| ricemath_frame::diagram::section_deflection([0.0; 6], e, inertia, w, l, x).unwrap()[1];
    let curvature = (y(x + h) - 2.0 * y(x) + y(x - h)) / (h * h);
    let moment = section_forces(q, w, 0.0, l, x).unwrap()[2];
    assert!((e * inertia * curvature - moment).abs() < 1e-6);
}

#[test]
fn free_thermal_expansion_rigid_settlement_and_shear_flexibility() {
    // Given free thermal expansion or a rigid prescribed move, when recovered, then member forces vanish.
    use ricemath_frame::{Frame, MemberLoad, Release, Support, frame as f};
    let members = [small_frame(Release::Neither)];
    let nodes = [[0.0, 0.0], [4.0, 0.0]];
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let ml = [MemberLoad {
        member: 0,
        fef: ricemath_frame::thermal::fef_thermal(128.0, 2.0, 0.5, 0.001, 2.0, 0.0, 1.0).unwrap(),
    }];
    let model = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &[],
        member_loads: &ml,
    };
    let (mut w, mut u, mut r, mut q) = ([0.0; 42], [0.0; 6], [0.0; 6], [[0.0; 6]]);
    f::frame_solve(&model, &mut w, &mut u, &mut r).unwrap();
    f::member_end_forces(&model, &u, &mut q).unwrap();
    close(u[3], 0.008);
    for value in q[0] {
        close(value, 0.0);
    }
    let model = Frame {
        member_loads: &[],
        ..model
    };
    f::frame_solve_prescribed(
        &model,
        &[0.125, -0.25, 0.0, 0.0, 0.0, 0.0],
        &mut w,
        &mut u,
        &mut r,
    )
    .unwrap();
    f::member_end_forces(&model, &u, &mut q).unwrap();
    for value in q[0] {
        close(value, 0.0);
    }
    let args = [128.0, 2.0, 0.5, 4.0, 0.0, 0.0, 0.0, 0.001, 0.125];
    for value in fresh_structure("bar_forces_imposed", &args).unwrap() {
        close(value, 0.0);
    }
    // Given shear flexibility, when the tip block is inverted, then its compliance exceeds EB.
    let k = ricemath_frame::release::timoshenko_local_stiffness(128.0, 64.0, 2.0, 1.0, 0.5, 4.0)
        .unwrap();
    let compliance = k[5][5] / (k[4][4] * k[5][5] - k[4][5] * k[5][4]);
    close(
        compliance,
        4.0_f64.powi(3) / (3.0 * 128.0 * 0.5) + 4.0 / 64.0,
    );
    assert!(compliance > 4.0_f64.powi(3) / (3.0 * 128.0 * 0.5));
}

#[test]
fn fresh_inputs_are_exact_in_both_types_and_not_legacy_fixtures() {
    // Given fresh inputs, when compared with both legacy fixture sets, then they are new and exact.
    let all = points();
    for rows in all.values() {
        for p in rows {
            for &v in &p.args {
                assert_eq!(<f32 as Float>::from_f64(v).to_f64().to_bits(), v.to_bits());
            }
        }
    }
    for text in [
        include_str!("fixtures/values.tsv"),
        include_str!("fixtures/values_f32.tsv"),
    ] {
        for line in text
            .lines()
            .filter(|line| !line.starts_with('#') && !line.starts_with("function\t"))
        {
            let mut fields = line.split('\t');
            let name = fields.next().unwrap();
            let args: Vec<f64> = fields
                .next()
                .unwrap()
                .split(',')
                .skip(1)
                .map(|s| s.parse().unwrap())
                .collect();
            if let Some(rows) = all.get(name) {
                assert!(
                    !rows.iter().any(|p| p.args == args),
                    "fixture reused: {name}{args:?}"
                );
            }
        }
    }
}

fn solve_spd<T: Float>(args: &[f64]) -> Vec<T> {
    // Solve one fresh SPD system with the crate LDLT solver in type T.
    let mut n = 1;
    while n * n + n < args.len() {
        n += 1;
    }
    assert_eq!(n * n + n, args.len());
    let mut a: Vec<T> = args[..n * n].iter().map(|&v| T::from_f64(v)).collect();
    let mut b: Vec<T> = args[n * n..].iter().map(|&v| T::from_f64(v)).collect();
    ricemath_frame::linalg::ldlt_solve(&mut a, &mut b).expect("SPD system solves");
    b
}

fn spd_sweep<T: Float>() {
    // Given fresh SPD matrices, when LDLT runs, then the residual is within n * eps * |A| * |x|.
    let all = points();
    let rows = all.get("ldlt_spd").expect("ldlt_spd points");
    let eps = T::EPSILON.to_f64();
    let mut done = 0;
    for p in rows.iter().filter(|p| p.index == 0) {
        let x = solve_spd::<T>(&p.args);
        let again = solve_spd::<T>(&p.args);
        // D4.20: repeated calls give equal bits.
        assert!(
            x.iter()
                .zip(&again)
                .all(|(u, v)| u.to_f64().to_bits() == v.to_f64().to_bits())
        );
        let n = x.len();
        for i in 0..n {
            let mut r = -p.args[n * n + i];
            let mut mag = p.args[n * n + i].abs();
            for (c, xc) in x.iter().enumerate() {
                let term = p.args[i * n + c] * xc.to_f64();
                r += term;
                mag += term.abs();
            }
            assert!(
                r.abs() <= 64.0 * f64::from(u32::try_from(n).expect("small n")) * eps * mag,
                "row {i}: residual {r:e}"
            );
        }
        done += 1;
    }
    assert!(done >= 20);
}

#[test]
fn ldlt_residual_sweep_on_fresh_spd_matrices() {
    spd_sweep::<f64>();
    spd_sweep::<f32>();
}

fn rank(mut m: Vec<Vec<f64>>) -> usize {
    // Gaussian elimination with complete pivoting and a relative tolerance.
    let n = m.len();
    let big = m.iter().flatten().fold(0.0_f64, |s, v| s.max(v.abs()));
    let mut r = 0;
    while r < n {
        let (mut pi, mut pj, mut best) = (r, r, 0.0_f64);
        for (i, row) in m.iter().enumerate().skip(r) {
            for (j, v) in row.iter().enumerate().skip(r) {
                if v.abs() > best {
                    (pi, pj, best) = (i, j, v.abs());
                }
            }
        }
        if best <= 1e-10 * big {
            break;
        }
        m.swap(r, pi);
        for row in &mut m {
            row.swap(r, pj);
        }
        let pivot_row = m[r].clone();
        for row in m.iter_mut().skip(r + 1) {
            let f = row[r] / pivot_row[r];
            for (x, v) in row.iter_mut().zip(&pivot_row).skip(r) {
                *x -= f * v;
            }
        }
        r += 1;
    }
    r
}

#[test]
fn member_stiffness_rank_is_size_minus_three() {
    // Given the stiffness matrix at 19 lengths, when its rank is computed, then it is 6 - 3.
    for j in 1..20 {
        let l = f64::from(j) / 4.0 + 1.0;
        let k = frame_local_stiffness(128.0, 2.0, 0.5, l).unwrap();
        let m: Vec<Vec<f64>> = k.iter().map(|r| r.to_vec()).collect();
        assert_eq!(rank(m), 3, "length {l}");
    }
}

// ---- Cross-run: the std build against the no_std build, and the Rust crate against the bindings.

fn eval_any<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    // One dispatcher for every function of the fresh table.
    match name {
        "frame_local_stiffness" => frame_local_stiffness(a[0], a[1], a[2], a[3]).map(flat6),
        "fef_uniform" => fef_uniform(a[0], a[1]).map(Vec::from),
        "fef_partial_uniform" => fef_partial_uniform(a[0], a[1], a[2], a[3]).map(Vec::from),
        "fef_point" => fef_point(a[0], a[1], a[2]).map(Vec::from),
        "fef_couple" => fef_couple(a[0], a[1], a[2]).map(Vec::from),
        "section_forces" => {
            section_forces([a[0], a[1], a[2], a[3], a[4], a[5]], a[6], a[7], a[8], a[9])
                .map(Vec::from)
        }
        "ldlt_spd" => {
            let args: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
            Ok(solve_spd::<T>(&args))
        }
        _ => extended(name, a),
    }
}

/// The first 10 distinct fresh calls of each function (rows of index 0).
fn ten_points() -> Vec<(String, Vec<f64>)> {
    let mut out = Vec::new();
    for (name, rows) in points() {
        let mut seen: Vec<Vec<u64>> = Vec::new();
        for p in rows.iter().filter(|p| p.index == 0) {
            let key: Vec<u64> = p.args.iter().map(|v| v.to_bits()).collect();
            if !seen.contains(&key) && seen.len() < 10 {
                seen.push(key);
                out.push((name.clone(), p.args.clone()));
            }
        }
    }
    out
}

fn variant(e: &Error) -> usize {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::Unstable { .. } => 2,
        Error::NoValue { .. } => 3,
        _ => 0,
    }
}

fn digest() -> String {
    // FNV-1a over the bits of every result of both types, and over the error variants.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |x: u64| {
        for byte in x.to_le_bytes() {
            h = (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    let mut calls = 0_u64;
    for (name, args) in ten_points() {
        let a32: Vec<f32> = args.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
        match eval_any::<f64>(&name, &args) {
            Ok(v) => v.iter().for_each(|x| put(x.to_bits())),
            Err(e) => put(variant(&e) as u64),
        }
        match eval_any::<f32>(&name, &a32) {
            Ok(v) => v.iter().for_each(|x| put(u64::from(x.to_bits()))),
            Err(e) => put(variant(&e) as u64),
        }
        calls += 1;
    }
    format!("{h:016x} {calls}")
}

#[test]
fn digest_dump() {
    // The inner run of the cross-build comparison: prints the digest of this build.
    println!("SVERIF-DIGEST {}", digest());
}

#[test]
#[cfg(feature = "std")]
fn std_and_no_std_builds_give_equal_bits_on_fresh_points() {
    // D4.20: Given the std and the no_std build, when the same fresh points run, then the bits are equal.
    let here = digest();
    let output = std::process::Command::new("cargo")
        .args([
            "test",
            "--offline",
            "--locked",
            "--no-default-features",
            "--test",
            "sverif",
            "digest_dump",
            "--",
            "--exact",
            "--nocapture",
        ])
        .env("CARGO_TARGET_DIR", "target/sverif-no-std")
        .output()
        .expect("cargo runs");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "no_std run failed: {text}");
    let there = text
        .lines()
        .find_map(|l| l.strip_prefix("SVERIF-DIGEST "))
        .expect("digest line");
    assert_eq!(here, there, "std and no_std bits differ");
}

const PY: &str = "
import struct, sys
sys.path.insert(0, 'python')
import pyrmathframe as rf
def bits(x): return str(struct.unpack('<Q', struct.pack('<d', float(x)))[0])
def flat(r):
    for x in r:
        if hasattr(x, '__iter__'):
            yield from flat(x)
        else:
            yield x
for line in sys.stdin:
    name, args = line.rstrip('\\n').split('\\t')
    a = [struct.unpack('<d', struct.pack('<Q', int(x)))[0] for x in args.split(',')]
    try:
        print('ok\\t' + ','.join(bits(x) for x in flat(getattr(rf, name)(*a))))
    except Exception as e:
        print('err\\t' + type(e).__name__)
";

const BOUND: [&str; 5] = [
    "frame_local_stiffness",
    "fef_uniform",
    "fef_partial_uniform",
    "fef_point",
    "fef_couple",
];

/// Run the Python binding on the calls; None (SKIPPED) when it cannot run.
fn python_run(calls: &[(String, Vec<f64>)]) -> Option<Vec<String>> {
    use std::io::Write;
    if !std::path::Path::new("target/release/libricemath_frame_capi.so").is_file()
        && std::env::var_os("RICEMATH_FRAME_LIB").is_none()
    {
        eprintln!("SKIPPED python: the C library target/release is not built");
        return None;
    }
    if !outside_program::program_starts("python3") {
        return None;
    }
    let mut child = std::process::Command::new("python3")
        .args(["-I", "-c", PY])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let mut input = String::new();
    for (name, a) in calls {
        let bits: Vec<String> = a.iter().map(|v| v.to_bits().to_string()).collect();
        input.extend([name.as_str(), "\t", &bits.join(","), "\n"]);
    }
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    assert!(
        out.status.success(),
        "Python binding failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(
        String::from_utf8(out.stdout)
            .ok()?
            .lines()
            .map(String::from)
            .collect(),
    )
}

fn rust_line(name: &str, a: &[f64]) -> String {
    match eval_any::<f64>(name, a) {
        Ok(v) => {
            let bits: Vec<String> = v.iter().map(|x| x.to_bits().to_string()).collect();
            format!("ok\t{}", bits.join(","))
        }
        Err(e) => format!(
            "err\t{}Error",
            ["", "InvalidInput", "Unstable", "NoValue"][variant(&e)]
        ),
    }
}

#[test]
fn python_binding_gives_the_same_bits_as_the_crate_on_fresh_points() {
    // D5.11: Given 10 fresh points per function, when the crate and the binding run, then f64 bits are equal.
    let calls: Vec<_> = ten_points()
        .into_iter()
        .filter(|(n, _)| BOUND.contains(&n.as_str()))
        .collect();
    assert_eq!(calls.len(), 50);
    let Some(got) = python_run(&calls) else {
        return;
    };
    assert_eq!(got.len(), calls.len());
    for ((name, a), line) in calls.iter().zip(&got) {
        assert_eq!(&rust_line(name, a), line, "{name}{a:?}");
    }
}

#[test]
fn python_binding_gives_the_same_error_variant_as_the_crate() {
    // D5.12: Given NaN and zero inputs, when the binding is called, then the variant equals the crate's.
    let mut calls = Vec::new();
    for bad in [f64::NAN, 0.0] {
        calls.push(("fef_uniform".to_string(), vec![bad, 6.0]));
        calls.push(("fef_uniform".to_string(), vec![1.0, bad]));
        calls.push(("fef_point".to_string(), vec![bad, 1.0, 6.0]));
        calls.push((
            "frame_local_stiffness".to_string(),
            vec![bad, 1.0, 1.0, 1.0],
        ));
        calls.push((
            "frame_local_stiffness".to_string(),
            vec![1.0, 1.0, 1.0, bad],
        ));
    }
    assert!(
        calls
            .iter()
            .take(5)
            .all(|(n, a)| eval_any::<f64>(n, a).is_err())
    );
    let Some(got) = python_run(&calls) else {
        return;
    };
    for ((name, a), line) in calls.iter().zip(&got) {
        assert_eq!(&rust_line(name, a), line, "{name}{a:?}");
    }
}

#[path = "sverif/bindings.rs"]
mod bindings;
#[path = "sverif/report.rs"]
mod report;
