//! Boundary and exact-equilibrium regressions for the first mutation group.

use ricemath_frame::diagram::{section_forces_linear, section_forces_point};
use ricemath_frame::linalg::ldlt_solve;
use ricemath_frame::{Error, Float, Frame, NodalLoad, Support, Truss, frame_solve, truss_solve};

fn invalid<T: core::fmt::Debug>(result: Result<T, Error>, want: &str) {
    assert!(matches!(result.err(), Some(Error::InvalidInput { name, .. }) if name == want));
}

fn diagram_boundaries<T: Float>() {
    // Given otherwise valid data, when only one bound is invalid, then name that input.
    for a in [T::from_f64(-1.0), T::from_f64(f64::NAN)] {
        invalid(
            section_forces_point([T::ZERO; 6], T::ONE, a, T::TWO, T::ZERO),
            "a",
        );
        invalid(
            section_forces_linear([T::ZERO; 6], T::ONE, T::ONE, a, T::ONE, T::TWO, T::ZERO),
            "a",
        );
    }
    for x in [T::from_f64(-1.0), T::from_f64(f64::NAN)] {
        invalid(
            section_forces_point([T::ZERO; 6], T::ONE, T::ONE, T::TWO, x),
            "x",
        );
    }
    for l in [T::ONE, T::ZERO, T::from_f64(f64::NAN)] {
        invalid(
            section_forces_linear([T::ZERO; 6], T::ONE, T::ONE, T::ZERO, T::TWO, l, T::ZERO),
            "l",
        );
    }
}

#[test]
fn diagram_rejects_each_invalid_bound_in_both_precisions() {
    diagram_boundaries::<f64>();
    diagram_boundaries::<f32>();
}

fn pivot_boundaries<T: Float>() {
    let limit = T::from_f64(1024.0) * T::EPSILON;
    // Given a Schur complement of 2*limit and diagonal 4+2*limit,
    // when solving, then reject it: the scaled pivot threshold exceeds 2*limit.
    let mut a = [T::from_f64(4.0); 4];
    if let Some(diagonal) = a.last_mut() {
        *diagonal = T::from_f64(4.0) + T::TWO * limit;
    }
    assert_eq!(
        ldlt_solve(&mut a, &mut [T::ONE; 2]),
        Err(Error::Unstable { dof: 1 })
    );
    // Given diagonal 1+2*limit and off-diagonal 2, when solving a zero RHS,
    // then accept the pivot and return exact zero (the original diagonal sets the limit).
    let mut a = [T::from_f64(4.0), T::ZERO, T::TWO, T::ONE + T::TWO * limit];
    let mut rhs = [T::ZERO; 2];
    assert_eq!(ldlt_solve(&mut a, &mut rhs), Ok(()));
    assert!(rhs.iter().all(|&x| x == T::ZERO));
    // Given an exactly reached limit, when factoring, then reject equality.
    let mut a = [T::ONE + limit, T::ZERO, T::ONE, T::ONE];
    assert_eq!(
        ldlt_solve(&mut a, &mut [T::ZERO; 2]),
        Err(Error::Unstable { dof: 1 })
    );
}

#[test]
fn ldlt_scales_pivot_by_its_original_diagonal() {
    pivot_boundaries::<f64>();
    pivot_boundaries::<f32>();
}

