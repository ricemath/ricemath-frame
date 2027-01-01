//! Tests of `tools/bibliography.py --check` on a small sample tree and on this repository.
//!
//! Each test builds a sample in the target folder, runs `--write`, changes one thing and runs
//! `--check`. No test reads a file outside the sample, except the last one (this repository).

mod number_form_readers;

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

static NEXT_SAMPLE: AtomicUsize = AtomicUsize::new(0);

const DEFAULTS: [(&str, &str); 7] = [
    (
        "src/m.rs",
        "/// Alpha.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n",
    ),
    (
        "docs/bibliography/works.toml",
        "[w1]\nkind = \"book\"\nauthors = [\"A, B\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n",
    ),
    (
        "docs/bibliography/functions.toml",
        "[alpha]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n\n\
         [beta]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#beta\"\n\
         refs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n",
    ),
    (
        "docs/methods/m.md",
        "# M\n\n## alpha\n\nDerivation: from x.\n\n## beta\n\ntext\n",
    ),
    ("docs/missing-citations.txt", "beta\treason\n"),
    ("docs/bibliography/first-gaps.txt", "beta\treason\n"),
    ("spec/m.yaml", "name: m\n"),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn put(base: &Path, rel: &str, text: &str) {
    let path = base.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(base: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", flag, "--root"])
        .arg(base)
        .current_dir(root())
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    (out.status.success(), text)
}

/// Builds the sample `name` with the default files, except those in `changes`; then `--write`.
fn sample(name: &str, changes: &[(&str, &str)]) -> PathBuf {
    // Isolate mutations between test processes, feature modes and repeated sample names.
    let parent = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&parent).unwrap();
    let base = loop {
        let candidate = parent.join(format!(
            "bib-{name}-{}-{}",
            std::process::id(),
            NEXT_SAMPLE.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("cannot create bibliography sample: {error}"),
        }
    };
    for (rel, text) in DEFAULTS {
        let text = changes.iter().find(|c| c.0 == rel).map_or(text, |c| c.1);
        put(&base, rel, text);
    }
    for (rel, text) in changes {
        put(&base, rel, text);
    }
    assert!(run(&base, "--write").0, "--write failed");
    base
}

fn fails_with(name: &str, changes: &[(&str, &str)], needle: &str) {
    let base = sample(name, changes);
    let (ok, text) = run(&base, "--check");
    assert!(!ok, "the check passed: {text}");
    assert!(text.contains(needle), "missing `{needle}` in: {text}");
}

// Given a sample that follows the rules, when the check runs, then it passes.
#[test]
fn sample_passes() {
    let base = sample("ok", &[]);
    let (ok, text) = run(&base, "--check");
    assert!(ok, "{text}");
}

// Given a new public function with no entry, when the check runs, then it fails and names it.
#[test]
fn new_function_without_entry_fails() {
    let src =
        "/// A.\npub fn alpha() {}\n\n/// B.\npub fn beta() {}\n\n/// G.\npub fn gamma() {}\n";
    fails_with("noentry", &[("src/m.rs", src)], "gamma: no entry");
}

// Given a function whose only ref has read none and no derivation, when the check runs, then
// it must be in the gap list.
#[test]
fn incomplete_function_needs_a_gap_line() {
    fails_with(
        "nogap",
        &[("docs/missing-citations.txt", "")],
        "beta: not complete",
    );
}

// Given a gap name that is not in first-gaps.txt, when the check runs, then it fails.
#[test]
fn gap_not_in_first_gaps_fails() {
    fails_with(
        "newgap",
        &[("docs/bibliography/first-gaps.txt", "")],
        "beta: in the gap list but not in docs/bibliography/first-gaps.txt",
    );
}

// Given a complete function in the gap list, when the check runs, then it fails.
#[test]
fn complete_function_in_gap_list_fails() {
    let gaps = "beta\treason\nalpha\treason\n";
    let both = [
        ("docs/missing-citations.txt", gaps),
        ("docs/bibliography/first-gaps.txt", gaps),
    ];
    fails_with("complete", &both, "alpha: complete; remove it");
}

// Given a name that is not in src/, when the check runs, then it fails.
#[test]
fn unknown_name_fails() {
    let gaps = "beta\treason\nghost\treason\n";
    let both = [
        ("docs/missing-citations.txt", gaps),
        ("docs/bibliography/first-gaps.txt", gaps),
    ];
    fails_with(
        "ghost",
        &both,
        "ghost: in the gap list but not a public function",
    );
}

// Given a ref that names no work, when the check runs, then it fails.
#[test]
fn ref_without_work_fails() {
    let funcs = "[alpha]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\n\
        refs = [{ work = \"nope\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n\n\
        [beta]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = []\n";
    fails_with(
        "nowork",
        &[("docs/bibliography/functions.toml", funcs)],
        "ref names the work `nope`",
    );
}

const READ_REF: &str = "[beta]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#beta\"\n";

// Given a via ref with no via key, when the check runs, then it fails.
#[test]
fn via_without_key_fails() {
    let funcs = format!(
        "[alpha]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n\n{READ_REF}\
         refs = [{{ work = \"w1\", locator = \"p. 1\", read = \"via\", role = \"formula\" }}]\n"
    );
    fails_with(
        "via",
        &[("docs/bibliography/functions.toml", &funcs)],
        "has read = via",
    );
}

// Given a direct ref with no locator, when the check runs, then it fails.
#[test]
fn direct_without_locator_fails() {
    let funcs = format!(
        "[alpha]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n\n{READ_REF}\
         refs = [{{ work = \"w1\", locator = \"missing\", read = \"direct\", role = \"formula\" }}]\n"
    );
    fails_with(
        "locator",
        &[("docs/bibliography/functions.toml", &funcs)],
        "is direct and needs a locator",
    );
}

// Given an entry whose method heading does not exist, when the check runs, then it fails.
#[test]
fn missing_heading_fails() {
    fails_with(
        "heading",
        &[("docs/methods/m.md", "# M\n\n## beta\n\ntext\n")],
        "alpha: method heading `docs/methods/m.md#alpha` is missing",
    );
}

// Given a written source file that differs from what --write gives, when the check runs, then it
// fails.
#[test]
fn changed_written_file_fails() {
    let base = sample("written", &[]);
    let path = base.join("src/m.rs");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("- Method:"), "{text}");
    fs::write(&path, text.replace("- Method:", "- Methode:")).unwrap();
    let (ok, text) = run(&base, "--check");
    assert!(!ok);
    assert!(text.contains("m.rs: differs"), "{text}");
}

// Given a changed works.bib that is not in git, when the check runs, then it writes the file again
// and passes.
#[test]
fn made_files_are_written_not_compared() {
    let base = sample("made", &[]);
    put(&base, "docs/bibliography/works.bib", "changed\n");
    let (ok, text) = run(&base, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(base.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("@book{w1,"), "{bib}");
}

// Given a spec citation with a work key whose read is more than the register says, when the
// check runs, then it fails.
#[test]
fn spec_read_above_register_fails() {
    let spec =
        "citations:\n  - source: \"x\"\n    work: w1\n    read: direct\n    locator: \"p. 1\"\n";
    fails_with(
        "spec",
        &[("spec/m.yaml", spec)],
        "says more than the register",
    );
}

// Given the library before and after this row, when the check runs on this repository, then
// the register is consistent and every public function has an entry or a gap line.
#[test]
fn repository_register_is_consistent() {
    let status = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(status.success());
    let (ok, text) = run(&root(), "--check");
    assert!(ok, "{text}");
}

// Given generated forms, when citations are checked, then only hand-written functions need entries.
#[test]
fn generated_forms_inherit_plain_citations() {
    let base = sample("generated-forms", &[]);
    put(
        &base,
        "src/generated/m.rs",
        "pub fn alpha_ratio() {}\npub fn alpha_f32() {}\n",
    );
    let (ok, text) = run(&base, "--check");
    assert!(ok, "{text}");
    put(&base, "src/hand.rs", "pub fn handwritten_ratio() {}\n");
    let (ok, text) = run(&base, "--check");
    assert!(!ok, "{text}");
    assert!(text.contains("handwritten_ratio: no entry"), "{text}");
}

// Given a mutated citation sample, when its name is reused, then the new sample is clean.
#[test]
fn generated_form_samples_do_not_reuse_mutations() {
    let first = sample("generated-repeat", &[]);
    put(&first, "src/hand.rs", "pub fn handwritten_ratio() {}\n");
    let (ok, text) = run(&first, "--check");
    assert!(!ok, "{text}");
    assert!(text.contains("handwritten_ratio: no entry"), "{text}");

    let second = sample("generated-repeat", &[]);
    assert_ne!(first, second);
    let (ok, text) = run(&second, "--check");
    assert!(ok, "{text}");
}
