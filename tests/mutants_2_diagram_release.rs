//! Regression tests for load boundaries and global stiffness signs.

use ricemath_frame::diagram::{
    LinearLoad, section_deflection_couple, section_deflection_linear, section_deflection_point,
};
use ricemath_frame::release::timoshenko_global_stiffness;
use ricemath_frame::{Error, Float};

#[test]
fn displacement_inputs_precede_invalid_loads() {
    // Given invalid displacement inputs and loads, validation reports the displacement first.
    for (d, e, i, name) in [
        ([f64::NAN; 6], 0.0, 0.0, "d"),
        ([0.0; 6], 0.0, 0.0, "e"),
        ([0.0; 6], 1.0, 0.0, "i"),
    ] {
        let load = LinearLoad {
            w1: f64::NAN,
            w2: 1.0,
            a: 0.0,
            b: 1.0,
        };
        for result in [
            section_deflection_point(d, e, i, f64::NAN, 0.0, 4.0, 2.0),
            section_deflection_couple(d, e, i, f64::NAN, 0.0, 4.0, 2.0),
            section_deflection_linear(d, e, i, load, 4.0, 2.0),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        }
    }
}

fn post_load_deflection<T: Float>() {
    // Given v'''' = 2 + 3*(x-1) on [1,2] and zero elsewhere, with EI=1,
    // integrating four times and imposing v(0)=v'(0)=v(4)=v'(4)=0 gives
    // v(3)=115/256 and v(7/2)=4223/30720. These are exact rational results.
    let load = LinearLoad {
        w1: T::TWO,
        w2: T::from_f64(5.0),
        a: T::ONE,
        b: T::TWO,
    };
    for (station, numerator, denominator) in [(3.0, 115.0, 256.0), (3.5, 4223.0, 30720.0)] {
        let got = section_deflection_linear(
            [T::ZERO; 6],
            T::ONE,
            T::ONE,
            load,
            T::from_f64(4.0),
            T::from_f64(station),
        )
        .unwrap();
        let want = numerator / denominator;
        assert!((got[1].to_f64() - want).abs() < 256.0 * T::EPSILON.to_f64());
        assert_eq!(got[0].to_f64().to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn partial_linear_load_deflects_after_its_end() {
    post_load_deflection::<f64>();
    post_load_deflection::<f32>();
}

#[test]
fn start_displacement_skips_unneeded_overflowing_slope() {
    // Given a finite load on a subnormal interval, the unloaded end still has zero displacement.
    let load = LinearLoad {
        w1: -1.0_f64,
        w2: 1.0,
        a: 0.0,
        b: f64::MIN_POSITIVE / 16.0,
    };
    let got = section_deflection_linear([0.0; 6], 1.0, 1.0, load, 4.0, 0.0).unwrap();
    assert_eq!(got.map(f64::to_bits), [0.0_f64.to_bits(); 2]);
}

#[test]
fn loaded_end_displacements_preserve_bits() {
    // Given prescribed end displacements, evaluating either end returns those values exactly.
    let d = [2.0_f64, 0.25, -0.3, 3.0, -0.125, 0.7];
    for (x, want) in [(0.0, [d[0], d[1]]), (4.0, [d[3], d[4]])] {
        for a in [0.1, 0.7, 1.3, 2.9, 3.9] {
            for result in [
                section_deflection_point(d, 0.3, 0.7, 13.7, a, 4.0, x),
                section_deflection_couple(d, 0.3, 0.7, 13.7, a, 4.0, x),
            ] {
                let got = result.unwrap();
                assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
            }
        }
    }
}

fn translation_nullspace<T: Float>() {
    // Given a rotated member, translating both nodes equally produces no member forces.
    // Oblique directions make every translation/rotation coupling nonzero.
    for end in [[3.0, 4.0], [-3.0, 4.0], [3.0, -4.0]] {
        let k = timoshenko_global_stiffness(
            T::from_f64(8.0),
            T::from_f64(3.0),
            T::TWO,
            T::ONE,
            T::from_f64(0.5),
            [T::ZERO; 2],
            end.map(T::from_f64),
        )
        .unwrap();
        for (r, row) in k.iter().enumerate() {
            for (c, entry) in row.iter().enumerate() {
                assert!((*entry - k[c][r]).abs().to_f64() < 16.0 * T::EPSILON.to_f64());
            }
            for axis in [0, 1] {
                assert!((row[axis] + row[axis + 3]).abs().to_f64() < 16.0 * T::EPSILON.to_f64());
            }
        }
    }
}

#[test]
fn rotated_stiffness_is_symmetric_and_annihilates_translations() {
    translation_nullspace::<f64>();
    translation_nullspace::<f32>();
}
