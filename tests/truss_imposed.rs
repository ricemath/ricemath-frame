//! Given imposed strains and settlements, verify both precisions against independent mechanics.
use ricemath_frame::truss::{bar_forces, bar_forces_imposed, truss_solve, truss_solve_imposed};
use ricemath_frame::{Bar, Error, Float, NodalLoad, Support, Truss, work_len};

#[test]
fn imposed_properties() {
    properties::<f64>();
    properties::<f32>();
}
fn properties<T: Float>() {
    let z = T::ZERO;
    let nodes = [[z, z], [T::from_f64(4.0), z]];
    let bars = [Bar {
        start: 0,
        end: 1,
        e: T::from_f64(8.0),
        area: T::TWO,
    }];
    let mut supports = [
        Support {
            node: 0,
            fix: [true, true, false],
            spring: [z; 3],
        },
        Support {
            node: 1,
            fix: [true, true, false],
            spring: [z; 3],
        },
    ];
    let mut u = [z; 4];
    let mut r = u;
    let mut w = [z; 20];
    let mut f = [z];
    let strain = [T::from_f64(0.125)];
    for fixed_end in [true, false] {
        supports[1].fix[0] = fixed_end;
        let t = Truss {
            nodes: &nodes,
            bars: &bars,
            supports: &supports,
            loads: &[],
        };
        truss_solve_imposed(&t, &strain, &[z; 4], &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &strain, &u, &mut f).unwrap();
        assert_eq!(f[0], if fixed_end { -T::TWO } else { z });
        assert_eq!(r[0], -f[0]);
        let settlement = [T::from_f64(0.0625), z, T::from_f64(0.0625), z];
        supports[1].fix[0] = true;
        let t = Truss {
            nodes: &nodes,
            bars: &bars,
            supports: &supports,
            loads: &[],
        };
        truss_solve_imposed(&t, &[z], &settlement, &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &[z], &u, &mut f).unwrap();
        assert_eq!(u, settlement);
        assert_eq!(f, [z]);
    }
}

