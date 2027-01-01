//! Number forms preserve plain results and validate exact inputs; the exact input numbers through the
//! public types, and the tool that writes the `_f32` and `_ratio` forms.

use ricemath_frame::{Error, ExactNumber, Fraction, fef_uniform, fef_uniform_ratio};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// Given integer and ratio loads, when evaluated, then the plain result is preserved bit for bit.
#[test]
fn integer_widths_and_ratios_preserve_plain_bits() {
    let expected = fef_uniform(-3.0_f64, 4.0).unwrap();
    for actual in [
        fef_uniform_ratio(-3_i32, 4_i32).unwrap(),
        fef_uniform_ratio(-3_i64, 4_i64).unwrap(),
        fef_uniform_ratio((-9_i64, 3_i64), (8_i64, 2_i64)).unwrap(),
    ] {
        assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
    }
}

// Given invalid exact inputs, when converted, then the call rejects them before calculation.
#[test]
fn invalid_ratios_and_unrepresentable_integers_are_rejected() {
    assert!(matches!(
        fef_uniform_ratio((1_i64, 0_i64), 4_i32),
        Err(Error::InvalidInput { name: "w", .. })
    ));
    assert!(matches!(
        fef_uniform_ratio(9_007_199_254_740_993_i64, 4_i32),
        Err(Error::InvalidInput { name: "w", .. })
    ));
    assert!(fef_uniform_ratio(1_i32, 0_i32).is_err());
}

// Given rational amplification inputs, when evaluated, then the result is an exact Fraction.
#[test]
fn amplification_has_exact_fraction_output() {
    let result =
        ricemath_frame::frame3d::amplify_p_delta_af_ratio((1_i64, 3_i64), 1_i64, 3_i64).unwrap();
    let expected = Fraction::new(1, 2).unwrap();
    assert_eq!(result, expected);
    assert!(ricemath_frame::frame3d::amplify_p_delta_af_ratio(1_i32, 3_i32, 3_i32).is_err());
}

// Given integers and exact pairs, when converted to f64, then only values that f64 holds are accepted.
#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

// Given a new public function with no list line, when the check runs, then it names the function.
#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The python3 check is in this test: no shared helper module exists for it.
    let python = Command::new("python3").arg("--version").output();
    if !here.join("tools").is_dir() || python.is_err() {
        println!("number forms check: skipped, tools/ or python3 is absent");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
