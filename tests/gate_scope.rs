//! The review gate scope program (`tools/gate_scope.py`) passes its own self-test.
//!
//! The crate package has no tools/ folder, so the test passes with a message when python3 or
//! the program is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope: tools/gate_scope.py is not in this package; test skipped");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            eprintln!("gate_scope: python3 is not installed; test skipped");
            return;
        }
    };
    let out = Command::new(python)
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run python3 tools/gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn check_scope_case(case: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let Ok(out) = Command::new("python3")
        .args(["-I", "-c"])
        .arg(format!(
            "import runpy\ns = runpy.run_path('tools/gate_scope.py')\n{case}"
        ))
        .current_dir(root)
        .output()
    else {
        eprintln!("gate_scope: python3 is not installed; test skipped");
        return;
    };
    assert!(
        out.status.success(),
        "scope regression failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn language_changes_keep_dependencies_and_repository_checks() {
    // Given Excel sources, when scoped, then wasm prerequisites and repository checks remain.
    check_scope_case(
        "langs = s['kept'](['excel/src/functions.ts'])\n\
         assert {'excel', 'wasm'} <= langs\n\
         short, omitted = s['shorten'](s['GATE'].read_text(), langs)\n\
         assert 'Excel: custom functions under Node' in short\n\
         assert 'WebAssembly: module builds' in short\n\
         assert 'source register:' in short\n\
         assert 'Python: package name prefix' in short\n\
         assert 'Python lint v1' in short\n\
         assert 'PHP package tests' not in short\n\
         assert 'tools/gate.d/65-wasm-number-forms.sh) continue' not in short\n\
         assert s['valid'](short)",
    );
}

#[test]
fn rust_test_changes_exclude_binding_steps() {
    // Given only Rust tests, when scoped, then Rust and repository checks run without bindings.
    check_scope_case(
        "langs = s['kept'](['tests/gate_scope.rs'])\n\
         assert langs is not None\n\
         short, omitted = s['shorten'](s['GATE'].read_text(), langs)\n\
         assert 'step \"cargo test\"' in short\n\
         assert 'source register:' in short\n\
         assert not any(s['language'](title) and not s['REPOSITORY'].match(title)\n\
         for title, _ in s['sections'](short))\n\
         assert 'step \"C library:' not in short\n\
         assert 'tools/gate.d/65-wasm-number-forms.sh) continue' in short\n\
         assert s['valid'](short)\n\
         assert s['kept'](['src/lib.rs']) is None\n\
         assert s['kept'](['capi/src/lib.rs']) is None",
    );
}

#[test]
fn language_support_files_are_scoped_and_unknown_files_fall_back() {
    // Given language support files, when classified, then only their owner and needs are selected.
    check_scope_case(
        "for path in ['tools/gate.d/65-php-check.sh', 'tools/language_gaps/php.txt',\n\
         'tools/lint/php.toml']:\n\
         \x20   assert s['kept']([path]) == {'php'}, path\n\
         for path in ['tools/gate.d/30-lint.sh', 'tools/lint/ruff.toml', 'unknown.txt']:\n\
         \x20   assert s['kept']([path]) is None, path",
    );
}

#[test]
fn shared_documentation_keeps_repository_checks_without_bindings() {
    // Given shared pages with a language edit, when scoped, then unrelated bindings stay out.
    check_scope_case(
        "pages = ['AGENTS.md', 'README.md', 'docs/methods/frame.md', 'docs/notes.txt']\n\
         assert s['kept'](['php/src/frame.php', *pages]) == {'php'}\n\
         langs = s['kept'](pages)\n\
         assert langs == set()\n\
         short, omitted = s['shorten'](s['GATE'].read_text(), langs)\n\
         assert 'plain-language pages:' in short\n\
         assert 'lint standard v1' in short\n\
         assert 'PHP package tests' not in short\n\
         assert s['kept'](['docs/wasm.md']) >= {'wasm'}",
    );
}
