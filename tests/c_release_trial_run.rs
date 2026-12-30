//! The C release workflow makes its folders before use and runs pip only inside a virtual environment.
//! The workflow is read at run time: the crates.io package has no `.github` folder, so the test
//! returns early there (the workflow is checked in the repository and in the gate).

use std::path::PathBuf;

fn workflow() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/c-release.yml");
    std::fs::read_to_string(&path).ok()
}

#[test]
fn given_processor_check_when_rustc_runs_then_target_folder_is_made_before_it() {
    let Some(workflow) = workflow() else {
        eprintln!("no .github folder in this copy of the package: test skipped");
        return;
    };
    let mkdir = workflow
        .find("mkdir -p target\n")
        .expect("the workflow makes the target folder");
    let rustc = workflow
        .find("rustc --edition 2021 tests/c-archives/cpu.rs")
        .expect("the workflow compiles the processor check");
    assert!(
        mkdir < rustc,
        "mkdir -p target comes before the rustc command"
    );
}

#[test]
fn given_workflow_when_pip_installs_then_only_the_venv_python_runs_it() {
    let Some(workflow) = workflow() else {
        eprintln!("no .github folder in this copy of the package: test skipped");
        return;
    };
    let installs: Vec<&str> = workflow
        .lines()
        .filter(|line| line.contains("-m pip install"))
        .collect();
    assert!(!installs.is_empty(), "the workflow installs pytest");
    for line in installs {
        assert!(
            line.contains("$venv_py"),
            "pip install outside the virtual environment: {line}"
        );
    }
    assert!(
        !workflow.contains("python3 -m pip"),
        "no step calls the system pip"
    );
}
