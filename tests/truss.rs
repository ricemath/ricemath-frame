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
    assert_eq!(
        common::replay::<f64, _>("truss_solve", solve).counts(),
        (114, 6, 108)
    );
}
#[test]
fn truss_solve_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("truss_solve", solve).counts(),
        (98, 6, 92)
    );
}
#[test]
fn bar_forces_replays_f64() {
    assert_eq!(
        common::replay::<f64, _>("bar_forces", forces).counts(),
        (38, 6, 32)
    );
}
#[test]
fn bar_forces_replays_f32() {
    assert_eq!(
        common::replay::<f32, _>("bar_forces", forces).counts(),
        (33, 6, 27)
    );
}

const TRIANGLE: [[f64; 2]; 3] = [[0.0, 0.0], [4.0, 0.0], [2.0, 3.0]];
fn bar(start: usize, end: usize) -> Bar<f64> {
    Bar {
        start,
        end,
        e: 2e8,
        area: 1e-3,
    }
}
fn support(node: usize, x: bool) -> Support<f64> {
    Support {
        node,
        fix: [x, true, false],
        spring: [0.0; 3],
    }
}
fn results(t: &Truss<'_, f64>) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = t.dofs();
    let (mut w, mut u, mut r) = (vec![7.0; work_len(n)], vec![7.0; n], vec![7.0; n]);
    truss_solve(t, &mut w, &mut u, &mut r).unwrap();
    let mut out = vec![7.0; t.bars.len()];
    bar_forces(t, &u, &mut out).unwrap();
    (u, r, out)
}
fn equilibrium(t: &Truss<'_, f64>) {
    let (_, r, _) = results(t);
    let (mut fx, mut fy, mut moment) = (0.0, 0.0, 0.0);
    for (p, f) in t.nodes.iter().zip(r.chunks_exact(2)) {
        fx += f[0];
        fy += f[1];
        moment += p[0] * f[1] - p[1] * f[0];
    }
    for l in t.loads {
        fx += l.force[0];
        fy += l.force[1];
        let p = t.nodes[l.node];
        moment += p[0] * l.force[1] - p[1] * l.force[0];
    }
    let load = t
        .loads
        .iter()
        .flat_map(|l| l.force)
        .fold(0.0_f64, |a, b| a.max(b.abs()));
    let coordinate = t
        .nodes
        .iter()
        .flatten()
        .fold(1.0_f64, |a, b| a.max(b.abs()));
    assert!(fx.abs().max(fy.abs()).max(moment.abs()) <= 1e-9 * load * coordinate);
}

#[test]
fn triangle_equilibrium_and_method_of_joints() {
    let bars = [bar(0, 1), bar(0, 2), bar(1, 2)];
    let supports = [support(0, true), support(1, false)];
    let loads = [NodalLoad {
        node: 2,
        force: [0.0, -12.0, 0.0],
    }];
    let t = Truss {
        nodes: &TRIANGLE,
        bars: &bars,
        supports: &supports,
        loads: &loads,
    };
    equilibrium(&t);
    let (_, _, out) = results(&t);
    // At the apex, two equal compression forces supply 6 units vertically each.
    for (actual, expected) in out
        .iter()
        .zip([4.0, -2.0 * 13.0_f64.sqrt(), -2.0 * 13.0_f64.sqrt()])
    {
        assert!(
            actual.to_bits().abs_diff(expected.to_bits()) <= 8,
            "{actual} != {expected}"
        );
    }
    let zero = Truss { loads: &[], ..t };
    let (u, r, out) = results(&zero);
    for x in u.iter().chain(&r).chain(&out) {
        assert_eq!(x.abs().to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn pratt_equilibrium() {
    let nodes = [
        [0.0, 0.0],
        [2.0, 0.0],
        [4.0, 0.0],
        [6.0, 0.0],
        [8.0, 0.0],
        [2.0, 3.0],
        [4.0, 3.0],
        [6.0, 3.0],
    ];
    let bars: Vec<_> = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 4),
        (0, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (1, 5),
        (2, 6),
        (3, 7),
        (5, 2),
        (2, 7),
    ]
    .into_iter()
    .map(|(a, b)| bar(a, b))
    .collect();
    let supports = [support(0, true), support(4, false)];
    let loads = [
        NodalLoad {
            node: 5,
            force: [3.0, -7.0, 0.0],
        },
        NodalLoad {
            node: 6,
            force: [0.0, -11.0, 0.0],
        },
        NodalLoad {
            node: 7,
            force: [-2.0, -5.0, 0.0],
        },
    ];
    equilibrium(&Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &supports,
        loads: &loads,
    });
}

#[test]
fn square_is_unstable_with_global_pivot() {
    let nodes = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let bars = [bar(0, 1), bar(1, 2), bar(2, 3), bar(3, 0)];
    let supports = [support(0, true), support(1, false)];
    let t = Truss {
        nodes: &nodes,
        bars: &bars,
        supports: &supports,
        loads: &[],
    };
    assert_eq!(
        truss_solve(&t, &mut [0.0; 72], &mut [0.0; 8], &mut [0.0; 8]),
        Err(Error::Unstable { dof: 6 })
    );
}

#[test]
fn slice_errors_name_first_argument() {
    let t = Truss {
        nodes: &TRIANGLE,
        bars: &[],
        supports: &[],
        loads: &[],
    };
    let name = |r| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(truss_solve(&t, &mut [], &mut [], &mut [])), "work");
    assert_eq!(
        name(truss_solve(&t, &mut [0.0; 42], &mut [], &mut [])),
        "disp"
    );
    assert_eq!(
        name(truss_solve(&t, &mut [0.0; 42], &mut [0.0; 6], &mut [])),
        "react"
    );
    assert_eq!(name(bar_forces(&t, &[], &mut [])), "disp");
    assert_eq!(name(bar_forces(&t, &[0.0; 6], &mut [0.0])), "out");
}
