//! Scan of the public Rust signatures of `src/`.

use std::path::{Path, PathBuf};

/// The repository root.
pub(crate) fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            // Generated number forms share the documentation and scope of their plain function.
            if p != root().join("src/generated") {
                rust_files(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// One line per public Rust function: `S<TAB>file<TAB>normalised signature`.
pub(crate) fn rust_signatures() -> Vec<String> {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    let mut out = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(root())
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let mut sig = t.to_string();
            while !sig.contains('{') && !sig.ends_with(';') {
                match lines.next() {
                    Some(n) => {
                        sig.push(' ');
                        sig.push_str(n.trim());
                    }
                    None => break,
                }
            }
            let end = sig.find('{').unwrap_or(sig.len());
            let norm = sig[..end].split_whitespace().collect::<Vec<_>>().join(" ");
            out.push(format!("S\t{rel}\t{norm}"));
        }
    }
    out
}
