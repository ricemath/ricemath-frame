//! Text checks of the source package and free-threaded jobs in .github/workflows/wheels.yml,
//! of the pyo3 features and of the list of kept C functions.

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn job(text: &str, name: &str) -> String {
    let header = format!("  {name}:");
    let mut body = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let top = line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':');
        if top {
            inside = line == header;
        }
        if inside {
            body.push(line);
        }
    }
    assert!(!body.is_empty(), "job {name} is missing");
    body.join("\n") + "\n"
}

#[test]
fn both_new_jobs_exist_and_their_artifacts_start_with_extra() {
    let w = read(".github/workflows/wheels.yml");
    let sdist = job(&w, "sdist");
    let free = job(&w, "freethreaded");
    assert!(sdist.contains("name: extra-sdist"));
    assert!(free.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    assert!(
        !sdist.contains("cargo build"),
        "the source package job builds no C library"
    );
    assert!(!sdist.contains("_lib"));
    assert!(free.contains("--no-default-features --features free-threaded"));
    assert!(free.contains("fail-fast: false"));
    assert!(free.contains("[\"3.14t\"]"));
}

#[test]
fn publish_is_unchanged_and_takes_only_wheels() {
    let w = read(".github/workflows/wheels.yml");
    let publish = job(&w, "publish");
    assert!(publish.contains("needs: wheels\n"));
    assert!(publish.contains("pattern: wheels-*"));
    assert!(!publish.contains("extra-"));
}

#[test]
fn pyo3_features_are_abi3_by_default_and_free_threaded() {
    let t = read("python/pyo3/Cargo.toml");
    assert!(t.contains("default = [\"abi3\"]"));
    assert!(t.contains("abi3 = [\"pyo3/abi3-py311\"]"));
    assert!(t.contains("free-threaded = []"));
    let lib = read("python/pyo3/src/lib.rs");
    assert!(lib.contains("pymodule(name = \"_native_pyo3\", gil_used = false)"));
}

#[test]
fn every_exported_c_function_is_in_keep_rs() {
    let keep = read("python/pyo3/src/keep.rs");
    for header in [
        "capi/include/ricemath_frame.h",
        "capi/include/ricemath_frame_uncertain.h",
    ] {
        for word in read(header).split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if word.starts_with("rm_frame_") && read(header).contains(&format!("{word}(")) {
                assert!(
                    keep.contains(&format!("::{word} as")),
                    "{word} is not in keep.rs"
                );
            }
        }
    }
}
