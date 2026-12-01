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
