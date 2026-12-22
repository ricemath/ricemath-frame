//! Checks that python/README.md, the package page on `PyPI`, is written for Python users.

mod outside_program;
use std::path::Path;
use std::process::Command;

const README: &str = include_str!("../python/README.md");
const PYPROJECT: &str = include_str!("../python/pyproject.toml");
const DOC: &str = include_str!("../docs/python.md");

fn heading_position(text: &str, heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.lines() {
        if line == heading {
            return Some(offset);
        }
        offset += line.len() + 1;
    }
    None
}

/// The body of the first fenced block with the given language that starts at or after `from`.
fn fenced_block(text: &str, language: &str, from: usize) -> Option<(String, usize)> {
    let fence = format!("```{language}\n");
    let start = text.get(from..)?.find(&fence)? + from + fence.len();
    let length = text.get(start..)?.find("```")?;
    Some((
        text.get(start..start + length)?.to_owned(),
        start + length + 3,
    ))
}

fn example_blocks() -> (String, String) {
    let from = heading_position(README, "### `fef_uniform`").expect("the fef_uniform section");
    let (code, after) = fenced_block(README, "python", from).expect("a ```python block");
    let (output, _) =
        fenced_block(README, "text", after).expect("a ```text block after the example");
    (code, output)
}

/// The two float arguments of the `fef_uniform(w, l)` call of the example.
fn example_arguments(code: &str) -> (f64, f64) {
    let call = "pf.fef_uniform(";
    let start = code.find(call).expect("the example calls fef_uniform") + call.len();
    let length = code
        .get(start..)
        .and_then(|rest| rest.find(')'))
        .expect("closing parenthesis");
    let arguments: Vec<f64> = code
        .get(start..start + length)
        .unwrap_or_default()
        .split(',')
        .map(|part| part.trim().parse().expect("a float argument"))
        .collect();
    assert_eq!(arguments.len(), 2, "fef_uniform takes w and l");
    (arguments[0], arguments[1])
}

// Given the head, when python/README.md is read, then the first line is the package name only.
#[test]
fn python_readme_starts_with_package_name() {
    assert_eq!(README.lines().next(), Some("# pyrmathframe"));
    let intro = README
        .lines()
        .skip(1)
        .find(|line| line.contains("tells you"))
        .unwrap_or_default();
    assert!(intro.contains("forces"), "the introduction: {intro}");
}

// Given the head, when the headings are read, then all eight sections come in the task order.
#[test]
fn python_readme_headings_in_order() {
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in headings {
        let position = heading_position(README, heading).unwrap_or_else(|| panic!("{heading}"));
        assert!(position > last, "{heading} is out of order");
        last = position;
    }
    let install = heading_position(README, "## Install").unwrap_or_default();
    let example = heading_position(README, "## Quick start").unwrap_or_default();
    let pip = README.find("pip install pyrmathframe").expect("pip line");
    assert!(
        install < pip && pip < example,
        "pip install must be under Install"
    );
    assert!(README.contains("`MIT OR Apache-2.0`"));
}

// Given the head, when the links of python/README.md are read, then each one is absolute or a link inside the page.
#[test]
fn python_readme_links_are_absolute() {
    let mut count = 0;
    for (index, _) in README.match_indices("](") {
        let target = README.get(index + 2..).unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {}",
            target.lines().next().unwrap_or_default()
        );
        count += 1;
    }
    assert!(count > 0, "the README has no link");
    assert!(!README.contains("http://"), "a link is not https");
}

// Given the head, when python/README.md is searched, then it has no text about the work on the repository.
#[test]
fn python_readme_has_no_factory_text() {
    for banned in ["factory-progress", "dev-0", "owner", "path/to/"] {
        assert!(
            !README.contains(banned),
            "python/README.md holds {banned:?}"
        );
    }
}

// Given the head, when the example output is compared with the Rust core, then it is the same text.
#[test]
fn python_readme_example_output_matches_rust_core() {
    let (code, output) = example_blocks();
    let (w, l) = example_arguments(&code);
    let values = ricemath_frame::fef_uniform(w, l).expect("fef_uniform of the example");
    let printed: Vec<String> = values
        .iter()
        .map(|value| format!("{:?}", (value * 1000.0).round() / 1000.0))
        .collect();
    assert_eq!(output, format!("[{}]\n", printed.join(", ")));
}

// Given a built C library, when python3 runs the README example, then it prints the README output.
#[test]
fn python_readme_example_runs() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = root.join("target/release/libricemath_frame_capi.so");
    if !library.is_file() {
        eprintln!(
            "python_readme_example_runs: no C library at target/release, only the Rust check ran"
        );
        return;
    }
    let (code, output) = example_blocks();
    let run = Command::new("python3")
        .arg("-c")
        .arg(&code)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_FRAME_LIB", &library)
        .current_dir(root)
        .output();
    let Ok(run) = run else {
        eprintln!("python_readme_example_runs: python3 is missing, only the Rust check ran");
        return;
    };
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), output);
}

// Given the head, when python/pyproject.toml is read, then the readme is the file and the urls are set.
#[test]
fn pyproject_uses_readme_file_and_urls() {
    assert!(PYPROJECT.contains("readme = \"README.md\""));
    assert!(
        !PYPROJECT.contains("[project.readme]"),
        "inline readme table remains"
    );
    assert!(
        !PYPROJECT.contains("text = \"\"\""),
        "inline readme text remains"
    );
    let urls = PYPROJECT.find("[project.urls]").expect("[project.urls]");
    let table = PYPROJECT.get(urls..).unwrap_or_default();
    let table = table
        .get(..table.find("\n\n").unwrap_or(table.len()))
        .unwrap_or_default();
    for key in [
        "Homepage = \"https://",
        "Documentation = \"https://",
        "Repository = \"https://",
        "Issues = \"https://",
    ] {
        assert!(table.contains(key), "[project.urls] has no {key}");
    }
    let description = PYPROJECT
        .lines()
        .find_map(|line| line.strip_prefix("description = \""))
        .expect("description");
    assert!(
        description.len() <= 121,
        "description is longer than 120 characters"
    );
}

// Given the head, when docs/python.md is read, then it has an Install section with pip and a source build.
#[test]
fn python_doc_has_install_section() {
    let install = heading_position(DOC, "## Install").expect("## Install");
    let next = DOC
        .get(install + 1..)
        .and_then(|rest| rest.find("\n## "))
        .map_or(DOC.len(), |n| n + install + 1);
    let section = DOC.get(install..next).unwrap_or_default();
    assert!(section.contains("pip install pyrmathframe"));
    assert!(section.contains("Python 3.11"));
    assert!(section.contains("maturin build"));
    for banned in ["not published", "does not upload", "no publish", "owner"] {
        assert!(!DOC.contains(banned), "docs/python.md holds {banned:?}");
    }
}