fn spring_reactions<T: Float>() {
    // Given one node on independent springs and no members, equilibrium gives
    // displacements [2,-3,4] and reactions exactly opposite the applied loads.
    let nodes = [[T::ZERO; 2]];
    let supports = [Support {
        node: 0,
        fix: [false; 3],
        spring: [T::TWO, T::from_f64(4.0), T::from_f64(8.0)],
    }];
    let loads = [NodalLoad {
        node: 0,
        force: [T::from_f64(4.0), T::from_f64(-12.0), T::from_f64(32.0)],
    }];
    let frame = Frame {
        nodes: &nodes,
        members: &[],
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut disp = [T::ZERO; 3];
    let mut react = [T::ZERO; 3];
    assert_eq!(
        frame_solve(&frame, &mut [T::ZERO; 12], &mut disp, &mut react),
        Ok(())
    );
    assert_eq!(disp, [T::TWO, T::from_f64(-3.0), T::from_f64(4.0)]);
    assert_eq!(
        react,
        [T::from_f64(-4.0), T::from_f64(12.0), T::from_f64(-32.0)]
    );
    let supports = [Support {
        spring: [T::TWO, T::from_f64(4.0), T::ZERO],
        ..supports[0]
    }];
    let loads = [NodalLoad {
        force: [T::from_f64(4.0), T::from_f64(-12.0), T::ZERO],
        ..loads[0]
    }];
    let truss = Truss {
        nodes: &nodes,
        bars: &[],
        supports: &supports,
        loads: &loads,
    };
    assert_eq!(
        truss_solve(&truss, &mut [T::ZERO; 6], &mut disp[..2], &mut react[..2]),
        Ok(())
    );
    assert_eq!(&disp[..2], &[T::TWO, T::from_f64(-3.0)]);
    assert_eq!(&react[..2], &[T::from_f64(-4.0), T::from_f64(12.0)]);
}

#[test]
fn frame_and_truss_springs_balance_loads_in_both_precisions() {
    spring_reactions::<f64>();
    spring_reactions::<f32>();
}

#[test]
fn load_node_equal_to_node_count_is_invalid() {
    // Given one node, when a load names index one, then both model checks reject it.
    let nodes = [[0.0_f64; 2]];
    let loads = [NodalLoad {
        node: 1,
        force: [0.0; 3],
    }];
    invalid(
        Truss {
            nodes: &nodes,
            bars: &[],
            supports: &[],
            loads: &loads,
        }
        .check(),
        "loads",
    );
    invalid(
        Frame {
            nodes: &nodes,
            members: &[],
            supports: &[],
            loads: &loads,
            member_loads: &[],
        }
        .check(),
        "loads",
    );
}

#[test]
fn zero_start_spring_has_exactly_zero_moment_coupling() {
    // Given a perfect start hinge and an end spring of 2, when condensing,
    // then translation cannot couple to the released start rotation.
    let k = ricemath_frame::release::spring_local_stiffness(1.0_f64, 1.0, 1.0, 1.0, 0.0, 2.0)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let coupling = k.get(1).and_then(|row| row.get(2)).copied();
    assert_eq!(coupling.map(f64::to_bits), Some(0));
}

#[test]
fn fixed_frame_load_uses_its_node_and_opposite_sign() {
    // Given three fixed nodes, when only node two is loaded, then its three
    // reactions balance the load and the other nodes have exact zero reactions.
    let supports = [0, 1, 2].map(|node| Support {
        node,
        fix: [true; 3],
        spring: [0.0; 3],
    });
    let frame = Frame {
        nodes: &[[0.0_f64; 2]; 3],
        members: &[],
        supports: &supports,
        loads: &[NodalLoad {
            node: 2,
            force: [4.0, -12.0, 32.0],
        }],
        member_loads: &[],
    };
    let mut disp = [0.0; 9];
    let mut react = [0.0; 9];
    assert_eq!(
        frame_solve(&frame, &mut [0.0; 90], &mut disp, &mut react),
        Ok(())
    );
    assert_eq!(react, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0, 12.0, -32.0]);
    assert_eq!(disp, [0.0; 9]);
}

#[test]
fn truss_recovers_force_at_the_fixed_end_node() {
    // Given a horizontal bar fixed at its end, when the start is pulled right
    // by eight, then the end reaction is minus eight by axial equilibrium.
    let truss = Truss {
        nodes: &[[0.0_f64, 0.0], [4.0, 0.0]],
        bars: &[ricemath_frame::Bar {
            start: 0,
            end: 1,
            e: 8.0,
            area: 2.0,
        }],
        supports: &[
            Support {
                node: 0,
                fix: [false, true, false],
                spring: [0.0; 3],
            },
            Support {
                node: 1,
                fix: [true, true, false],
                spring: [0.0; 3],
            },
        ],
        loads: &[NodalLoad {
            node: 0,
            force: [8.0, 0.0, 0.0],
        }],
    };
    let mut disp = [0.0; 4];
    let mut react = [0.0; 4];
    assert_eq!(
        truss_solve(&truss, &mut [0.0; 20], &mut disp, &mut react),
        Ok(())
    );
    assert_eq!(disp, [2.0, 0.0, 0.0, 0.0]);
    assert_eq!(react, [0.0, 0.0, -8.0, 0.0]);
}
