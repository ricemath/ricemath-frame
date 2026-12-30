//! Checks the release 0.1.2 section of CHANGELOG.md.

/// Text of a joined file, from `tools/parts.py --show` (it works in a clone with no joined file).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn section_of(heading: &str) -> String {
    let notes = joined("CHANGELOG.md");
    let start = notes.find(heading).expect("heading is present");
    let rest = &notes[start + heading.len()..];
    match rest.find("\n## ") {
        Some(end) => rest[..end].to_string(),
        None => rest.to_string(),
    }
}

#[test]
fn changelog_has_release_0_1_2_heading_with_entries() {
    let heading = "## Rust 0.1.2 and Python 0.1.2 (2026-12-14)\n";
    assert_eq!(joined("CHANGELOG.md").matches(heading).count(), 1);
    let body = section_of(heading);
    assert!(body.contains("- New pages. Each function has a section in plain words"));
    assert!(body.contains("- No change to the functions or their results."));
}

#[test]
fn changelog_0_1_2_section_has_other_package_dates() {
    let body = section_of("## Rust 0.1.2 and Python 0.1.2 (2026-12-14)\n");
    for line in [
        "- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17",
        "- Go 0.1.2: 2026-12-17",
        "- Perl (CPAN) 0.1.2: 2026-12-17",
        "- C library archives 0.1.2: 2026-12-17",
    ] {
        assert!(body.contains(line), "missing {line}");
    }
}

#[test]
fn changelog_has_no_unreleased_heading() {
    assert_eq!(joined("CHANGELOG.md").matches("## Unreleased").count(), 0);
}

#[test]
fn changelog_0_1_2_sits_before_0_1_1() {
    let notes = joined("CHANGELOG.md");
    let at_012 = notes.find("## Rust 0.1.2 and Python 0.1.2").unwrap();
    let at_011 = notes.find("## Python 0.1.1 (2026-12-11)").unwrap();
    assert!(at_012 < at_011);
}
