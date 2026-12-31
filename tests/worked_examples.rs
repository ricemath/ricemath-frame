//! Checks the worked examples against the public functions and printed results.

const PAGE: &str = include_str!("../docs/pages/examples.md");

#[test]
fn worked_examples_show_expected_results() {
    use ricemath_frame::{fef_uniform, frame_local_stiffness, section_forces};

    let stiffness = frame_local_stiffness(200_000.0_f64, 0.01, 0.00008, 4.0).unwrap();
    let stiffness_text = format!(
        "axial {:.1}, shear {:.1}, turn {:.1}",
        stiffness[0][0], stiffness[1][1], stiffness[2][2]
    );
    let load_text = format!("{:.3?}", fef_uniform(-10.0_f64, 6.0).unwrap());
    let q = [0.0_f64, 10.0, 20.0, 0.0, -10.0, 0.0];
    let section_text = format!("{:.3?}", section_forces(q, 0.0, 0.0, 2.0, 1.0).unwrap());

    for text in [&stiffness_text, &load_text, &section_text] {
        assert!(PAGE.contains(text), "worked example output differs: {text}");
    }
    for code in [
        "frame_local_stiffness(200_000.0_f64, 0.01, 0.00008, 4.0)",
        "fef_uniform(-10.0_f64, 6.0)",
        "section_forces(q, 0.0, 0.0, 2.0, 1.0)",
    ] {
        assert!(
            PAGE.contains(code),
            "worked example code is missing: {code}"
        );
    }
    assert_eq!(PAGE.matches("```python\n").count(), 3);
    assert_eq!(PAGE.matches("```rust\n").count(), 3);
}
