//! Given prescribed supports, solve settlements without changing the linear limit.
use ricemath_frame::frame::frame_solve_prescribed;
use ricemath_frame::{Error, Float, Frame, Support, frame_solve, member_end_forces, work_len};
mod common;

fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn replay<T: Float>(text: &str) {
    let z = T::ZERO;
    let report = common::replay::<T, _>("frame_solve", |args| {
        let data = common::frame(args);
        let f = data.frame();
        let n = f.dofs();
        let (mut w, mut u, mut r) = (vec![z; work_len(n)], vec![z; n], vec![z; n]);
        frame_solve_prescribed(&f, &vec![z; n], &mut w, &mut u, &mut r)?;
        Ok(common::pick(&data, &u, &r))
    });
    assert_eq!(report.counts(), (156, 6, 150));
    let mut counts = [0; 2];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c[0], "frame_solve_prescribed");
        let (args, p) = c[1].split_once(';').unwrap();
        let data = common::frame(&numbers::<T>(args));
        let f = data.frame();
        let n = f.dofs();
        let p = numbers::<T>(p);
        let (mut w, mut u, mut r) = (vec![z; work_len(n)], vec![z; n], vec![z; n]);
        let result = frame_solve_prescribed(&f, &p, &mut w, &mut u, &mut r);
        if c[2] != "-" {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == c[2]));
            counts[1] += 1;
            continue;
        }
        result.unwrap();
        let mut ends = vec![[z; 6]; f.members.len()];
        member_end_forces(&f, &u, &mut ends).unwrap();
        let y: Vec<_> = u
            .iter()
            .chain(&r)
            .chain(ends.iter().flatten())
            .map(|v| v.to_f64())
            .collect();
        let [o, scale, x] = [3, 4, 6].map(|i| numbers::<f64>(c[i]));
        let k: f64 = c[5].parse().unwrap();
        assert_eq!(y.len(), o.len());
        for i in 0..y.len() {
            assert!(
                (y[i] - o[i]).abs() <= k * T::EPSILON.to_f64() * scale[i],
                "{line}, entry {i}: {}",
                y[i]
            );
            assert!(
                (x[i] - o[i]).abs() <= 1e-9 * scale[i],
                "X {line}, entry {i}"
            );
        }
        let total = [u, r].concat();
        properties(
            &f,
            &p,
            &total,
            k * T::EPSILON.to_f64() * scale.iter().copied().fold(0.0, f64::max),
        );
        counts[0] += 1;
    }
    assert_eq!(counts, [5, 4]);
}
#[test]
fn oracle_bounds_errors_and_properties() {
    replay::<f64>(include_str!("data/frame_prescribed.tsv"));
    replay::<f32>(include_str!("data/frame_prescribed_f32.tsv"));
}

fn properties<T: Float>(f: &Frame<'_, T>, p: &[T], total: &[T], bound: f64) {
    let (z, n) = (T::ZERO, f.dofs());
    let (mut w, mut u, mut r) = (vec![z; work_len(n)], vec![z; n], vec![z; n]);
    frame_solve(f, &mut w, &mut u, &mut r).unwrap();
    let linear = [u.clone(), r.clone()].concat();
    frame_solve_prescribed(f, &vec![-z; n], &mut w, &mut u, &mut r).unwrap();
    for (a, b) in u.iter().chain(&r).zip(&linear) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
    let unloaded = Frame {
        loads: &[],
        member_loads: &[],
        ..*f
    };
    frame_solve_prescribed(&unloaded, p, &mut w, &mut u, &mut r).unwrap();
    for ((a, b), total) in u.iter().chain(&r).zip(&linear).zip(total) {
        assert!(((*a + *b) - *total).abs().to_f64() <= bound);
    }
    if f.members.len() == 1 {
        let mut force = [[z; 6]];
        member_end_forces(f, &u, &mut force).unwrap();
        if p[4] != z {
            let ei = f.members[0].e * f.members[0].inertia;
            assert_eq!(
                force[0][1],
                -T::from_f64(12.0) * ei * p[4] / T::from_f64(64.0)
            );
            assert_eq!(
                force[0][2],
                -T::from_f64(6.0) * ei * p[4] / T::from_f64(16.0)
            );
        }
        // Given a determinate cantilever, equal support translation yields no member forces.
        let supports = [Support {
            node: 0,
            fix: [true; 3],
            spring: [z; 3],
        }];
        let cantilever = Frame {
            supports: &supports,
            ..unloaded
        };
        let shift = T::from_f64(0.125);
        frame_solve_prescribed(
            &cantilever,
            &[shift, shift, z, z, z, z],
            &mut w,
            &mut u,
            &mut r,
        )
        .unwrap();
        member_end_forces(&cantilever, &u, &mut force).unwrap();
        assert!(
            force[0]
                .iter()
                .all(|v| v.abs() <= T::EPSILON * T::from_f64(128.0))
        );
        invalid_inputs(f, p);
    }
}

fn invalid_inputs<T: Float>(f: &Frame<'_, T>, p: &[T]) {
    let (z, shift) = (T::ZERO, T::from_f64(0.125));
    for (given, name) in [(&p[..1], "prescribed"), (p, "work")] {
        let result = frame_solve_prescribed(f, given, &mut [], &mut [], &mut []);
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    let bad_nodes = [[T::from_f64(f64::NAN), z]; 2];
    let bad = Frame {
        nodes: &bad_nodes,
        ..*f
    };
    let result = frame_solve_prescribed(&bad, &[], &mut [], &mut [], &mut []);
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "nodes", .. })
    ));
    let spring = [Support {
        node: 0,
        fix: [false; 3],
        spring: [T::ONE; 3],
    }];
    let spring_frame = Frame {
        supports: &spring,
        ..*f
    };
    let result = frame_solve_prescribed(&spring_frame, &[shift; 6], &mut [], &mut [], &mut []);
    assert!(matches!(
        result,
        Err(Error::InvalidInput {
            name: "prescribed",
            ..
        })
    ));
}
