//! Given a cantilever, second-order solves preserve the linear limit and stiffen in tension.
use ricemath_frame::frame::{frame_solve_p_delta, frame_solve_with_axial};
use ricemath_frame::{Error, Float, Frame, Member, NodalLoad, Release, Support, frame_solve};

fn column<T: Float>() {
    let nodes: Vec<_> = (0..=8)
        .map(|i| [T::ZERO, T::from_f64(f64::from(i))])
        .collect();
    let members: Vec<_> = (0..8)
        .map(|i| Member {
            start: i,
            end: i + 1,
            e: T::from_f64(1000.0),
            area: T::ONE,
            inertia: T::ONE,
            release: Release::Neither,
        })
        .collect();
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [T::ZERO; 3],
    }];
    let loads = [NodalLoad {
        node: 8,
        force: [T::ONE, T::from_f64(-20.0), T::ZERO],
    }];
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let (mut w, mut d, mut r) = (vec![T::ZERO; 756], vec![T::ZERO; 27], vec![T::ZERO; 27]);
    frame_solve(&frame, &mut w, &mut d, &mut r).unwrap();
    let linear = (d.clone(), r.clone());
    frame_solve_with_axial(&frame, &[T::ZERO; 8], &mut w, &mut d, &mut r).unwrap();
    for (a, b) in d.iter().chain(&r).zip(linear.0.iter().chain(&linear.1)) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
    frame_solve_with_axial(&frame, &[T::from_f64(20.0); 8], &mut w, &mut d, &mut r).unwrap();
    assert!(d[24] < linear.0[24]);
    let mut axial = [T::from_f64(999.0); 8];
    let count = frame_solve_p_delta(
        &frame,
        50,
        T::from_f64(1e-5),
        &mut axial,
        &mut w,
        &mut d,
        &mut r,
    )
    .unwrap();
    assert!((2..=50).contains(&count));
    let u = 8.0 * (20.0_f64 / 1000.0).sqrt();
    let exact = 512.0 / 3000.0 * 3.0 * (u.tan() - u) / u.powi(3);
    assert!((d[24].to_f64() / exact - 1.0).abs() < 0.01);
    assert!(axial.iter().all(|a| (a.to_f64() + 20.0).abs() < 0.001));
    assert!(matches!(
        frame_solve_p_delta(
            &frame,
            1,
            T::from_f64(1e-5),
            &mut axial,
            &mut w,
            &mut d,
            &mut r
        ),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn linear_limit_closed_form_and_tension() {
    column::<f64>();
    column::<f32>();
}

struct Reader<'a>(core::str::Split<'a, char>);
impl Reader<'_> {
    fn int(&mut self) -> usize {
        self.0.next().unwrap().parse().unwrap()
    }
    fn value<T: Float>(&mut self) -> T {
        T::from_f64(self.0.next().unwrap().parse().unwrap())
    }
}
type ModelData<T> = (
    Vec<[T; 2]>,
    Vec<Member<T>>,
    Vec<Support<T>>,
    Vec<NodalLoad<T>>,
    Vec<T>,
);
fn decode<T: Float>(a: &mut Reader<'_>, counts: [usize; 4]) -> ModelData<T> {
    let [nn, nm, ns, nl] = counts;
    let nodes: Vec<_> = (0..nn).map(|_| [a.value::<T>(), a.value()]).collect();
    let members: Vec<_> = (0..nm)
        .map(|_| Member {
            start: a.int(),
            end: a.int(),
            e: a.value(),
            area: a.value(),
            inertia: a.value(),
            release: match a.int() {
                0 => Release::Neither,
                1 => Release::Start,
                2 => Release::End,
                3 => Release::Both,
                _ => panic!("bad release"),
            },
        })
        .collect();
    let supports: Vec<_> = (0..ns)
        .map(|_| Support {
            node: a.int(),
            fix: core::array::from_fn(|_| a.int() != 0),
            spring: core::array::from_fn(|_| a.value()),
        })
        .collect();
    let loads: Vec<_> = (0..nl)
        .map(|_| NodalLoad {
            node: a.int(),
            force: core::array::from_fn(|_| a.value()),
        })
        .collect();
    let axial: Vec<_> = (0..nm).map(|_| a.value()).collect();

    (nodes, members, supports, loads, axial)
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let mut a = Reader(f[1].split(','));
        let (nn, nm, ns, nl) = (a.int(), a.int(), a.int(), a.int());
        let (nodes, members, supports, loads, mut axial) = decode::<T>(&mut a, [nn, nm, ns, nl]);
        assert!(a.0.next().is_none());
        let frame = Frame {
            nodes: &nodes,
            members: &members,
            supports: &supports,
            loads: &loads,
            member_loads: &[],
        };
        let n = frame.dofs();
        let (mut w, mut d, mut r) = (
            vec![T::ZERO; n * (n + 1)],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
        );
        let result = if f[0] == "frame_solve_p_delta" {
            frame_solve_p_delta(
                &frame,
                200,
                T::from_f64(if T::MANTISSA_DIGITS == 24 {
                    1e-5
                } else {
                    1e-12
                }),
                &mut axial,
                &mut w,
                &mut d,
                &mut r,
            )
            .map(|_| ())
        } else {
            assert_eq!(f[0], "frame_solve_with_axial");
            frame_solve_with_axial(&frame, &axial, &mut w, &mut d, &mut r)
        };
        if f[2] != "-" {
            assert_eq!(f[2], "Unstable");
            assert!(
                matches!(result, Err(Error::Unstable { .. })),
                "{line}: {result:?}"
            );
            counts[1] += 1;
            continue;
        }
        result.unwrap();
        let parse = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
        let (oracle, scale, k, x) = (
            parse(f[3]),
            parse(f[4]),
            f[5].parse::<f64>().unwrap(),
            parse(f[6]),
        );
        assert_eq!(oracle.len(), 2 * n);
        for (i, y) in d.iter().chain(&r).enumerate() {
            assert!(
                (y.to_f64() - oracle[i]).abs() <= k * T::EPSILON.to_f64() * scale[i],
                "{line}, entry {i}: {y}"
            );
            assert!(
                (x[i] - oracle[i]).abs() <= 1e-9 * scale[i],
                "X {line}, entry {i}"
            );
        }
        counts[0] += 1;
    }
    assert_eq!(counts, [24, 2]);
}
#[test]
fn oracle_bounds_and_errors() {
    replay::<f64>(include_str!("data/p_delta.tsv"));
    replay::<f32>(include_str!("data/p_delta_f32.tsv"));
}

