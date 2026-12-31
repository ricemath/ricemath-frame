//! Checks that README.md, the crate page on crates.io, is written for Rust users.

mod generated_forms;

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

// Given the head, when README.md is read, then the next paragraph tells what the crate gives.
#[test]
fn readme_introduction_describes_the_crate() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"))
        .unwrap_or_default();
    assert!(README.lines().nth(1).is_some_and(str::is_empty));
    assert!(
        README
            .lines()
            .nth(2)
            .is_some_and(|l| l.starts_with("**Languages:**"))
    );
    assert!(!intro.starts_with('#'), "the introduction is missing");
    assert!(intro.contains("tells you"), "the introduction: {intro}");
}

// Given the head, when the headings are read, then the sections come in the order of the page plan.
#[test]
fn readme_main_headings_in_order() {
    let mut last = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let position = heading_position(heading).unwrap_or_else(|| panic!("{heading}"));
        assert!(position > last, "{heading} is out of order");
        last = position;
    }
    let add = README
        .find("cargo add ricemath-frame")
        .expect("cargo add line");
    let install = heading_position("## Install").unwrap_or_default();
    let quick = heading_position("## Quick start").unwrap_or_default();
    assert!(
        install < add && add < quick,
        "cargo add must be under Install"
    );
}

// Given the head, when the start is read, then the Languages line and the description come before Install.
#[test]
fn readme_languages_line_and_description_before_install() {
    let install = heading_position("## Install").unwrap_or_default();
    let head = &README[..install];
    let languages = head.find("**Languages:** ").expect("Languages line");
    let description = head
        .find("This library tells you how")
        .expect("description");
    assert!(languages < description, "the Languages line comes first");
}

// Given the head, when the page is read, then it has dated release notes and the footer.
#[test]
fn readme_has_release_notes_and_footer() {
    let notes = README
        .split("## Release notes")
        .nth(1)
        .expect("release notes");
    assert!(notes.contains("Rust 0.1.1 (2026-12-08)") && notes.contains("Rust 0.1.0 (2026-12-08)"));
    assert!(README.contains("**[justanyone.com](https://justanyone.com)**"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(
        !README.contains("Other languages"),
        "the Languages line replaces this section"
    );
}

// Given the root exports, when README.md is read, then each function has a section with all the parts.
#[test]
fn readme_each_function_has_all_parts() {
    let root = include_str!("../src/lib.rs");
    let generated = generated_forms::names();
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit('{').next().unwrap_or_default();
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            if name.contains("::") {
                continue;
            }
            if !name.starts_with(char::is_lowercase) {
                continue;
            }
            // Generated forms inherit the documentation of their plain function.
            if generated.contains(name) {
                continue;
            }
            count += 1;
            let section = README
                .split(&format!("\n### `{name}`\n"))
                .nth(1)
                .unwrap_or_else(|| panic!("no section for {name}"))
                .split("\n## ")
                .next()
                .unwrap_or_default()
                .split("\n### ")
                .next()
                .unwrap_or_default();
            for part in [
                "**In plain words:**",
                "- **Call:**",
                "- **Inputs:**",
                "- **Inputs:**\n\n- ",
                "- **Result:**",
                "- **Errors:**",
                "- **Example:**",
                "```text\n",
                "- **Method:**",
            ] {
                assert!(section.contains(part), "{name}: missing {part}");
            }
        }
    }
    assert!(count >= 21, "too few functions: {count}");
}

// Given the head, when the links are read, then each one is absolute or points inside the page.
#[test]
fn readme_links_are_absolute() {
    for part in README.split("```").step_by(2) {
        for rest in part.split("](").skip(1) {
            let target = rest.split(')').next().unwrap_or_default();
            assert!(
                target.starts_with('#')
                    || target.starts_with("https://github.com/ricemath/ricemath-frame/")
                    || target.starts_with("https://justanyone.com")
                    || target.starts_with("https://docs.rs/ricemath-frame"),
                "link is not absolute: {target}"
            );
        }
    }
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
        "not yet published",
        "fixture",
        "route O",
        "route X",
        "PLAN.md",
        "mutants",
        "lint standard",
    ] {
        assert!(!README.contains(banned), "README.md contains {banned:?}");
    }
}
