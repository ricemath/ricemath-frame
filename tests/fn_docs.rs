//! Given/When/Then acceptance tests for the public-function documentation gate.

mod outside_program;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::path::PathBuf;
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn check(source: &str) -> Output {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let directory = root.join("target").join(format!(
        "fn-docs-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(directory.join("src/nested")).unwrap();
    std::fs::write(directory.join("src/nested/sample.rs"), source).unwrap();
    let result = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .arg(&directory)
        .output()
        .unwrap();
    std::fs::remove_dir_all(directory).unwrap();
    result
}

// Given each missing section, when checked, then the diagnostic names it and the source line.
#[test]
fn rejects_missing_sections() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let sections = ["Usage", "Examples", "See also", "Errors"];
    for missing in sections {
        let mut source = String::new();
        for section in sections.into_iter().filter(|section| *section != missing) {
            source.push_str("/// # ");
            source.push_str(section);
            source.push_str("\n/// Text.\n");
        }
        let line = source.lines().count() + 1;
        source.push_str("pub fn sample() -> Result<(), Error> { Ok(()) }\n");
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        let diagnostic = String::from_utf8(output.stdout).unwrap();
        assert!(diagnostic.contains(&format!("src/nested/sample.rs:{line}:")));
        assert!(
            diagnostic.contains(&format!("missing # {missing}")),
            "{diagnostic}"
        );
    }
    let output = check("pub fn undocumented() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("# Usage, # Examples, # See also"));
    assert!(!diagnostic.contains("# Errors"));
}

// Given documented methods and const functions, when checked, then only Result needs Errors.
#[test]
fn accepts_docs_and_ignores_non_items() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let output = check(
        r####"
//! pub fn module_example() {}
/* outer /* nested */ pub fn comment_example() {} */
const TEXT: &str = r###"pub fn string_example() {}"###;
const OTHER: &str = "pub fn other_example() {}";
pub(crate) fn internal() {}
fn private() {}
/// # Usage
/// Text.
/// # Examples
/// Text.
/// # See also
/// Text.
#[must_use]
pub const fn size() -> usize { 0 }
impl Thing {
    /// # Usage
    /// Text.
    /// # Examples
    /// Text.
    /// # See also
    /// Text.
    /// # Errors
    /// Text.
    #[deprecated(
        note = "Use another method [when ready]"
    )]
    pub fn check(
        &self,
    ) -> core::result::Result<(), Error> { Ok(()) }
}
"####,
    );
    assert!(output.status.success(), "{output:?}");
}

// Given unrelated or fenced headings, when checked, then they do not satisfy a function's docs.
#[test]
fn rejects_borrowed_and_fenced_headings() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let output = check(
        "/// # Usage\n/// # Examples\n/// # See also\nfn private() {}\npub fn missing() {}\n\
         /// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n\
         pub fn fenced() {}\n\
         /*\n/// # Usage\n/// # Examples\n/// # See also\n*/\n\
         pub const fn commented() -> usize { 0 }\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert_eq!(diagnostic.lines().count(), 3, "{diagnostic}");
    assert!(diagnostic.contains("missing:"));
    assert!(diagnostic.contains("fenced:"));
}

// Given the crate and gate, when checked, then sections and warning-free rustdoc are required.
#[test]
fn crate_passes_and_gate_enforces_docs() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert_eq!(gate.matches("cargo doc --offline").count(), 1);
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc --offline"));
    assert!(gate.contains("--no-deps"));
}

// Given generated forms, when documentation is checked, then hand-written forms still need headings.
#[test]
fn generated_forms_inherit_plain_documentation() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let directory = root
        .join("target")
        .join(format!("fn-docs-generated-{}", std::process::id()));
    std::fs::create_dir_all(directory.join("src/generated")).unwrap();
    std::fs::write(
        directory.join("src/generated/sample.rs"),
        "pub fn sample_ratio() {}\n",
    )
    .unwrap();
    let run = || {
        Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/lint/check_fn_docs.py"))
            .arg(&directory)
            .output()
            .unwrap()
    };
    assert!(run().status.success());
    std::fs::write(directory.join("src/hand.rs"), "pub fn handmade_f32() {}\n").unwrap();
    let output = run();
    std::fs::remove_dir_all(directory).unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("handmade_f32: missing")
    );
}

// Given generated exports, when pages are checked, then only declared forms inherit plain documentation.
#[test]
fn page_reader_excludes_only_declared_generated_forms() {
    if !outside_program::program_starts("python3") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let directory = root
        .join("target")
        .join(format!("page-reader-generated-{}", std::process::id()));
    std::fs::create_dir_all(directory.join("src/generated")).unwrap();
    std::fs::write(
        directory.join("src/lib.rs"),
        "pub use sample::{sample, sample_ratio, sample_f32, handmade_ratio, handmade_f32};\n",
    )
    .unwrap();
    std::fs::write(
        directory.join("src/generated/sample.rs"),
        "pub fn sample_ratio<N>() {}\npub fn sample_f32() {}\n",
    )
    .unwrap();
    let output = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg("import runpy, sys; from pathlib import Path; print(','.join(runpy.run_path(sys.argv[1])['root_functions'](Path(sys.argv[2]))))")
        .arg(root.join("tools/check_pages.py"))
        .arg(&directory)
        .output()
        .unwrap();
    std::fs::remove_dir_all(directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "sample,handmade_ratio,handmade_f32"
    );
}
