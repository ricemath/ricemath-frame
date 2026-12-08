//! Checks that README.md, the crate page on crates.io, is written for Rust users.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.lines() {
        if line == heading {
            return Some(offset);
        }
        offset += line.len() + 1;
    }
    None
}

// Given the head, when README.md is read, then the first line is the crate name only.
#[test]
fn readme_starts_with_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-frame"));
}

// Given the head, when README.md is read, then the next paragraph describes what the crate calculates.
#[test]
fn readme_introduction_describes_the_crate() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    assert!(!intro.starts_with('#'), "the introduction is missing");
    assert!(intro.contains("calculates"), "the introduction: {intro}");
}

// Given the head, when the headings are read, then Install, Example and Citations come in this order.
#[test]
fn readme_main_headings_in_order() {
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "Install must come before Example");
    assert!(example < citations, "Example must come before Citations");
    let add = README
        .find("cargo add ricemath-frame")
        .expect("cargo add line");
    assert!(
        install < add && add < example,
        "cargo add must be under Install"
    );
}

// Given the head, when README.md is searched, then it has no text about the work on the repository.
#[test]
fn readme_has_no_factory_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README.md contains {banned:?}");
    }
}

// Given the head, when Other languages exists, then it comes after Example and each language has a header.
#[test]
fn readme_other_languages_after_example() {
    let Some(other) = heading_position("## Other languages") else {
        return;
    };
    let example = heading_position("## Example").expect("## Example");
    assert!(example < other, "Other languages must come after Example");
    let section = README[other..].split("\n## ").next().unwrap_or_default();
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let body = section
            .split(&format!("\n{header}\n"))
            .nth(1)
            .unwrap_or_else(|| panic!("missing {header}"))
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header}: no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header}: no link to {document}"
        );
    }
}
