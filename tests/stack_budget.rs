//! Every public uncertain stiffness function runs once in a thread with a small stack.
//! The size comes from the environment variable STACK_BUDGET_KB (default 512): a program with a
//! main stack of 1 MB (Windows, WebAssembly) must not overflow in a build without optimization.

use ricemath_frame::element::{
    frame_global_geometric_stiffness_u, frame_global_stiffness_u, frame_local_geometric_stiffness_u,
    frame_local_stiffness_u, truss_global_stiffness_u,
};
use ricemath_frame::frame3d::{global_stiffness_u, local_stiffness_u};
use ricemath_frame::uncertain::{Measured, MeasuredFloat};
use ricemath_frame::Float;

fn kb() -> usize {
    std::env::var("STACK_BUDGET_KB")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(512)
}

fn m<T: Float + MeasuredFloat>(v: f64) -> Measured<T> {
    Measured::new(T::from_f64(v), T::from_f64(v.abs() * 0.01)).unwrap()
}

fn run_all<T: Float + MeasuredFloat>() {
    let g = global_stiffness_u([
        m::<T>(200.0),
        m(80.0),
        m(0.01),
        m(0.0002),
        m(0.0003),
        m(0.0001),
        m(0.0),
        m(0.0),
        m(0.0),
        m(0.0),
        m(4.0),
        m(0.0),
        m(1.0),
        m(0.0),
        m(0.0),
    ])
    .unwrap();
    assert!(g[0][0].is_ok());
    let l = local_stiffness_u(
        m::<T>(200.0),
        m(80.0),
        m(0.01),
        m(0.0002),
        m(0.0003),
        m(0.0001),
        m(4.0),
    )
    .unwrap();
    assert!(l[0][0].is_ok());
    let a = frame_local_stiffness_u(m::<T>(200.0), m(0.01), m(0.0002), m(4.0)).unwrap();
    assert!(a[0][0].is_ok());
    let b = frame_local_geometric_stiffness_u(m::<T>(-10.0), m(4.0)).unwrap();
    assert!(b[1][1].is_ok());
    let c = frame_global_stiffness_u([
        m::<T>(200.0),
        m(0.01),
        m(0.0002),
        m(0.0),
        m(0.0),
        m(0.0),
        m(4.0),
    ])
    .unwrap();
    assert!(c[0][0].is_ok());
    let d = frame_global_geometric_stiffness_u([
        m::<T>(-10.0),
        m(0.0),
        m(0.0),
        m(0.0),
        m(4.0),
    ])
    .unwrap();
    assert!(d[1][1].is_ok());
    let e = truss_global_stiffness_u([m::<T>(200.0), m(0.01), m(0.0), m(0.0), m(0.0), m(4.0)])
        .unwrap();
    assert!(e[0][0].is_ok());
}

fn on_stack<F: FnOnce() + Send + 'static>(f: F) {
    std::thread::Builder::new()
        .stack_size(kb() * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn uncertain_stiffness_f64_fits_the_stack_budget() {
    on_stack(run_all::<f64>);
}

#[test]
fn uncertain_stiffness_f32_fits_the_stack_budget() {
    on_stack(run_all::<f32>);
}
