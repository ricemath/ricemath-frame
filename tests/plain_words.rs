//! Plain-word page contracts and the checker regression cases.

use std::{collections::BTreeSet, fs, path::Path, process::Command};

const FUNCTIONS: [&str; 17] = [
    "section_forces_point",
    "section_forces_linear",
    "section_forces_couple",
    "section_deflection_point",
    "section_deflection_couple",
    "section_deflection_linear",
    "frame_local_geometric_stiffness",
    "frame_global_geometric_stiffness",
    "frame_solve_with_axial",
    "frame_solve_p_delta",
    "frame_solve_prescribed",
    "timoshenko_local_stiffness",
    "timoshenko_global_stiffness",
    "spring_local_stiffness",
    "spring_fixed_end",
    "truss_solve_imposed",
    "bar_forces_imposed",
];

#[test]
fn plain_words_given_function_pages_when_read_then_all_seventeen_have_distinct_short_texts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Site documentation and tools are absent from the published package.
    if !root.join("tools/check_plain_words.py").is_file() {
        return;
    }
    let page = fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    let mut names = BTreeSet::new();
    let mut texts = BTreeSet::new();
    for section in page.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').unwrap();
        assert!(names.insert(name), "repeated heading: {name}");
        let text = body.trim().strip_prefix("**In plain words:** ").unwrap();
        assert!(!text.contains("\n\n"), "multiple paragraphs: {name}");
        assert!(text.split_whitespace().count() <= 45, "too long: {name}");
        assert!(texts.insert(text.to_lowercase()), "repeated text: {name}");
        let sentences: Vec<_> = text.split('.').filter(|s| !s.trim().is_empty()).collect();
        assert!((2..=3).contains(&sentences.len()), "sentence count: {name}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| text.starts_with(verb)),
            "opening verb: {name}"
        );
        assert!(
            sentences[1].trim().starts_with("Use it "),
            "use case: {name}"
        );
        assert!(
            text.chars().all(|c| c.is_ascii_alphabetic()
                || c.is_ascii_whitespace()
                || matches!(c, ',' | '.' | '\'')),
            "symbol or number: {name}"
        );
    }
    assert_eq!(names, FUNCTIONS.into_iter().collect());
}

#[test]
fn plain_words_given_missing_empty_copied_and_repeated_texts_when_checked_then_faults_are_detected()
{
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Site documentation and tools are absent from the published package.
    if !root.join("tools/check_plain_words.py").is_file() {
        return;
    }
    // The supplied checker runs its isolated negative cases before checking repository pages.
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("check_plain_words: ok,"));
}

#[test]
fn plain_words_given_gate_parts_when_loaded_then_plain_words_checker_is_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Site documentation and tools are absent from the published package.
    if !root.join("tools/check_plain_words.py").is_file() {
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    let part = fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh")).unwrap();
    assert!(gate.contains("for part in tools/gate.d/[0-9][0-9]-*.sh; do"));
    assert!(gate.contains("(. \"./$part\")"));
    assert!(
        part.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
}
