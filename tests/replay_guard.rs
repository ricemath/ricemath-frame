//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the monotonic runs of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use ricemath_frame::element::{frame_global_stiffness, frame_local_stiffness};
use ricemath_frame::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("frame_local_stiffness", |a| {
        frame_local_stiffness(a[1], a[2], a[3], a[4]).map(|k| common::at2(k, a[0]) * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("frame_global_stiffness", |a| {
        frame_global_stiffness(a[1], a[2], a[3], [a[4], a[5]], [a[6], a[7]])
            .map(|k| common::at2(k, a[0]) * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("frame_local_stiffness", |a| {
        Ok(a[1] * a[2] / a[4] + 0.0 * a[0])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("frame_local_stiffness", |a| {
        frame_local_stiffness(a[1], a[2], a[3], a[4])
            .map(|k| common::at2(k, a[0]))
            .map_err(|e| match e {
                Error::InvalidInput { .. } => Error::InvalidInput {
                    name: "x",
                    reason: "test",
                },
                other => other,
            })
    });
}

/// The plain length `sqrt(dx^2 + dy^2)` overflows or underflows `f32` for far or close end
/// points: the fixture rows reject it (`PLAN.md`, hard cases).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_length_in_f32() {
    common::replay::<f32, _>("frame_global_stiffness", |a| {
        let (dx, dy) = (a[6] - a[4], a[7] - a[5]);
        let plain = (dx * dx + dy * dy).sqrt();
        frame_global_stiffness(a[1], a[2], a[3], [a[4], a[5]], [a[6], a[7]]).map(|k| {
            let good = dx.hypot(dy);
            common::at2(k, a[0]) * (good / plain) * (good / plain)
        })
    });
}

/// The plain `12 E I / (l l l)` overflows `l^3` in `f32` for a long member: the fixture rows
/// reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_cube_in_f32() {
    common::replay::<f32, _>("frame_local_stiffness", |a| {
        frame_local_stiffness(a[1], a[2], a[3], a[4]).map(|k| {
            let i = common::int(a[0]);
            if i == 7 {
                12.0 * a[1] * a[3] / (a[4] * a[4] * a[4])
            } else {
                common::at2(k, a[0])
            }
        })
    });
}

/// The oracle of one fixture file: the value or the error of each row, by the function and
/// the bits of the arguments.
struct Oracle {
    map: HashMap<(String, Vec<u64>), Result<f64, String>>,
}

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let map = common::rows::<T>()
            .into_iter()
            .map(|r| {
                let v = r.error.clone().map_or(Ok(r.o), Err);
                ((r.function, bits(&r.args)), v)
            })
            .collect();
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, a: &[T]) -> Result<T, Error> {
        let key: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
        match self.map.get(&(function.to_string(), bits(&key))) {
            Some(Ok(o)) => Ok(T::from_f64(*o)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None if e == "Unstable" => Err(Error::Unstable { dof: 0 }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{function}: no row for {key:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 20] = [
    "a",
    "alpha",
    "b",
    "bars",
    "depth",
    "e",
    "end",
    "fef",
    "i",
    "l",
    "loads",
    "member_loads",
    "members",
    "n",
    "q",
    "start",
    "supports",
    "w",
    "w1",
    "x",
];

fn helper_accepts_the_oracle<T: Float>() -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut functions: Vec<String> = common::rows::<T>()
        .into_iter()
        .map(|r| r.function)
        .collect();
    functions.sort();
    functions.dedup();
    let mut total = (0, 0, 0);
    for function in &functions {
        let (rows, errors, x) =
            common::replay::<T, _>(function, |a| oracle.get(function, a)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    assert_eq!(functions.len(), 21);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), (2449, 63, 2343));
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), (2353, 66, 2244));
}
