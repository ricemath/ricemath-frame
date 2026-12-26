//! Every public uncertain stiffness function runs once in a thread with a small stack.
//! The size comes from the environment variable `STACK_BUDGET_KB` (default 512): a program with a
//! main stack of 1 MB (Windows, WebAssembly) must not overflow in a build without optimization.

use ricemath_frame::Float;
use ricemath_frame::Release;
use ricemath_frame::element::{
    frame_global_geometric_stiffness_u, frame_global_stiffness_u,
    frame_local_geometric_stiffness_u, frame_local_stiffness_u, truss_global_stiffness_u,
};
use ricemath_frame::frame3d::{global_stiffness_u, local_stiffness_u};
use ricemath_frame::inclined::inclined_rotation_u;
use ricemath_frame::release::{
    released_local_stiffness_u, spring_local_stiffness_u, timoshenko_global_stiffness_u,
    timoshenko_local_stiffness_u,
};
use ricemath_frame::uncertain::{Measured, MeasuredFloat};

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
    let d = frame_global_geometric_stiffness_u([m::<T>(-10.0), m(0.0), m(0.0), m(0.0), m(4.0)])
        .unwrap();
    assert!(d[1][1].is_ok());
    let e =
        truss_global_stiffness_u([m::<T>(200.0), m(0.01), m(0.0), m(0.0), m(0.0), m(4.0)]).unwrap();
    assert!(e[0][0].is_ok());
}

fn run_release<T: Float + MeasuredFloat>() {
    let r = released_local_stiffness_u(m::<T>(200.0), m(0.01), m(0.0002), m(4.0), Release::Both)
        .unwrap();
    assert!(r[0][0].is_ok());
    let t =
        timoshenko_local_stiffness_u(m::<T>(200.0), m(80.0), m(0.01), m(0.005), m(0.0002), m(4.0))
            .unwrap();
    assert!(t[0][0].is_ok());
    let sp = spring_local_stiffness_u(
        m::<T>(200.0),
        m(0.01),
        m(0.0002),
        m(4.0),
        m(1000.0),
        m(1000.0),
    )
    .unwrap();
    assert!(sp[0][0].is_ok());
    let tg = timoshenko_global_stiffness_u([
        m::<T>(200.0),
        m(80.0),
        m(0.01),
        m(0.005),
        m(0.0002),
        m(0.0),
        m(0.0),
        m(3.0),
        m(4.0),
    ])
    .unwrap();
    assert!(tg[0][0].is_ok());
    let ir = inclined_rotation_u(m::<T>(0.6), m(0.8)).unwrap();
    assert!(ir[0][0].is_ok());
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
    on_stack(|| {
        run_all::<f64>();
        run_release::<f64>();
    });
}

#[test]
fn uncertain_stiffness_f32_fits_the_stack_budget() {
    on_stack(|| {
        run_all::<f32>();
        run_release::<f32>();
    });
}
