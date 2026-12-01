//! Given/When/Then acceptance tests for the public-function documentation gate.

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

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
    let sections = ["Usage", "Examples", "See also", "Errors"];
    for missing in sections {
        let mut source = String::new();
        for section in sections.into_iter().filter(|section| *section != missing) {
            source.push_str(&format!("/// # {section}\n/// Text.\n"));
        }
        let line = source.lines().count() + 1;
        source.push_str("pub fn sample() -> Result<(), Error> { Ok(()) }\n");
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        let diagnostic = String::from_utf8(output.stdout).unwrap();
        assert!(diagnostic.contains(&format!("src/nested/sample.rs:{line}:")));
        assert!(diagnostic.contains(&format!("missing # {missing}")), "{diagnostic}");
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
    let output = check(
        "/// # Usage\n/// # Examples\n/// # See also\nfn private() {}\npub fn missing() {}\n\
         /// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n\
         pub fn fenced() {}\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert_eq!(diagnostic.lines().count(), 2, "{diagnostic}");
    assert!(diagnostic.contains("missing:"));
    assert!(diagnostic.contains("fenced:"));
}
