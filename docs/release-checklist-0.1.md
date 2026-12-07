# Release 0.1 owner checklist

Release 0.1.0 is ready for the owner's decision and has not been published. This row runs no
publish command and creates no tag. Only the owner performs the first publish.

## Owner steps

1. Confirm the pure-mechanics scope and the disclaimer text in README, PLAN and the crate docs.
   Address the plan risk that users will design with the results: an engineer checks the model,
   loads and every result used for a structure. Review the open points below before deciding.
2. Review the package contents and fixture sizes below; decide whether to retain fixtures and tools.
   Repeat the package listing after any packaging change and before publishing.
3. Remove `publish = false` from `Cargo.toml` when authorizing the first publish.
4. Run `nice -n 10 tools/gate.sh`; require exit 0 and the final line `GATE GREEN`.
5. Run `cargo package --offline --locked --list` on the clean release checkout and review its contents.
6. Run `cargo publish --dry-run` and review the result.
7. Run `cargo publish` only after the preceding checks pass and the owner approves the release.
8. Tag the published release `v0.1.0`.

## Open points from PLAN

- Citations still have `read: none` and locator `missing`; no book was read. No locator is invented.
- `linalg::ldlt_solve` has unit tests but no fixture rows of its own; truss and frame solver rows
  exercise it indirectly.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint; no 1.85 toolchain build
  has been established here.
- No CI workflow exists; adding one is an owner step. Speed is not measured; the dense solver is O(n^3).

The seed's missing-function/tolerance item is resolved: all function specs are implemented, and the
gate replays their fixtures and compares the validation report. The platform matrix remains later
work in PLAN; this release does not claim measured results for untested platforms.

## Offline package inventory

The list below is stdout from `cargo package --offline --locked --list --allow-dirty` in this
release checkout. Cargo includes `tests/fixtures/` and `tools/`; no packaging exclusion was added.
`Cargo.toml.orig` and `.cargo_vcs_info.json` are Cargo-generated package entries. The final clean
checkout listing must be reviewed again by the owner.

| Fixture file | Bytes (uncompressed) |
|---|---:|
| `tests/fixtures/MANIFEST` | 540 |
| `tests/fixtures/values.tsv` | 352,697 |
| `tests/fixtures/values_f32.tsv` | 426,553 |
| Total | 779,790 |

Package file list:

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-067fb1373b7b4aada3cfd53f82662018.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/diagram.yaml`
- `spec/element.yaml`
- `spec/fixed_end.yaml`
- `spec/frame.yaml`
- `spec/projection.yaml`
- `spec/release.yaml`
- `spec/thermal.yaml`
- `spec/truss.yaml`
- `spec/varying.yaml`
- `src/diagram.rs`
- `src/element.rs`
- `src/error.rs`
- `src/fixed_end.rs`
- `src/float.rs`
- `src/frame.rs`
- `src/lib.rs`
- `src/linalg.rs`
- `src/model.rs`
- `src/projection.rs`
- `src/release.rs`
- `src/thermal.rs`
- `src/truss.rs`
- `src/varying.rs`
- `tests/common/mod.rs`
- `tests/diagram.rs`
- `tests/element.rs`
- `tests/fixed_end.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/frame.rs`
- `tests/release.rs`
- `tests/replay_guard.rs`
- `tests/thermal.rs`
- `tests/truss.rs`
- `tests/varying.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

## crates.io package

`Cargo.toml` has an `include` list. The gate step `crates.io package: file list and size` checks the
list of `cargo package --list --allow-dirty --offline` and the size of a gzip archive of the files.
Output line of the step on this repository:

    crates.io package: 110 files, archive 360862 bytes

Extra paths of the include list (tuple `EXTRA` of the gate step) and the test that reads each:

- `/docs/guide/*.md`: `tests/doc_examples.rs` (`include_str!`, `guide_pages`, links).
- `/docs/metadata.toml`, `/docs/validation-report.json`: `tests/doc_examples.rs` (`include_str!`).
- `/spec/*.yaml`: `tests/sverif.rs` (`every_spec_function_has_fresh_points`) and guide links.
- `/tools/gate.sh`: `tests/fn_docs.rs` and `tests/lint_standard.rs` (`include_str!`).
- `/tools/lint/check_fn_docs.py`: `tests/fn_docs.rs`.
- `/tools/lint/check_lints.py`: `tests/lint_standard.rs`.
- `/PLAN.md`, `/docs/c-api.md`, `/docs/excel.md`, `/docs/excel-xll.md`, `/docs/go.md`,
  `/docs/matlab.md`, `/docs/perl.md`, `/docs/python.md`, `/docs/wasm.md`: link targets of `README.md`
  and the guide pages, read by `tests/doc_examples.rs` (`readme_and_guide_links_resolve`).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-frame`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-frame-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required
   reviewers.
3. Later versions: set the version in `Cargo.toml`, then push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` runs the gate, checks the tag and publishes only a version that is
   not on crates.io. No token is stored.

Proof (run once, not a gate step). `cargo package --allow-dirty --offline`, last line:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.48s

`cargo test --offline` in a copy of `package/ricemath-frame-0.1.0/` outside the repository, last line:

    error: test failed, to rerun pass `--test lint_standard`

With `--no-fail-fast`, 28 test targets pass and only `tests/lint_standard.rs` fails (2 of 4 tests:
`repository_matches_standard_and_gate_runs_all_languages`, `self_test_rejects_each_regression`).
The lint checker reads the workspace lint tables of `Cargo.toml` and `.cargo/config.toml`; cargo
rewrites `Cargo.toml` in the package (no `[workspace]`), so no added file fixes these two tests.
This is an open owner point (`NEEDS_OWNER.json`).