#[test]
fn invalid_inputs_and_zero_load() {
    let frame = Frame {
        nodes: &[[0.0, 0.0], [1.0, 0.0]],
        members: &[Member {
            start: 0,
            end: 1,
            e: 10.0,
            area: 1.0,
            inertia: 1.0,
            release: Release::Neither,
        }],
        supports: &[Support {
            node: 0,
            fix: [true; 3],
            spring: [0.0; 3],
        }],
        loads: &[],
        member_loads: &[],
    };
    let (mut w, mut d, mut r, mut a) = ([0.0; 42], [0.0; 6], [0.0; 6], [0.0]);
    assert_eq!(
        frame_solve_p_delta(&frame, 1, 1e-12, &mut a, &mut w, &mut d, &mut r),
        Ok(1)
    );
    assert_eq!(d, [0.0; 6]);
    assert_eq!(r, [0.0; 6]);
    for (axial, name) in [
        (&[][..], "axial"),
        (&[f64::NAN][..], "axial"),
        (&[f64::INFINITY][..], "axial"),
    ] {
        assert!(
            matches!(frame_solve_with_axial(&frame, axial, &mut w, &mut d, &mut r), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
    for (iterations, tol, name) in [
        (0, 1e-5, "max_iter"),
        (1, 0.0, "tol"),
        (1, -1.0, "tol"),
        (1, f64::NAN, "tol"),
        (1, f64::INFINITY, "tol"),
    ] {
        assert!(
            matches!(frame_solve_p_delta(&frame, iterations, tol, &mut a, &mut w, &mut d, &mut r), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
    for (nw, nd, nr, name) in [(41, 6, 6, "work"), (42, 5, 6, "disp"), (42, 6, 5, "react")] {
        assert!(
            matches!(frame_solve_with_axial(&frame, &a, &mut w[..nw], &mut d[..nd], &mut r[..nr]), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
        assert!(
            matches!(frame_solve_p_delta(&frame, 1, 1e-5, &mut a, &mut w[..nw], &mut d[..nd], &mut r[..nr]), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
}
