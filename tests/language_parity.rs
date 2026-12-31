//! Given language gaps, when checked or shortened, then independent files stay strict and mergeable.

use core::error::Error;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;
const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Tree {
    fn new() -> Result<Option<Self>, Box<dyn Error>> {
        let source =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        // The unpacked crate does not ship repository tools.
        if !source.exists() {
            assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
            return Ok(None);
        }
        let root = std::env::temp_dir().join(format!(
            "rm_language_parity_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let tree = Self(root);
        tree.write("tools/placeholder", "")?;
        fs::copy(source, tree.0.join("tools/check_language_functions.py"))?;
        tree.write(
            "capi/include/demo.h",
            "void rm_demo_alpha(void);\nvoid rm_demo_beta(void);\n",
        )?;
        tree.write("go/api.go", "")?;
        tree.write("java/Api.java", "")?;
        Ok(Some(tree))
    }

    fn write(&self, name: &str, text: &str) -> TestResult {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().ok_or("missing parent")?)?;
        fs::write(path, text)?;
        Ok(())
    }

    fn read(&self, language: &str) -> Result<Vec<u8>, Box<dyn Error>> {
        Ok(fs::read(
            self.0.join(format!("tools/language_gaps/{language}.txt")),
        )?)
    }

    fn run(&self, args: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new("python3")
            .arg("-I")
            .arg(self.0.join("tools/check_language_functions.py"))
            .args(args)
            .output()?)
    }

    fn good(&self, args: &[&str]) -> TestResult {
        let out = self.run(args)?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(())
    }

    fn git(&self, args: &[&str]) -> TestResult {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=Parity fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
            .output()?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(())
    }
}

#[test]
fn same_function_creates_separate_sorted_language_files() -> TestResult {
    // Given two languages missing the same functions, when initialized, then each has its own list.
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    let want = format!("{HEADER}alpha\nbeta\n").into_bytes();
    assert_eq!(tree.read("go")?, want);
    assert_eq!(tree.read("java")?, want);
    tree.good(&[])?;
    assert!(!tree.0.join("tools/language_gaps.txt").exists());
    Ok(())
}

#[test]
fn completed_function_changes_only_its_language_file() -> TestResult {
    // Given one completed function, when checked then written, then only its language loses the gap.
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    let java = format!("{HEADER}\n# Keep these bytes.\nalpha\nbeta\n");
    tree.write("tools/language_gaps/java.txt", &java)?;
    let java_time = fs::metadata(tree.0.join("tools/language_gaps/java.txt"))?.modified()?;
    tree.write("go/api.go", "func alpha() {}")?;
    let out = tree.run(&[])?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("go: alpha is there: run --write"));
    tree.good(&["--write"])?;
    assert_eq!(tree.read("go")?, format!("{HEADER}beta\n").into_bytes());
    assert_eq!(tree.read("java")?, java.as_bytes());
    assert_eq!(
        fs::metadata(tree.0.join("tools/language_gaps/java.txt"))?.modified()?,
        java_time
    );
    tree.write("go/api.go", "func alpha() {} func beta() {}")?;
    tree.good(&["--write"])?;
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert_eq!(tree.read("java")?, java.as_bytes());
    Ok(())
}

#[test]
fn write_never_restores_missing_gaps_or_absent_language_files() -> TestResult {
    // Given a gap removed earlier, when its function disappears, then --write reports it without adding.
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    tree.write("go/api.go", "func alpha() {} func beta() {}")?;
    tree.good(&["--write"])?;
    tree.write("go/api.go", "")?;
    let java = tree.read("java")?;
    let out = tree.run(&["--write"])?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("go: alpha is absent"));
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert_eq!(tree.read("java")?, java);
    tree.write("tools/language_gaps/go.txt", &format!("{HEADER}beta\n"))?;
    let out = tree.run(&["--write"])?;
    assert!(!out.status.success());
    assert_eq!(tree.read("go")?, format!("{HEADER}beta\n").into_bytes());
    Ok(())
}

#[test]
fn invalid_file_names_and_legacy_file_are_errors() -> TestResult {
    // Given an invalid name or a legacy list, when checked or written, then migration errors are explicit.
    for name in ["unknown.txt", "go.csv"] {
        let Some(tree) = Tree::new()? else {
            return Ok(());
        };
        tree.write(&format!("tools/language_gaps/{name}"), "alpha\n")?;
        for args in [&[][..], &["--write"][..]] {
            let out = tree.run(args)?;
            assert!(!out.status.success());
            assert!(String::from_utf8_lossy(&out.stderr).contains(name));
        }
    }
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    tree.write("tools/language_gaps.txt", "alpha: go java\n")?;
    for args in [&[][..], &["--write"][..]] {
        let out = tree.run(args)?;
        assert!(!out.status.success());
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains("git rm tools/language_gaps.txt"), "{error}");
        assert!(
            error.contains("python3 -I tools/check_language_functions.py --write"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn exceptions_and_unlisted_gaps_remain_strict() -> TestResult {
    // Given unlisted gaps or unsupported exception reasons, when checked, then validation still fails.
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    let out = tree.run(&[])?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("java: alpha is absent"));
    tree.good(&["--write"])?;
    tree.write("docs/language-coverage.md", "| go | alpha | later |\n")?;
    let out = tree.run(&[])?;
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("this is no reason: later"));
    tree.write(
        "docs/language-coverage.md",
        "| go | alpha | Uses a different interface |\n",
    )?;
    tree.good(&["--write"])?;
    assert_eq!(tree.read("go")?, format!("{HEADER}beta\n").into_bytes());
    Ok(())
}

#[test]
fn independent_language_completions_merge_without_conflict() -> TestResult {
    // Given two independent completions of alpha, when git merges them, then both gap removals survive.
    if Command::new("git").arg("--version").output().is_err() {
        return Ok(());
    }
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    tree.git(&["init", "-q"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Initial gaps"])?;
    tree.git(&["branch", "other-language"])?;
    tree.write("go/api.go", "func alpha() {}")?;
    tree.good(&["--write"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Complete Go alpha"])?;
    tree.git(&["branch", "first-language"])?;
    tree.git(&["checkout", "-q", "other-language"])?;
    tree.write("java/Api.java", "void alpha() {}")?;
    tree.good(&["--write"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Complete Java alpha"])?;
    tree.git(&["merge", "--no-edit", "first-language"])?;
    tree.good(&[])?;
    let want = format!("{HEADER}beta\n").into_bytes();
    assert_eq!(tree.read("go")?, want);
    assert_eq!(tree.read("java")?, want);
    Ok(())
}

#[test]
fn empty_languages_have_no_file() -> TestResult {
    // Given a language with no gap, when initialized or rewritten, then its file is absent.
    let Some(tree) = Tree::new()? else {
        return Ok(());
    };
    tree.write("go/api.go", "func alpha() {} func beta() {}")?;
    tree.good(&["--write"])?;
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    tree.write("tools/language_gaps/go.txt", HEADER)?;
    tree.good(&["--write"])?;
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    Ok(())
}

#[test]
fn instructions_document_conflict_recovery() -> TestResult {
    // Given a list conflict, when reading either guide, then both describe base recovery and rewriting.
    let Some(_tree) = Tree::new()? else {
        return Ok(());
    };
    for name in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name))?;
        for required in [
            "tools/language_gaps/LANGUAGE.txt",
            "change only the file of your language",
            "python3 -I tools/check_language_functions.py --write",
            "take the version of the base",
            "`git rm` it",
            "Never join both sides",
        ] {
            assert!(text.contains(required), "{name} lacks {required}");
        }
    }
    Ok(())
}
