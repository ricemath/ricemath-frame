# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` are the template for the other libraries.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Meaning | Files |
| --- | --- | --- |
| `LIB_CRATE` | Name of the main crate (`ricemath-frame`) | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library (`ricemath-frame-capi`) | all three |
| `LIB_CAPI_FILE` | File stem of the C library (`ricemath_frame_capi`) | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | Name of the C header (`ricemath_frame.h`) | `c-release.yml` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate (`ricemath-frame-wasm`) | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package (`pyrmathframe`) | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay (`fixture_results`) | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Package test

The jobs `native`, `musl` and `emulated` of `release-ci.yml` run `cargo package --locked`, check that there is exactly one `.crate` file, unpack it and run the tests of the main crate in the unpacked folder (`--release`; `cross test` with `CROSS_CONFIG` = `.github/cross.toml` in the emulated job). The copy of the core crate into the unpacked folder is for this test only, until `ricemath-core` 0.1.3 is on crates.io.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-roots`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
