//! Truss fixture replay and independent equilibrium checks.
mod common;

use ricemath_frame::truss::{bar_forces, truss_solve};
use ricemath_frame::{Bar, Error, Float, NodalLoad, Support, Truss, work_len};

fn solve<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::truss(a);
    let t = d.truss();
    let n = t.dofs();
    let mut w = vec![T::ZERO; work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    truss_solve(&t, &mut w, &mut u, &mut r).map(|()| common::pick(&d, &u, &r))
}

fn forces<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::truss(a);
    let t = d.truss();
    let n = t.dofs();
    let mut w = vec![T::ZERO; work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    truss_solve(&t, &mut w, &mut u, &mut r)?;
    let mut out = vec![T::ZERO; t.bars.len()];
    bar_forces(&t, &u, &mut out).map(|()| out[d.index])
}

#[test]
fn truss_solve_replays_f64() {
    assert_eq!(common::replay::<f64, _>("truss_solve", solve).counts(), (114, 6, 108));
}
#[test]
fn truss_solve_replays_f32() {
    assert_eq!(common::replay::<f32, _>("truss_solve", solve).counts(), (98, 6, 92));
}
#[test]
fn bar_forces_replays_f64() {
    assert_eq!(common::replay::<f64, _>("bar_forces", forces).counts(), (38, 6, 32));
}
#[test]
fn bar_forces_replays_f32() {
    assert_eq!(common::replay::<f32, _>("bar_forces", forces).counts(), (33, 6, 27));
}
