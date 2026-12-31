//! Assistant metadata checks use the installed Python API and its packaged resource.
use std::process::Command;

#[test]
fn assistant_checker_and_resource() {
    let root = env!("CARGO_MANIFEST_DIR");
    let status = Command::new("python3")
        .args(["tools/check_assistant.py", "pyrmathframe", "--self-test"])
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env("RICEMATH_FRAME_LIB", format!("{root}/target/release/libricemath_frame_capi.so"))
        .status()
        .expect("run Python assistant checker");
    assert!(status.success(), "assistant checker must reject broken metadata");
}
