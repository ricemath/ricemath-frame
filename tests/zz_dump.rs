//! Scratch.
use std::cell::RefCell;
thread_local! { static OUT: RefCell<String> = const { RefCell::new(String::new()) }; }
macro_rules! println { ($($t:tt)*) => { OUT.with(|o| { o.borrow_mut().push_str(&format!($($t)*)); o.borrow_mut().push('\n'); }) }; }
#[test]
fn t_quick_start() {
use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, work_len};

fn main() {
    // A cantilever: one beam, fixed at node 0, with a downward load at node 1.
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
    let members = [Member { start: 0, end: 1, e: 100.0, area: 2.0, inertia: 4.0, release: Release::Neither }];
    let supports = [Support { node: 0, fix: [true; 3], spring: [0.0; 3] }];
    let loads = [NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }];
    let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
    match frame_solve(&frame, &mut work, &mut disp, &mut react) {
        Ok(()) => println!("tip moves {:.4} right, {:.4} up, turns {:.4}", disp[3], disp[4], disp[5]),
        Err(error) => println!("error: {error:?}"),
    }
}
main();
OUT.with(|o| eprintln!("@@quick_start@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_quick_start_error() {
use ricemath_frame::{Frame, Member, NodalLoad, Release, frame_solve, work_len};

fn main() {
    // The same beam with no support: it is a mechanism, so there is no answer.
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
    let members = [Member { start: 0, end: 1, e: 100.0, area: 2.0, inertia: 4.0, release: Release::Neither }];
    let loads = [NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }];
    let frame = Frame { nodes: &nodes, members: &members, supports: &[], loads: &loads, member_loads: &[] };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
    match frame_solve(&frame, &mut work, &mut disp, &mut react) {
        Ok(()) => println!("solved"),
        Err(error) => println!("error: {error:?}"),
    }
}
main();
OUT.with(|o| eprintln!("@@quick_start_error@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_work_len() {
use ricemath_frame::work_len;
println!("{}", work_len(6));
OUT.with(|o| eprintln!("@@work_len@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_frame_local_stiffness() {
use ricemath_frame::frame_local_stiffness;
let k = frame_local_stiffness(200e6_f64, 0.01, 8e-5, 4.0).unwrap();
println!("axial {:.1}, shear {:.1}, turn {:.1}", k[0][0], k[1][1], k[2][2]);
OUT.with(|o| eprintln!("@@frame_local_stiffness@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_frame_global_stiffness() {
use ricemath_frame::frame_global_stiffness;
let k = frame_global_stiffness(200e6_f64, 0.01, 8e-5, [0.0, 0.0], [3.0, 4.0]).unwrap();
println!("{:.1} {:.1} {:.1}", k[0][0], k[0][1], k[1][1]);
OUT.with(|o| eprintln!("@@frame_global_stiffness@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_truss_global_stiffness() {
use ricemath_frame::truss_global_stiffness;
let k = truss_global_stiffness(200e6_f64, 0.002, [0.0, 0.0], [3.0, 4.0]).unwrap();
println!("{:.1} {:.1} {:.1}", k[0][0], k[0][1], k[1][1]);
OUT.with(|o| eprintln!("@@truss_global_stiffness@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_released_local_stiffness() {
use ricemath_frame::{Release, released_local_stiffness};
let k = released_local_stiffness(200e6_f64, 0.01, 8e-5, 4.0, Release::Start).unwrap();
println!("{:.1} {:.1}", k[1][1], k[2][2]);
OUT.with(|o| eprintln!("@@released_local_stiffness@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_uniform() {
use ricemath_frame::fef_uniform;
println!("{:.3?}", fef_uniform(-10.0_f64, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_uniform@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_partial_uniform() {
use ricemath_frame::fef_partial_uniform;
println!("{:.3?}", fef_partial_uniform(-10.0_f64, 1.0, 3.0, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_partial_uniform@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_point() {
use ricemath_frame::fef_point;
println!("{:.3?}", fef_point(-20.0_f64, 2.0, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_point@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_couple() {
use ricemath_frame::fef_couple;
println!("{:.3?}", fef_couple(15.0_f64, 2.0, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_couple@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_linear() {
use ricemath_frame::fef_linear;
println!("{:.3?}", fef_linear(0.0_f64, -10.0, 0.0, 6.0, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_linear@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_axial_uniform() {
use ricemath_frame::fef_axial_uniform;
println!("{:.3?}", fef_axial_uniform(2.0_f64, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_axial_uniform@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_axial_point() {
use ricemath_frame::fef_axial_point;
println!("{:.3?}", fef_axial_point(12.0_f64, 2.0, 6.0).unwrap());
OUT.with(|o| eprintln!("@@fef_axial_point@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_fef_thermal() {
use ricemath_frame::fef_thermal;
let fef = fef_thermal(200e6_f64, 0.01, 8e-5, 1.2e-5, 20.0, 0.0, 0.3).unwrap();
println!("{:.3?}", fef);
OUT.with(|o| eprintln!("@@fef_thermal@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_released_fixed_end() {
use ricemath_frame::{Release, fef_uniform, released_fixed_end};
let fef = fef_uniform(-10.0_f64, 6.0).unwrap();
println!("{:.3?}", released_fixed_end(6.0, fef, Release::Start).unwrap());
OUT.with(|o| eprintln!("@@released_fixed_end@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_local_load() {
use ricemath_frame::local_load;
println!("{:.3?}", local_load(0.0_f64, -10.0, [0.0, 0.0], [4.0, 3.0]).unwrap());
OUT.with(|o| eprintln!("@@local_load@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_projected_load() {
use ricemath_frame::projected_load;
println!("{:.3?}", projected_load(-1.5_f64, [0.0, 0.0], [4.0, 3.0]).unwrap());
OUT.with(|o| eprintln!("@@projected_load@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_truss_solve() {
use ricemath_frame::{Bar, NodalLoad, Support, Truss, truss_solve, work_len};
let nodes = [[0.0_f64, 0.0], [4.0, 0.0], [2.0, 3.0]];
let bars = [
    Bar { start: 0, end: 1, e: 100.0, area: 2.0 },
    Bar { start: 0, end: 2, e: 100.0, area: 2.0 },
    Bar { start: 1, end: 2, e: 100.0, area: 2.0 },
];
let supports = [
    Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
    Support { node: 1, fix: [false, true, false], spring: [0.0; 3] },
];
let loads = [NodalLoad { node: 2, force: [0.0, -10.0, 0.0] }];
let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
println!("disp {:.4?}", disp);
println!("react {:.4?}", react);
OUT.with(|o| eprintln!("@@truss_solve@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_bar_forces() {
use ricemath_frame::{Bar, NodalLoad, Support, Truss, bar_forces, truss_solve, work_len};
let nodes = [[0.0_f64, 0.0], [4.0, 0.0], [2.0, 3.0]];
let bars = [
    Bar { start: 0, end: 1, e: 100.0, area: 2.0 },
    Bar { start: 0, end: 2, e: 100.0, area: 2.0 },
    Bar { start: 1, end: 2, e: 100.0, area: 2.0 },
];
let supports = [
    Support { node: 0, fix: [true, true, false], spring: [0.0; 3] },
    Support { node: 1, fix: [false, true, false], spring: [0.0; 3] },
];
let loads = [NodalLoad { node: 2, force: [0.0, -10.0, 0.0] }];
let truss = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &loads };
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
let mut forces = [0.0; 3];
bar_forces(&truss, &disp, &mut forces).unwrap();
println!("{:.3?}", forces);
OUT.with(|o| eprintln!("@@bar_forces@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_frame_solve() {
use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, work_len};
let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
let members = [Member { start: 0, end: 1, e: 100.0, area: 2.0, inertia: 4.0, release: Release::Neither }];
let supports = [Support { node: 0, fix: [true; 3], spring: [0.0; 3] }];
let loads = [NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }];
let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
println!("disp {:.4?}", disp);
println!("react {:.4?}", react);
OUT.with(|o| eprintln!("@@frame_solve@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_member_end_forces() {
use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, member_end_forces, work_len};
let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
let members = [Member { start: 0, end: 1, e: 100.0, area: 2.0, inertia: 4.0, release: Release::Neither }];
let supports = [Support { node: 0, fix: [true; 3], spring: [0.0; 3] }];
let loads = [NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }];
let frame = Frame { nodes: &nodes, members: &members, supports: &supports, loads: &loads, member_loads: &[] };
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
let mut out = [[0.0; 6]; 1];
member_end_forces(&frame, &disp, &mut out).unwrap();
println!("{:.3?}", out[0]);
OUT.with(|o| eprintln!("@@member_end_forces@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_section_forces() {
use ricemath_frame::section_forces;
let q = [0.0_f64, 10.0, 20.0, 0.0, -10.0, 0.0];
println!("{:.3?}", section_forces(q, 0.0, 0.0, 2.0, 1.0).unwrap());
OUT.with(|o| eprintln!("@@section_forces@@\n{}@@END@@", o.borrow()));
}
#[test]
fn t_section_deflection() {
use ricemath_frame::section_deflection;
let d = [0.0_f64, 0.0, 0.0, 0.0, -0.0667, -0.05];
println!("{:.4?}", section_deflection(d, 100.0, 4.0, 0.0, 2.0, 1.0).unwrap());
OUT.with(|o| eprintln!("@@section_deflection@@\n{}@@END@@", o.borrow()));
}
