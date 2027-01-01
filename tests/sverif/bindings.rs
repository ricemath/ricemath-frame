//! Fresh-point comparisons through independently launched binding processes.
use super::ten_points;
use std::io::Write;
use std::process::{Command, Stdio};

fn run(binding: &str) {
    let prerequisites = [
        "target/release/libricemath_frame_capi.so",
        "target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm",
        "target/matlab/ricemath_frame_mex.mex",
    ];
    if prerequisites
        .iter()
        .any(|p| !std::path::Path::new(p).is_file())
    {
        assert!(
            std::env::var_os("RICEMATH_SVERIF_BINDINGS").is_none(),
            "the binding gate requires the native, wasm and Octave artifacts"
        );
        eprintln!(
            "SKIPPED fresh bindings: build C, wasm and Octave artifacts; the binding gate reruns these tests"
        );
        return;
    }
    let mut calls: Vec<_> = ten_points()
        .into_iter()
        .filter(|(name, _)| name != "ldlt_spd")
        .collect();
    assert_eq!(calls.len(), 380);
    let frame_args = calls
        .iter()
        .find(|(n, _)| n == "frame_solve")
        .unwrap()
        .1
        .clone();
    calls.push(("frame_mechanism".into(), frame_args));
    for bad in [f64::NAN, 0.0] {
        calls.push(("fef_uniform".into(), vec![bad, 6.0]));
        calls.push(("fef_uniform".into(), vec![1.0, bad]));
        calls.push(("fef_point".into(), vec![bad, 1.0, 6.0]));
        calls.push(("frame_local_stiffness".into(), vec![bad, 1.0, 1.0, 1.0]));
    }
    let mut child = Command::new("timeout")
        .args(["45s", "python3", "-I", "tools/sverif/cross_run.py", binding])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binding runner starts");
    let mut input = String::new();
    for (name, a) in &calls {
        let bits: Vec<_> = a.iter().map(|v| v.to_bits().to_string()).collect();
        input.extend([name.as_str(), "\t", &bits.join(","), "\n"]);
    }
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(
        output.status.success(),
        "{binding}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(
        lines.len(),
        calls.len(),
        "{binding} did not evaluate every call"
    );
    for ((name, a), got) in calls.iter().zip(lines) {
        assert_eq!(got, super::rust_line(name, a), "{binding} {name}{a:?}");
    }
}

#[test]
fn python_all_spec_functions_match_fresh_core_bits() {
    run("python");
}

#[test]
fn c_all_spec_functions_match_fresh_core_bits() {
    run("c");
}

#[test]
fn go_all_spec_functions_match_fresh_core_bits() {
    run("go");
}

#[test]
fn perl_all_spec_functions_match_fresh_core_bits() {
    run("perl");
}

#[test]
fn node_all_spec_functions_match_fresh_core_bits() {
    run("node");
}

#[test]
fn excel_all_spec_functions_match_fresh_core_bits() {
    run("excel");
}

#[test]
fn octave_all_spec_functions_match_fresh_core_bits() {
    run("octave");
}

#[test]
fn python_runner_failure_is_not_reported_as_a_passing_comparison() {
    // Given a broken binding import, the old comparison must fail instead of silently skipping.
    if !super::outside_program::program_starts("python3") {
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "python_binding_gives_the_same_bits_as_the_crate_on_fresh_points",
            "--nocapture",
        ])
        .env(
            "RICEMATH_FRAME_LIB",
            "target/sverif-library-deliberately-missing.so",
        )
        .output()
        .unwrap();
    assert!(
        !output.status.success(),
        "a failed Python import was silently skipped"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("Python binding failed"));
}
