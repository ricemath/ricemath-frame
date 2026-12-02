//! Given prescribed supports, solve settlements without changing the linear limit.
use ricemath_frame::frame::frame_solve_prescribed;
use ricemath_frame::{Frame, Member, Release, Support};

#[test]
fn fixed_beam_settlement() {
    let f = Frame {
        nodes: &[[0.0_f64, 0.0], [4.0, 0.0]],
        members: &[Member { start: 0, end: 1, e: 8.0, area: 2.0, inertia: 1.0, release: Release::Neither }],
        supports: &[Support { node: 0, fix: [true; 3], spring: [0.0; 3] }, Support { node: 1, fix: [true; 3], spring: [0.0; 3] }],
        loads: &[], member_loads: &[],
    };
    let (mut w, mut u, mut r) = ([0.0; 42], [0.0; 6], [0.0; 6]);
    frame_solve_prescribed(&f, &[0.0, 0.0, 0.0, 0.0, 0.125, 0.0], &mut w, &mut u, &mut r).unwrap();
    assert_eq!(r[1], -12.0 * 8.0 * 0.125 / 64.0);
    assert_eq!(r[2], -6.0 * 8.0 * 0.125 / 16.0);
}
