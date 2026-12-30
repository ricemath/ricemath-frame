//! The C release workflow makes its folders before use and runs pip only inside a virtual environment.

const WORKFLOW: &str = include_str!("../.github/workflows/c-release.yml");

#[test]
fn given_processor_check_when_rustc_runs_then_target_folder_is_made_before_it() {
    let mkdir = WORKFLOW
        .find("mkdir -p target\n")
        .expect("the workflow makes the target folder");
    let rustc = WORKFLOW
        .find("rustc --edition 2021 tests/c-archives/cpu.rs")
        .expect("the workflow compiles the processor check");
    assert!(
        mkdir < rustc,
        "mkdir -p target comes before the rustc command"
    );
}

#[test]
fn given_workflow_when_pip_installs_then_only_the_venv_python_runs_it() {
    let installs: Vec<&str> = WORKFLOW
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
        !WORKFLOW.contains("python3 -m pip"),
        "no step calls the system pip"
    );
}
