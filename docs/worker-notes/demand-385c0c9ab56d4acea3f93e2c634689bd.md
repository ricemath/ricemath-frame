# Worker notes: FRAME-RELEASE-WORKFLOWS-PASS-THEIR-TRIAL-RUN

- Plan: read AGENTS.md, c-release.yml, release-ci.yml, capi/tests/soname_linux.rs, CHANGELOG.md.
- Fix 1: add `mkdir -p target` before the rustc cpu-level command.
- Fix 2: replace python3 -m pip with a venv under $RUNNER_TEMP (Scripts on Windows, bin elsewhere).
- Fix 3: gate soname_linux.rs tests to target_os = "linux", target_env = "gnu" with one comment line.
- Add a test in tests/ that reads c-release.yml for the two rules; add CHANGELOG 0.2.0 line.
- Run only focused tests, not the full gate (time limit).
- Edits done: c-release.yml (mkdir, venv, python in pack step), soname_linux.rs cfg. Next: test file, changelog, run cargo test.
- Done: tests c_release_trial_run (2) pass; soname_linux (5) and c_release_workflow (2) pass. Stopping.
