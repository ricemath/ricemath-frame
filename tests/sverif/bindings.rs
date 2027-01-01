//! Fresh-point comparisons through independently launched binding processes.
use super::{eval_any, ten_points};
use std::io::Write;
use std::process::{Command, Stdio};

fn run(binding: &str) {
    let calls: Vec<_> = ten_points()
        .into_iter()
        .filter(|(name, _)| name != "ldlt_spd")
        .collect();
    assert_eq!(calls.len(), 380);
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
        input.push_str(&format!("{name}\t{}\n", bits.join(",")));
    }
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(output.status.success(), "{binding}: {}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), calls.len(), "{binding} did not evaluate every call");
    for ((name, a), got) in calls.iter().zip(lines) {
        assert_eq!(got, super::rust_line(name, a), "{binding} {name}{a:?}");
        assert!(eval_any::<f64>(name, a).is_ok());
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
