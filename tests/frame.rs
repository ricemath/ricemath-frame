//! Frame replay and independent mechanics checks with test material numbers.
mod common;

use ricemath_frame::frame::{frame_solve, member_end_forces};
use ricemath_frame::{Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support};

fn solve<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::frame(a);
    let f = d.frame();
    let n = f.dofs();
    let mut w = vec![T::ZERO; ricemath_frame::work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    frame_solve(&f, &mut w, &mut u, &mut r).map(|()| common::pick(&d, &u, &r))
}

fn ends<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::frame(a);
    let f = d.frame();
    let n = f.dofs();
    let mut w = vec![T::ZERO; ricemath_frame::work_len(n)];
    let (mut u, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    frame_solve(&f, &mut w, &mut u, &mut r)?;
    let mut out = vec![[T::ZERO; 6]; f.members.len()];
    member_end_forces(&f, &u, &mut out).map(|()| out[d.index / 6][d.index % 6])
}

#[test]
fn replay() {
    assert_eq!(common::replay::<f64, _>("frame_solve", solve).counts(), (156, 6, 150));
    assert_eq!(common::replay::<f32, _>("frame_solve", solve).counts(), (156, 6, 150));
    assert_eq!(common::replay::<f64, _>("member_end_forces", ends).counts(), (114, 6, 108));
    assert_eq!(common::replay::<f32, _>("member_end_forces", ends).counts(), (114, 6, 108));
}
