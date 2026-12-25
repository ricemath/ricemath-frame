//! Checks the release 0.1.2 section of CHANGELOG.md.

const NOTES: &str = include_str!("../CHANGELOG.md");

fn section_of(heading: &str) -> &'static str {
    let start = NOTES.find(heading).expect("heading is present");
    let rest = &NOTES[start + heading.len()..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

#[test]
fn changelog_has_release_0_1_2_heading_with_entries() {
    let heading = "## Rust 0.1.2 and Python 0.1.2 (2026-12-14)\n";
    assert_eq!(NOTES.matches(heading).count(), 1);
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
fn changelog_has_one_unreleased_heading() {
    assert_eq!(NOTES.matches("## Unreleased").count(), 1);
}

#[test]
fn changelog_0_1_2_sits_before_0_1_1() {
    let at_012 = NOTES.find("## Rust 0.1.2 and Python 0.1.2").unwrap();
    let at_011 = NOTES.find("## Python 0.1.1 (2026-12-11)").unwrap();
    assert!(at_012 < at_011);
}
