//! Given imposed strains and settlements, verify both precisions against independent mechanics.
use ricemath_frame::{Bar, Error, Float, NodalLoad, Support, Truss, work_len};
use ricemath_frame::truss::{bar_forces, bar_forces_imposed, truss_solve, truss_solve_imposed};

#[test]
fn imposed_properties() {
    properties::<f64>();
    properties::<f32>();
}
fn properties<T: Float>() {
    let z = T::ZERO;
    let nodes = [[z, z], [T::from_f64(4.0), z]];
    let bars = [Bar { start: 0, end: 1, e: T::from_f64(8.0), area: T::TWO }];
    let mut supports = [Support { node: 0, fix: [true, true, false], spring: [z; 3] },
        Support { node: 1, fix: [true, true, false], spring: [z; 3] }];
    let mut u = [z; 4];
    let mut r = u;
    let mut w = [z; 20];
    let mut f = [z];
    let strain = [T::from_f64(0.125)];
    for fixed_end in [true, false] {
        supports[1].fix[0] = fixed_end;
        let t = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &[] };
        truss_solve_imposed(&t, &strain, &[z; 4], &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &strain, &u, &mut f).unwrap();
        assert_eq!(f[0], if fixed_end { -T::TWO } else { z });
        assert_eq!(r[0], -f[0]);
        let settlement = [T::from_f64(0.0625), z, T::from_f64(0.0625), z];
        supports[1].fix[0] = true;
        let t = Truss { nodes: &nodes, bars: &bars, supports: &supports, loads: &[] };
        truss_solve_imposed(&t, &[z], &settlement, &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &[z], &u, &mut f).unwrap();
        assert_eq!(u, settlement);
        assert_eq!(f, [z]);
    }
}
