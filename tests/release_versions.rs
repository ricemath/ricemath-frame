//! Reads the version of every package file of the repository and fails when two differ.

use std::fs;
use std::path::Path;

/// One package file: its path and the text just before its version number.
const FILES: [(&str, &str); 22] = [
    ("Cargo.toml", "\nversion = \""),
    ("capi/Cargo.toml", "\nversion = \""),
    ("wasm/Cargo.toml", "\nversion = \""),
    ("python/pyo3/Cargo.toml", "\nversion = \""),
    ("python/pyproject.toml", "\nversion = \""),
    ("ada/alire.toml", "\nversion = \""),
    ("fortran/fpm.toml", "\nversion = \""),
    ("Cargo.lock", "name = \"ricemath-frame\"\nversion = \""),
    ("Cargo.lock", "name = \"ricemath-frame-capi\"\nversion = \""),
    ("Cargo.lock", "name = \"ricemath-frame-wasm\"\nversion = \""),
    ("excel/package.json", "\"version\": \""),
    ("wasm/js/package.json", "\"version\": \""),
    ("r/DESCRIPTION", "\nVersion: "),
    ("matlab/pkg/DESCRIPTION", "\nVersion: "),
    ("java/pom.xml", "</modelVersion>\n"),
    ("csharp/src/RiceMath.Frame.csproj", "<Version>"),
    ("excel/manifest.xml", "<Version>"),
    ("go/frame.go", "const Version = \""),
    ("perl/lib/Math/RiceMath/Frame.pm", "our $VERSION = '"),
    (
        "perl/lib/Math/RiceMath/Frame/UncertainTable.pm",
        "our $VERSION = '",
    ),
    (
        "ada/src/ricemath_frame.ads",
        "Version : constant String := \"",
    ),
    ("CITATION.cff", "\nversion: "),
];

/// The version that follows `marker` in `text`, with a leading `v` and a fourth `.0` part removed.
fn version_after(text: &str, marker: &str) -> Option<String> {
    let from = text.find(marker)? + marker.len();
    let rest = text.get(from..)?;
    let rest = rest.trim_start();
    let rest = if marker.ends_with('\n') {
        // pom.xml: the project version is the first `<version>` after the model version.
        let at = rest.find("<version>")? + "<version>".len();
        rest.get(at..)?
    } else {
        rest
    };
    let end = rest.find(['"', '\'', '<', '\n', '\r', ' '])?;
    let value = rest.get(..end)?.trim_start_matches('v');
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() == 4 && parts[3] == "0" {
        return Some(parts[..3].join("."));
    }
    Some(value.to_string())
}

/// The versions of the files, as (path, version) pairs.
fn versions(read: &dyn Fn(&str) -> String) -> Vec<(String, String)> {
    FILES
        .iter()
        .map(|(path, marker)| {
            let text = format!("\n{}", read(path));
            let found =
                version_after(&text, marker).unwrap_or_else(|| format!("no version in {path}"));
            ((*path).to_string(), found)
        })
        .collect()
}

/// The paths whose version is not `expected`.
fn wrong(found: &[(String, String)], expected: &str) -> Vec<String> {
    found
        .iter()
        .filter(|(_, v)| v != expected)
        .map(|(p, v)| format!("{p}: {v}"))
        .collect()
}

fn read_repo(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if path == "CHANGELOG.md" {
        // A joined file: its text comes from `tools/parts.py --show`, as in a clone with no joined file.
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", path])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        return String::from_utf8(out.stdout).unwrap();
    }
    fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

// Given the package files of every language, when the versions are read, then each one is 0.2.0.
#[test]
fn every_package_file_has_version_0_2_0() {
    let found = versions(&read_repo);
    assert_eq!(wrong(&found, "0.2.0"), Vec::<String>::new());
    assert_eq!(found.len(), FILES.len());
}

// Given all package files, when two differ, then the check fails and names the file.
#[test]
fn a_differing_version_is_found() {
    let altered = |path: &str| {
        let text = read_repo(path);
        if path == "r/DESCRIPTION" {
            text.replace("Version: 0.2.0", "Version: 0.2.1")
        } else {
            text
        }
    };
    let found = versions(&altered);
    assert_eq!(
        wrong(&found, "0.2.0"),
        vec!["r/DESCRIPTION: 0.2.1".to_string()]
    );
}

// Given the version of the crate, when the Go changelog and the Perl history are read, then they name it.
#[test]
fn history_files_name_the_version() {
    assert!(read_repo("go/CHANGELOG.md").contains("## [0.2.0]"));
    assert!(read_repo("perl/Changes").contains("v0.2.0"));
}

// Given CHANGELOG.md, when it is read, then the section 0.2.0 has a list of breaking changes or None.
#[test]
fn changelog_section_0_2_0_lists_breaking_changes() {
    let notes = read_repo("CHANGELOG.md");
    let section = notes
        .split("## Rust 0.2.0\n")
        .nth(1)
        .expect("section 0.2.0");
    let section = section.split("\n## ").next().expect("section body");
    let breaking = section
        .split("### Breaking changes\n")
        .nth(1)
        .expect("breaking list")
        .trim_start();
    assert!(breaking.starts_with("None") || breaking.starts_with("- "));
}

// Given docs/release-0.2.0.md, when it is read, then it names the tag, command and check of each registry.
#[test]
fn release_page_names_each_registry() {
    let page = read_repo("docs/release-0.2.0.md");
    for needle in [
        "crates.io",
        "PyPI",
        "npm",
        "CPAN",
        "NuGet",
        "Maven",
        "py-v0.2.0",
        "go/v0.2.0",
        "v0.2.0",
        "cargo publish",
        "If a registry fails",
    ] {
        assert!(page.contains(needle), "missing {needle}");
    }
}
