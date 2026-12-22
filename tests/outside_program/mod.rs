//! Helper for the tests that start an outside program (`mod outside_program;`).

use std::process::Command;

/// Say whether the program starts; print a SKIP reason when it does not.
///
/// A test that needs python3 or git calls this first and returns when it is false.
pub(crate) fn program_starts(name: &str) -> bool {
    let starts = Command::new(name).arg("--version").output().is_ok();
    if !starts {
        println!("SKIP: {name} cannot start on this machine");
    }
    starts
}
