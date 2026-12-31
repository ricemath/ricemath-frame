//! Assistant metadata checks use the Python API and its packaged resource.
use std::process::Command;

fn python(arguments: &[&str]) {
    let root = env!("CARGO_MANIFEST_DIR");
    assert!(
        std::path::Path::new(root)
            .join("tools/check_assistant.py")
            .is_file()
    );
    // The core test stage precedes the C library build; the assistant gate runs unconditionally.
    if !std::path::Path::new(root)
        .join("target/release/libricemath_frame_capi.so")
        .is_file()
    {
        return;
    }
    let status = Command::new("python3")
        .args(arguments)
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env(
            "RICEMATH_FRAME_LIB",
            format!("{root}/target/release/libricemath_frame_capi.so"),
        )
        .status()
        .expect("run Python assistant checker");
    assert!(status.success(), "assistant metadata check failed");
}

// Given an omitted function or changed result, the checker names the fault.
#[test]
fn assistant_rejects_missing_entry_and_wrong_result() {
    python(&["tools/check_assistant.py", "pyrmathframe", "--self-test"]);
}

// Given every example and question, the API result matches and the target ranks in the top three.
#[test]
fn assistant_examples_and_questions() {
    python(&["tools/check_assistant.py", "pyrmathframe"]);
}

// Given the Python package, its importlib resource equals the documented catalog.
#[test]
fn assistant_packaged_resource() {
    python(&[
        "-c",
        "from importlib.resources import files; from pathlib import Path; \
         assert files('pyrmathframe').joinpath('assistant.json').read_bytes() == \
         Path('docs/assistant/functions.json').read_bytes()",
    ]);
}
