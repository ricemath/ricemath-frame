//! Given/When/Then: the derivatives of the `_propagate` forms agree with the mpmath values of
//! `tests/data/uncertain_reference.tsv` and `uncertain_reference_scope.tsv` (made by `tools/oracle/uncertain_reference.py`).

use ricemath_frame::diagram::{section_deflection_propagate, section_forces_propagate};
use ricemath_frame::element::{
    frame_global_stiffness_propagate, frame_local_stiffness_propagate,
    truss_global_stiffness_propagate,
};
use ricemath_frame::fixed_end::{
    fef_couple_propagate, fef_partial_uniform_propagate, fef_point_propagate, fef_uniform_propagate,
};
use ricemath_frame::model::Release;
use ricemath_frame::projection::{local_load_propagate, projected_load_propagate};
use ricemath_frame::release::released_fixed_end_propagate;
use ricemath_frame::varying::{
    fef_axial_point_propagate, fef_axial_uniform_propagate, fef_linear_propagate,
};

fn gradient(name: &str, x: &[f64]) -> Vec<Vec<f64>> {
    macro_rules! run {
        ($f:ident, $n:literal) => {{
            let v: [f64; $n] = x.try_into().unwrap();
            let p = $f(v, [0.0; $n], None).unwrap();
            p.gradient.iter().map(|g| g.to_vec()).collect()
        }};
    }
    match name {
        "fef_uniform" => run!(fef_uniform_propagate, 2),
        "fef_partial_uniform" => run!(fef_partial_uniform_propagate, 4),
        "fef_point" => run!(fef_point_propagate, 3),
        "fef_couple" => run!(fef_couple_propagate, 3),
        "fef_linear" => run!(fef_linear_propagate, 5),
        "fef_axial_uniform" => run!(fef_axial_uniform_propagate, 2),
        "fef_axial_point" => run!(fef_axial_point_propagate, 3),
        "frame_local_stiffness" => run!(frame_local_stiffness_propagate, 4),
        "frame_global_stiffness" => run!(frame_global_stiffness_propagate, 7),
        "truss_global_stiffness" => run!(truss_global_stiffness_propagate, 6),
        "local_load" => run!(local_load_propagate, 6),
        "projected_load" => run!(projected_load_propagate, 5),
        "section_forces" => run!(section_forces_propagate, 10),
        "section_deflection" => run!(section_deflection_propagate, 11),
        "released_fixed_end" => {
            let v: [f64; 7] = x.try_into().unwrap();
            let p = released_fixed_end_propagate(v, [0.0; 7], None, Release::Start).unwrap();
            p.gradient.iter().map(|g| g.to_vec()).collect()
        }
        other => panic!("no function {other}"),
    }
}

// Given each function of the reference file, when its gradient is replayed, then every derivative
// has relative error at most 1e-9 (an exact zero must be zero within 1e-12).
#[test]
fn derivatives_agree_with_mpmath() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    let mut text = std::fs::read_to_string(format!("{dir}uncertain_reference.tsv")).unwrap();
    text.push_str(&std::fs::read_to_string(format!("{dir}uncertain_reference_scope.tsv")).unwrap());
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = f[1].split(',').map(|v| v.parse().unwrap()).collect();
        let (o, i): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let want: f64 = f[4].parse().unwrap();
        let got = gradient(f[0], &x)[o][i];
        let ok = if want == 0.0 {
            got.abs() <= 1e-12
        } else {
            ((got - want) / want).abs() <= 1e-9
        };
        assert!(ok, "{} {:?} out {o} in {i}: {got} vs {want}", f[0], x);
        rows += 1;
    }
    assert!(rows > 500);
}
