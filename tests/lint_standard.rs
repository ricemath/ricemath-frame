//! Given/When/Then acceptance tests for lint standard v1.

mod outside_program;
use std::path::Path;
use std::process::{Command, Output};

fn checker(arguments: &[&str]) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py"))
        .args(arguments)
        .output()
        .unwrap()
}

fn exceptions(source: &str) -> String {
    let output = Command::new("python3")
        .args(["-I", "-c"])
        .arg(
            "import runpy, sys\n\
             checker = runpy.run_path(sys.argv[1])\n\
             faults = []\n\
             print(checker['rust_exceptions'](sys.argv[2], 'src/probe.rs', faults))\n\
             print('\\n'.join(faults), end='')\n",
        )
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py"))
        .arg(source)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

// Given the repository, when checked, then fixed configs and both baselines agree.
#[test]
fn repository_matches_standard_and_gate_runs_all_languages() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(status.success());
    let output = checker(&[]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("lint standard v1: ok, ")
    );
    let gate = include_str!("../tools/gate.sh");
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")), "{step}");
    }
    assert!(gate.contains("python3 -I tools/lint/check_lints.py --self-test"));
    assert!(gate.contains("cmp target/validation-report.json docs/validation-report.json"));
}

// Given a valid copy, when mutated, then allow, weakened tables and unlisted expects fail.
#[test]
fn self_test_rejects_each_regression() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let output = checker(&["--self-test"]);
    assert!(output.status.success(), "{output:?}");
}

// Given Rust attributes, when scanned, then conditional bans and per-lint counts apply.
#[test]
fn counts_lints_and_rejects_missing_reasons_and_conditional_allow() {
    if !outside_program::program_starts("python3") {
        return;
    }
    assert_eq!(
        exceptions("#[cfg_attr(test, expect(dead_code, unused_imports, reason = \"test\"))]"),
        "2\n"
    );
    assert!(
        exceptions("#[cfg_attr(test, allow(dead_code))]").contains("allow attribute is forbidden")
    );
    // `concat!` keeps the probe attributes out of text searches for real suppressions.
    assert!(
        exceptions(concat!("#", "[expect(dead_code)]"))
            .contains("expect attribute needs a reason string")
    );
    assert_eq!(
        exceptions("// #[allow(dead_code)]\nconst S: &str = \"#[allow(dead_code)]\";"),
        "0\n"
    );
}

// Given descriptive attribute strings, when scanned, then their words are not lint attributes.
#[test]
fn ignores_lint_words_inside_attribute_strings() {
    if !outside_program::program_starts("python3") {
        return;
    }
    assert_eq!(
        exceptions(concat!(
            "#",
            "[expect(dead_code, reason = \"replace allow(dead_code)\")]"
        )),
        "1\n"
    );
    assert_eq!(
        exceptions("#[doc = \"expect(dead_code) and allow(dead_code)\"]"),
        "0\n"
    );
    assert!(
        exceptions(concat!("#", "[expect(dead_code, /* reason = \"fake\" */)]"))
            .contains("expect attribute needs a reason string")
    );
}

// Given commented policy guards, when checked, then source text alone cannot satisfy the policy.
#[test]
fn commented_simd_guards_do_not_satisfy_policy() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c"])
        .arg(
            "import runpy, sys\n\
             from pathlib import Path\n\
             root = Path(sys.argv[1])\n\
             checker = runpy.run_path(str(root / 'tools/lint/check_lints.py'))\n\
             lib = (root / 'src/lib.rs').read_text()\n\
             assert all(checker['check_simd_policy'](root, lib.replace(guard, '//' + guard))\n\
                        for guard in (checker['SIMD_POLICY'], checker['SIMD_MODULE']))\n",
        )
        .arg(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
