//! Runnable examples of the uncertainty guide and checks of the user pages: each example runs here,
//! and its printed text is compared with the block after it on the page.

use core::fmt::Write as _;

// Returns the code and the printed text of the first rust block after the marker of a page.
fn block(page: &str, marker: &str) -> (String, String) {
    let part = page.split(marker).nth(1).unwrap_or_default();
    let code_part = part.split("```rust\n").nth(1).unwrap_or_default();
    let (code, rest) = code_part.split_once("```").unwrap_or_default();
    let printed = rest
        .split("```text\n")
        .nth(1)
        .and_then(|t| t.split("```").next())
        .unwrap_or_default();
    (code.to_string(), printed.to_string())
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn plain_run(out: &mut String) {
    use ricemath_frame::fef_uniform;
    let f = fef_uniform(-10.0_f64, 4.0).unwrap();
    writeln!(out, "shear at the start: {:.3}", f[1]).unwrap();
}

fn uncertain_run(out: &mut String) {
    use ricemath_frame::fixed_end::fef_uniform_u;
    use ricemath_frame::uncertain::Measured;
    let w = Measured::new(-10.0_f64, 0.5).unwrap();
    let l = Measured::exact(4.0_f64);
    let f = fef_uniform_u(w, l).unwrap();
    let v = f[1].unwrap();
    writeln!(
        out,
        "shear at the start: {:.3} +/- {:.3}",
        v.value, v.std_dev
    )
    .unwrap();
}

fn check(marker: &str, run: fn(&mut String), needles: &[&str]) {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let (code, printed) = block(page, marker);
    assert!(!printed.is_empty(), "{marker}: no printed text on the page");
    for n in needles {
        assert!(
            compact(&code).contains(&compact(n)),
            "{marker}: code lacks {n}"
        );
    }
    let mut out = String::new();
    run(&mut out);
    assert_eq!(out, printed, "{marker}: printed text differs");
}

// Given the plain Rust example of the guide, when it runs, then it prints the text on the page.
#[test]
fn guide_plain_example() {
    check(
        "<!-- example: rust plain -->",
        plain_run,
        &["fef_uniform(-10.0_f64, 4.0)"],
    );
}

// Given the uncertain Rust example of the guide, when it runs, then it prints the text on the page.
#[test]
fn guide_uncertain_example() {
    check(
        "<!-- example: rust uncertain -->",
        uncertain_run,
        &[
            "Measured::new(-10.0_f64, 0.5)",
            "Measured::exact(4.0_f64)",
            "fef_uniform_u(w, l)",
        ],
    );
}

// Given README.md, when a reader looks for the plain call, then it comes before any word on
// uncertainty, and the uncertain section is a later section of its own.
#[test]
fn readme_plain_before_uncertain() {
    let readme = include_str!("../README.md");
    let section = readme.find("\n## Numbers with an uncertainty\n").unwrap();
    assert!(readme[..section].contains("fef_uniform(-10.0_f64"));
    assert!(!readme[..section].to_lowercase().contains("uncertain"));
    assert!(readme[section..].contains("numbers-with-an-uncertainty.md"));
}

// Given the README example of the uncertain call, when it runs, then it prints the value and the
// standard deviation of the shear.
#[test]
fn readme_uncertain_example() {
    use ricemath_frame::fixed_end::fef_uniform_u;
    use ricemath_frame::uncertain::Measured;
    let w = Measured::new(-10.0_f64, 0.5).unwrap();
    let f = fef_uniform_u(w, Measured::exact(4.0_f64)).unwrap();
    assert!(include_str!("../README.md").contains("fef_uniform_u(w, Measured::exact(4.0_f64))"));
    assert_eq!(format!("{}", f[1].unwrap()), "20 +/- 1");
}

// Given the guide, when its sections are read, then the second one says that nothing changes.
#[test]
fn guide_second_section_nothing_changes() {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let heads: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
}

// Given each function in scope, when functions.md is read, then it has a line on the uncertain form
// or says that the function takes plain numbers only.
#[test]
fn functions_page_lines() {
    let page = include_str!("../docs/pages/functions.md");
    let part = page
        .split("\n## Numbers with an uncertainty\n")
        .nth(1)
        .unwrap();
    let scope = include_str!("../docs/uncertainty-scope.md");
    let mut count = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(3).unwrap();
        count += 1;
        assert!(
            part.contains(&format!("`{name}_u("))
                || part.contains(&format!("`{name}` takes plain numbers only")),
            "{name}: no line on the uncertain form"
        );
    }
    assert!(count > 20);
}
