//! Linux contract: the shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name.

// The musl target links statically and makes no shared library, so these tests run only on glibc.
#![cfg(all(target_os = "linux", target_env = "gnu"))]

mod outside_program;
use std::{path::PathBuf, process::Command};

const LIB_FILE: &str = "libricemath_frame_capi.so";
const SONAME: &str = "libricemath_frame_capi.so";

/// Builds the C library in a folder of this test run and returns the path of the .so file.
fn built_library() -> PathBuf {
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-target");
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-frame-capi",
            "--manifest-path",
        ])
        .arg(
            manifest
                .parent()
                .unwrap_or(&manifest)
                .join("..")
                .join("Cargo.toml"),
        )
        .arg("--target-dir")
        .arg(&target)
        .status();
    assert!(
        matches!(status, Ok(s) if s.success()),
        "cargo build of the C library succeeds"
    );
    let path = target.join("release").join(LIB_FILE);
    assert!(
        path.is_file(),
        "the shared library exists at {}",
        path.display()
    );
    path
}

/// The text of readelf -d for one file.
fn dynamic_section(path: &PathBuf) -> String {
    let out = Command::new("readelf").arg("-d").arg(path).output().ok();
    assert!(
        out.as_ref().is_some_and(|o| o.status.success()),
        "readelf -d runs and succeeds"
    );
    let stdout = out.map(|o| o.stdout).unwrap_or_default();
    String::from_utf8_lossy(&stdout).into_owned()
}

/// The names in the NEEDED entries of readelf -d output.
fn needed(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            line.split('[')
                .nth(1)
                .and_then(|rest| rest.split(']').next())
        })
        .map(str::to_owned)
        .collect()
}

// Given the built shared library, when its dynamic section is read, then the SONAME is lib<name>.so.
#[test]
fn given_built_library_when_read_then_soname_is_short_name() {
    if !outside_program::program_starts("readelf") {
        return;
    }
    let lib = built_library();
    let text = dynamic_section(&lib);
    let soname = text
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split('[').nth(1))
        .and_then(|rest| rest.split(']').next())
        .unwrap_or("");
    assert_eq!(soname, SONAME);
}

// Given a program linked with the full path of the library, when its NEEDED list is read, then it holds only the short name.
#[test]
fn given_program_linked_by_full_path_when_needed_read_then_only_short_name() {
    if !outside_program::program_starts("cc") {
        return;
    }
    let lib = built_library();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    let made = std::fs::create_dir_all(&work);
    assert!(made.is_ok(), "work folder {} is created", work.display());
    let program = work.join("smoke");
    let include = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
    let smoke = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(&include)
        .arg(&smoke)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status();
    assert!(
        matches!(status, Ok(s) if s.success()),
        "cc links the program with the full path"
    );
    let names = needed(&dynamic_section(&program));
    assert!(
        names.iter().any(|name| name == SONAME),
        "NEEDED has {SONAME}: {names:?}"
    );
    assert!(
        names.iter().all(|name| !name.contains('/')),
        "NEEDED has no path: {names:?}"
    );
}
