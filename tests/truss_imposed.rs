//! Given strains and settlements, check oracle bounds, errors and independent properties.
mod common;
use ricemath_frame::truss::{bar_forces, bar_forces_imposed, truss_solve, truss_solve_imposed};
use ricemath_frame::{Error, Float, work_len};

fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn parse<T: Float>(s: &str) -> (common::Data<T>, Vec<T>, Vec<T>) {
    let g: Vec<Vec<T>> = s.split(';').map(numbers).collect();
    let n = g[0].len() / 2;
    let mut a = [0, 0, n, g[1].len() / 4, n, n]
        .map(|i| T::from_f64(i.to_string().parse().unwrap()))
        .to_vec();
    a.extend(g[0].iter().chain(&g[1]));
    for i in 0..n {
        a.extend([
            T::from_f64(i.to_string().parse().unwrap()),
            g[2][2 * i],
            g[2][2 * i + 1],
            g[3][2 * i],
            g[3][2 * i + 1],
        ]);
    }
    for i in 0..n {
        a.extend([
            T::from_f64(i.to_string().parse().unwrap()),
            g[4][2 * i],
            g[4][2 * i + 1],
        ]);
    }
    (common::truss(&a), g[5].clone(), g[6].clone())
}
#[test]
fn generated_bounds_errors_and_zero_equivalence() {
    replay::<f64>(include_str!("data/truss_imposed.tsv"));
    replay::<f32>(include_str!("data/truss_imposed_f32.tsv"));
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    let first = text.lines().find(|l| !l.starts_with('#')).unwrap();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let (mut data, mut strain, mut prescribed) = parse::<T>(if c[3] == "-" {
            c[2]
        } else {
            first.split('\t').nth(2).unwrap()
        });
        let z = T::ZERO;
        let (mut w, mut u, mut r, mut f) = (
            vec![z; work_len(data.nodes.len() * 2)],
            vec![z; data.nodes.len() * 2],
            vec![z; data.nodes.len() * 2],
            vec![z; data.bars.len()],
        );
        match c[3] {
            "strain" => strain.clear(),
            "prescribed" => prescribed[0] = T::from_f64(f64::INFINITY),
            "nonfixed" => data.supports[0].fix[0] = false,
            "Unstable" => data.supports.clear(),
            "-" => {}
            _ => panic!("unknown error row"),
        }
        let t = data.truss();
        let result = truss_solve_imposed(&t, &strain, &prescribed, &mut w, &mut u, &mut r);
        if c[3] != "-" {
            assert!(match result {
                Err(Error::Unstable { dof: 0 }) => c[3] == "Unstable",
                Err(Error::InvalidInput { name, .. }) =>
                    name == if c[3] == "nonfixed" {
                        "prescribed"
                    } else {
                        c[3]
                    },
                _ => false,
            });
            counts[1] += 1;
            continue;
        }
        result.unwrap();
        bar_forces_imposed(&t, &strain, &u, &mut f).unwrap();
        let y: Vec<_> = u.iter().chain(&r).chain(&f).map(|v| v.to_f64()).collect();
        let (o, scale, x) = (
            numbers::<f64>(c[4]),
            numbers::<f64>(c[5]),
            numbers::<f64>(c[7]),
        );
        let k = c[6].parse::<f64>().unwrap();
        assert_eq!(y.len(), o.len());
        for i in 0..y.len() {
            assert!(
                (y[i] - o[i]).abs() <= k * T::EPSILON.to_f64() * scale[i],
                "{line}, entry {i}"
            );
            assert!((x[i] - o[i]).abs() <= 1e-9 * scale[i]);
        }
        let (mut old_u, mut old_r, mut old_f) = (u.clone(), r.clone(), f.clone());
        truss_solve(&t, &mut w, &mut old_u, &mut old_r).unwrap();
        bar_forces(&t, &old_u, &mut old_f).unwrap();
        strain.fill(z);
        prescribed.fill(z);
        truss_solve_imposed(&t, &strain, &prescribed, &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &strain, &u, &mut f).unwrap();
        for (a, b) in u
            .iter()
            .chain(&r)
            .chain(&f)
            .zip(old_u.iter().chain(&old_r).chain(&old_f))
        {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        counts[0] += 1;
    }
    assert_eq!(counts, [8, 4]);
    // Reuse the shared replay to cover legacy errors and keep all shared decoders exercised.
    common::replay::<T, _>("truss_solve", |a| {
        let d = common::truss(a);
        let t = d.truss();
        let n = t.dofs();
        let (mut w, mut u, mut r) = (
            vec![T::ZERO; work_len(n)],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
        );
        truss_solve(&t, &mut w, &mut u, &mut r).map(|()| common::pick(&d, &u, &r))
    });
    let (mut d, _, _) = parse::<T>(first.split('\t').nth(2).unwrap());
    d.loads.clear();
    d.bars[0].e = T::from_f64(8.0);
    d.bars[0].area = T::TWO;
    let (mut w, mut u, mut r, mut f) = ([T::ZERO; 20], [T::ZERO; 4], [T::ZERO; 4], [T::ZERO]);
    for fixed in [true, false] {
        d.supports[1].fix[0] = fixed;
        let t = d.truss();
        truss_solve_imposed(
            &t,
            &[T::from_f64(0.125)],
            &[T::ZERO; 4],
            &mut w,
            &mut u,
            &mut r,
        )
        .unwrap();
        bar_forces_imposed(&t, &[T::from_f64(0.125)], &u, &mut f).unwrap();
        assert_eq!(f[0], if fixed { -T::TWO } else { T::ZERO });
        let p = [
            T::from_f64(0.0625),
            T::ZERO,
            if fixed { T::from_f64(0.0625) } else { T::ZERO },
            T::ZERO,
        ];
        truss_solve_imposed(&t, &[T::ZERO], &p, &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &[T::ZERO], &u, &mut f).unwrap();
        assert_eq!(u, [p[0], T::ZERO, p[0], T::ZERO]);
        assert_eq!(f, [T::ZERO]);
    }
}
