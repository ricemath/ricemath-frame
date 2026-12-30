Plan: (1) c-release.yml: add mkdir -p target before rustc cpu-level; (2) macOS replay steps: python3 -m venv under RUNNER_TEMP, use bin/Scripts python; (3) capi/tests/soname_linux.rs cfg gnu-only + comment; (4) scan both workflows for missing folder/tool/var; (5) tests/c_release_trial_run.rs + CHANGELOG 0.2.0 line. Run only focused tests, not full gate.
- fmt applied to tests/c_release_trial_run.rs; workflow fixes already present in base
- last: committed; focused tests pass; stopping
