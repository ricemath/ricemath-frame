//! Helper for the tests that start an outside program (`mod outside_program;`).

use std::{io::Write, process::Command};

/// Say whether the program starts; print a SKIP reason when it does not.
///
/// A test that needs python3 or git calls this first and returns when it is false.
/// In the gate (`RICEMATH_REPO_TESTS=1`) a missing program is an error, not a skip.
pub(crate) fn program_starts(name: &str) -> bool {
    let starts = Command::new(name)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {name}"
    );
    if !starts {
        // Write to stderr directly: the print lint covers only test functions.
        let _ = writeln!(std::io::stderr(), "SKIP: {name} is not installed");
    }
    starts
}
