//! Independent oracle replay and limiting cases for rotational end springs.
use ricemath_frame::element::frame_local_stiffness;
use ricemath_frame::release::{released_fixed_end, released_local_stiffness, spring_fixed_end, spring_local_stiffness};
use ricemath_frame::{Error, Float, Release};

#[test]
fn hinge_and_rigid_limits() {
    let f = [0.0, -6.0, -1.0, 0.0, -6.0, 1.0];
    for l in [0.75, 1.0, 4.0] {
        let c = 8.0 / l;
        for (k1, k2, release) in [(0.0, 0.0, Release::Both), (1e15*c, 0.0, Release::End), (1e15*c, 1e15*c, Release::Neither)] {
            let k = spring_local_stiffness(8.0, 2.0, 1.0, l, k1, k2).unwrap();
            let expected = released_local_stiffness(8.0, 2.0, 1.0, l, release).unwrap();
            let out = spring_fixed_end(8.0, 1.0, l, k1, k2, f).unwrap();
            let target = released_fixed_end(l, f, release).unwrap();
            let scale = frame_local_stiffness(8.0, 2.0, 1.0, l).unwrap().iter().flatten().copied().map(f64::abs).fold(0.0, f64::max);
            let tol = if k1 == 0.0 { 8.0*f64::EPSILON } else { 1e-12 };
            for r in 0..6 {
                assert!((out[r]-target[r]).abs() <= tol*12.0);
                for s in 0..6 {
                    assert!((k[r][s]-expected[r][s]).abs() <= tol*scale);
                    assert_eq!(k[r][s].to_bits(), k[s][r].to_bits());
                }
            }
        }
    }
}
