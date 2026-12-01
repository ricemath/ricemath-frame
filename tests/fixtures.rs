//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use std::collections::HashMap;

use common::{Row, rows};
use ricemath_frame::{Error, Float};

const PLAN: [&str; 21] = [
    "bar_forces",
    "fef_axial_point",
    "fef_axial_uniform",
    "fef_couple",
    "fef_linear",
    "fef_partial_uniform",
    "fef_point",
    "fef_thermal",
    "fef_uniform",
    "frame_global_stiffness",
    "frame_local_stiffness",
    "frame_solve",
    "local_load",
    "member_end_forces",
    "projected_load",
    "released_fixed_end",
    "released_local_stiffness",
    "section_deflection",
    "section_forces",
    "truss_global_stiffness",
    "truss_solve",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    for r in all {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert!(r.scale >= r.o.abs(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(
                e == "NoValue" || e == "Unstable" || e.starts_with("InvalidInput:"),
                "{r:?}"
            );
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

fn has(all: &[Row], function: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.is_none() && test(r))
}

fn error(all: &[Row], function: &str, want: &str) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.as_deref() == Some(want))
}

/// The hard cases of `PLAN.md` have rows: a point load near the end of the member; long
/// members whose `l^3` overflows `f32`; end points whose `dx^2` overflows (frame) or
/// underflows (truss) `f32`; a mechanism (`Unstable`) of a truss and of a frame; an overflow (`NoValue`); a
/// structure far from the origin.
#[test]
fn the_hard_cases_have_rows() {
    let f64_rows = rows::<f64>();
    let f32_rows = rows::<f32>();
    for all in [&f64_rows, &f32_rows] {
        assert!(has(all, "fef_point", |r| {
            let (a, l) = (r.args[2], r.args[3]);
            a < l && (l - a) / l < 1e-3
        }));
        assert!(has(all, "frame_local_stiffness", |r| r.args[4] >= 1e12));
        assert!(has(all, "frame_global_stiffness", |r| r.args[7] >= 1e20));
        assert!(has(all, "truss_global_stiffness", |r| {
            r.args[5] > 0.0 && r.args[5] <= 1e-24
        }));
        assert!(has(all, "truss_solve", |r| r.args[6] >= 1e6));
        assert!(error(all, "truss_solve", "Unstable"));
        assert!(error(all, "frame_solve", "Unstable"));
        assert!(error(all, "frame_local_stiffness", "NoValue"));
        for code in 0..4 {
            assert!(has(all, "released_local_stiffness", |r| {
                (r.args[5] - f64::from(code)).abs() < 0.5
            }));
        }
    }
}

/// The oracle replays itself: a lookup of the fixture values passes every row of
/// `fef_axial_point` (this also keeps every helper of `tests/common/` in use in this test
/// file).
#[test]
fn the_oracle_replays() {
    let table: HashMap<Vec<u64>, Result<f64, String>> = rows::<f64>()
        .into_iter()
        .filter(|r| r.function == "fef_axial_point")
        .map(|r| {
            let v = r.error.clone().map_or(Ok(r.o), Err);
            (r.args.iter().map(|v| v.to_bits()).collect(), v)
        })
        .collect();
    let report = common::replay::<f64, _>("fef_axial_point", |a| {
        let key: Vec<u64> = a.iter().map(|v| v.to_bits()).collect();
        match table.get(&key) {
            Some(Ok(o)) => Ok(*o),
            _ => Err(Error::InvalidInput {
                name: "a",
                reason: "fixture",
            }),
        }
    });
    assert_eq!(report.counts(), (43, 1, 36));
}