struct Case<T> {
    nodes: Vec<[T; 2]>,
    bars: Vec<Bar<T>>,
    supports: Vec<Support<T>>,
    loads: Vec<NodalLoad<T>>,
    strain: Vec<T>,
    prescribed: Vec<T>,
}
impl<T: Float> Case<T> {
    fn parse(text: &str) -> Self {
        let fields: Vec<Vec<&str>> = text.split(';').map(|s| s.split(',').collect()).collect();
        let value = |s: &str| T::from_f64(s.parse().unwrap());
        let index = |s: &str| s.split('.').next().unwrap().parse::<usize>().unwrap();
        Self {
            nodes: fields[0]
                .chunks(2)
                .map(|v| [value(v[0]), value(v[1])])
                .collect(),
            bars: fields[1]
                .chunks(4)
                .map(|v| Bar {
                    start: index(v[0]),
                    end: index(v[1]),
                    e: value(v[2]),
                    area: value(v[3]),
                })
                .collect(),
            supports: fields[2]
                .chunks(2)
                .zip(fields[3].chunks(2))
                .enumerate()
                .map(|(node, (f, k))| Support {
                    node,
                    fix: [value(f[0]) != T::ZERO, value(f[1]) != T::ZERO, false],
                    spring: [value(k[0]), value(k[1]), T::ZERO],
                })
                .collect(),
            loads: fields[4]
                .chunks(2)
                .enumerate()
                .map(|(node, f)| NodalLoad {
                    node,
                    force: [value(f[0]), value(f[1]), T::ZERO],
                })
                .collect(),
            strain: fields[5].iter().map(|s| value(s)).collect(),
            prescribed: fields[6].iter().map(|s| value(s)).collect(),
        }
    }
    fn model(&self) -> Truss<'_, T> {
        Truss {
            nodes: &self.nodes,
            bars: &self.bars,
            supports: &self.supports,
            loads: &self.loads,
        }
    }
}
#[test]
fn generated_bounds_errors_and_zero_equivalence() {
    replay::<f64>(include_str!("data/truss_imposed.tsv"));
    replay::<f32>(include_str!("data/truss_imposed_f32.tsv"));
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[3] != "-" {
            errors::<T>(fields[3]);
            counts[2] += 1;
            continue;
        }
        let case = Case::<T>::parse(fields[2]);
        let t = case.model();
        let (mut w, mut u, mut r, mut f) = (
            vec![T::ZERO; work_len(t.dofs())],
            vec![T::ZERO; t.dofs()],
            vec![T::ZERO; t.dofs()],
            vec![T::ZERO; t.bars.len()],
        );
        truss_solve_imposed(&t, &case.strain, &case.prescribed, &mut w, &mut u, &mut r).unwrap();
        bar_forces_imposed(&t, &case.strain, &u, &mut f).unwrap();
        let y: Vec<_> = u.iter().chain(&r).chain(&f).map(|v| v.to_f64()).collect();
        let numbers = |s: &str| {
            s.split(',')
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };
        let (oracle, scale, x) = (numbers(fields[4]), numbers(fields[5]), numbers(fields[7]));
        let k: f64 = fields[6].parse().unwrap();
        assert_eq!(y.len(), oracle.len());
        for i in 0..y.len() {
            assert!(
                (y[i] - oracle[i]).abs() <= k * T::EPSILON.to_f64() * scale[i],
                "{} case {} entry {i}: {} versus {}, scale {}, k {k}",
                fields[0],
                fields[1],
                y[i],
                oracle[i],
                scale[i]
            );
            assert!((x[i] - oracle[i]).abs() <= 1e-9 * scale[i]);
        }
        let (mut old_u, mut old_r, mut old_f) = (u.clone(), r.clone(), f.clone());
        truss_solve(&t, &mut w, &mut old_u, &mut old_r).unwrap();
        bar_forces(&t, &old_u, &mut old_f).unwrap();
        truss_solve_imposed(
            &t,
            &vec![T::ZERO; f.len()],
            &vec![T::ZERO; u.len()],
            &mut w,
            &mut u,
            &mut r,
        )
        .unwrap();
        bar_forces_imposed(&t, &vec![T::ZERO; f.len()], &u, &mut f).unwrap();
        for (a, b) in u
            .iter()
            .chain(&r)
            .chain(&f)
            .zip(old_u.iter().chain(&old_r).chain(&old_f))
        {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        counts[usize::from(fields[0] == "bar_forces_imposed")] += 1;
    }
    assert_eq!(counts, [8, 8, 4]);
}
fn errors<T: Float>(fault: &str) {
    let z = T::ZERO;
    let supports = [Support {
        node: 0,
        fix: [true, false, false],
        spring: [z, T::ONE, z],
    }];
    let t = Truss {
        nodes: &[[z, z]],
        bars: &[],
        supports: &supports,
        loads: &[],
    };
    let (mut w, mut u, mut r) = ([z; 6], [z; 2], [z; 2]);
    let mut prescribed = [z; 2];
    let mut strain = vec![];
    match fault {
        "strain" => strain.push(T::ONE),
        "prescribed" => prescribed[0] = T::from_f64(f64::INFINITY),
        "nonfixed" => prescribed[1] = T::ONE,
        "Unstable" => {}
        _ => panic!("unknown fault"),
    }
    let t = if fault == "Unstable" {
        Truss { supports: &[], ..t }
    } else {
        t
    };
    let result = truss_solve_imposed(&t, &strain, &prescribed, &mut w, &mut u, &mut r);
    if fault == "Unstable" {
        assert_eq!(result, Err(Error::Unstable { dof: 0 }));
    } else {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == if fault == "nonfixed" { "prescribed" } else { fault })
        );
    }
}

#[test]
fn invalid_inputs_follow_signature_order() {
    let t = Truss {
        nodes: &[[0.0_f64, 0.0]],
        bars: &[],
        supports: &[],
        loads: &[],
    };
    let (mut w, mut u, mut r) = ([0.0; 6], [0.0; 2], [0.0; 2]);
    let error = |result: Result<(), Error>, expected| {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    };
    error(
        truss_solve_imposed(&t, &[f64::NAN], &[], &mut [], &mut [], &mut []),
        "strain",
    );
    error(
        truss_solve_imposed(&t, &[], &[], &mut [], &mut [], &mut []),
        "prescribed",
    );
    error(
        truss_solve_imposed(&t, &[], &[0.0; 2], &mut [], &mut [], &mut []),
        "work",
    );
    error(
        truss_solve_imposed(&t, &[], &[0.0; 2], &mut w, &mut [], &mut []),
        "disp",
    );
    error(
        truss_solve_imposed(&t, &[], &[0.0; 2], &mut w, &mut u, &mut []),
        "react",
    );
    error(bar_forces_imposed(&t, &[], &[], &mut []), "disp");
    error(bar_forces_imposed(&t, &[], &u, &mut [0.0]), "out");
    let bars = [Bar {
        start: 0,
        end: 1,
        e: 8.0,
        area: 2.0,
    }];
    let t = Truss {
        nodes: &[[0.0, 0.0], [4.0, 0.0]],
        bars: &bars,
        ..t
    };
    error(bar_forces_imposed(&t, &[f64::NAN], &[], &mut []), "strain");
    error(
        truss_solve_imposed(&t, &[f64::INFINITY], &[], &mut w, &mut u, &mut r),
        "strain",
    );
    assert!(matches!(
        bar_forces_imposed(&t, &[f64::MAX], &[0.0; 4], &mut [0.0]),
        Err(Error::NoValue { .. })
    ));
}
