//! Given a cantilever, second-order solves preserve the linear limit and stiffen in tension.
use ricemath_frame::frame::{frame_solve_p_delta, frame_solve_with_axial};
use ricemath_frame::{Error, Float, frame_solve};
mod common;

fn replay<T: Float>(data: &str) {
    let report = common::replay::<T, _>("frame_solve", |args| {
        let data = common::frame(args);
        let f = data.frame();
        let n = f.dofs();
        let (mut work, mut d, mut r) = (
            vec![T::ZERO; n * (n + 1)],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
        );
        frame_solve_with_axial(
            &f,
            &vec![T::ZERO; f.members.len()],
            &mut work,
            &mut d,
            &mut r,
        )?;
        Ok(common::pick(&data, &d, &r))
    });
    assert_eq!(report.counts(), (156, 6, 150));
    let mut counts = [0; 2];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let parse = |s: &str| -> Vec<T> {
            s.split(',')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect()
        };
        let args = parse(f[1]);
        let data = common::frame(&args);
        let frame = data.frame();
        let mut axial = args[args.len() - frame.members.len()..].to_vec();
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
        let (f, work, solved) = (&frame, &mut w[..], d.clone());

        let n = f.dofs();
        let (mut d, mut r) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        frame_solve(f, work, &mut d, &mut r).unwrap();
        let linear = (d.clone(), r.clone());
        let mut axial = vec![T::ZERO; f.members.len()];
        frame_solve_with_axial(f, &axial, work, &mut d, &mut r).unwrap();
        assert_eq!(d, linear.0);
        assert_eq!(r, linear.1);
        for (a, b) in d.iter().chain(&r).zip(linear.0.iter().chain(&linear.1)) {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        assert!(matches!(
            frame_solve_p_delta(f, 1, T::EPSILON, &mut axial, work, &mut d, &mut r),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            frame_solve_p_delta(f, 0, T::ONE, &mut axial, work, &mut d, &mut r),
            Err(Error::InvalidInput {
                name: "max_iter",
                ..
            })
        ));
        assert!(matches!(
            frame_solve_p_delta(f, 1, T::ZERO, &mut axial, work, &mut d, &mut r),
            Err(Error::InvalidInput { name: "tol", .. })
        ));
        let unloaded = ricemath_frame::Frame {
            loads: &[],
            member_loads: &[],
            ..*f
        };
        assert_eq!(
            frame_solve_p_delta(&unloaded, 1, T::EPSILON, &mut axial, work, &mut d, &mut r),
            Ok(1)
        );
        axial.fill(T::ONE);
        frame_solve_with_axial(f, &axial, work, &mut d, &mut r).unwrap();
        assert!(d[n - 3] < linear.0[n - 3]);
        if f.members.len() == 8 {
            let h = f.loads[0].force[0].to_f64();
            let p = -f.loads[0].force[1].to_f64();
            let u = 8.0 * (p / 1000.0).sqrt();
            let exact = h * 512.0 / 3000.0 * 3.0 * (u.tan() - u) / u.powi(3);
            assert!((solved[24].to_f64() / exact - 1.0).abs() < 0.01);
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
