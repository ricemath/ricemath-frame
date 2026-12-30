# Release 0.2.0: tags, commands and checks

This page is for the owner. It is written before the release; no tag exists and nothing is published.
Every package file has the version 0.2.0 (`tests/release_versions.rs` fails when two differ).
Until the release, a sentence that tells what a user can install today names 0.1.2.

## Before the first tag

1. The crate `ricemath-core` 0.1.3 must be on crates.io. `Cargo.toml` and `python/pyo3/Cargo.toml` need it, and `[patch.crates-io]` points to the checked copy until then. When it is published, remove the patch entry and the path dependency, then run `cargo package --locked`.
2. `tools/gate.sh` ends with `GATE GREEN` on the commit to tag.
3. `CHANGELOG.md` has the section `Rust 0.2.0` with no date. Write the date of the release in it and in the pages that name the newest release.
4. Everything below runs from the commit on `main` that the gate approved. Tag that one commit for all registries.

## Order, tags and commands

Do the steps in this order. Wait for each check before the next step: the later packages call the Rust library or the C library.

| Step | Registry | Tag | Command or workflow | Check after the release |
| --- | --- | --- | --- | --- |
| 1 | crates.io (Rust) | `v0.2.0` | `cargo publish` for `ricemath-frame` from a clean checkout (run `cargo publish --dry-run` first); the tag `v0.2.0` also starts `release.yml`, `c-release.yml`, `maven.yml`, `nuget.yml` and `cpan.yml` | `cargo search ricemath-frame` shows 0.2.0; in an empty project `cargo add ricemath-frame@0.2.0` then `cargo build` passes |
| 2 | PyPI (Python) | `py-v0.2.0` | push the tag; `wheels.yml` uploads with trusted publishing (`docs/python-release.md`) | in a new virtual environment `pip install ricemath-frame==0.2.0`, then import it and call one function |
| 3 | npm (JavaScript and Excel add-in) | `npm-v0.2.0` | push the tag; `npm.yml` publishes | `npm view` of the package shows 0.2.0; install it in an empty folder and load it |
| 4 | Go module proxy | `go/v0.2.0` | push the tag (the module is in the folder `go/`) | in an empty module `go get ricemath.com/frame@v0.2.0`, then `go build` |
| 5 | CPAN (Perl) | `v0.2.0` (or `perl-v0.2.0` for this registry only) | `cpan.yml` | `cpanm Math::RiceMath::Frame@0.2.0` (the distribution `Math-RiceMath-Frame-v0.2.0`) and run its tests |
| 6 | NuGet (C#) | `v0.2.0` | `nuget.yml` | `dotnet add package RiceMath.Frame --version 0.2.0` in an empty project and build it |
| 7 | Maven (Java) | `v0.2.0` | `maven.yml` | resolve the artifact version 0.2.0 from an empty project and compile one call |
| 8 | C library archives (GitHub release assets) | `v0.2.0` (or `c-v0.2.0`) | `c-release.yml` | download one archive, run its check of the SONAME and call one function |

Notes:

- A tag `v0.2.0` starts several workflows at once (steps 1, 5, 6, 7 and 8). Read the result of each workflow run; a green run of one does not mean the others passed.
- The packages for R, MATLAB, Fortran, Ada, COBOL and Excel (`excel-xll`) have no registry workflow in this repository. They carry the version 0.2.0 and a user builds them from the tag. Do not tell users that they are on a registry.
- No command on this page is run by the factory. The owner runs the publish commands.

## Check of the whole release

1. Each check of the table passes with the version 0.2.0 and no other.
2. The same example call (a beam with one load) gives the same numbers in Rust, Python, JavaScript, Go, Perl, C#, Java and the C library.
3. `README.md`, the pages in `docs/` and the language pages name 0.2.0 as the newest release. Change the sentences that name 0.1.2 as the version to install only after step 1 to 8 pass.

## If a registry fails after another has the version

A published version cannot be replaced or reused on crates.io, PyPI, npm, NuGet or Maven. Do not delete a tag and push it again. If a registry fails:

1. Stop. Do not start the steps after the failed one. Write down which registries have 0.2.0.
2. Read the log of the failed workflow and find the cause (a missing secret, a trusted publisher not set, a network error, a package check).
3. If the failure was before the upload (the registry has no 0.2.0), fix the cause and run the workflow again with `workflow_dispatch` on the same tag, or push the missing tag of that registry on the same commit. The code does not change.
4. If the upload was partial or the package is wrong, do not reuse 0.2.0 there. Yank or deprecate the bad version where the registry allows it (`cargo yank`, `npm deprecate`, the PyPI yank, NuGet unlist), raise the version of every package file to 0.2.1, add a section 0.2.1 to `CHANGELOG.md`, and release all registries again in the order above. The registries that have a good 0.2.0 stay as they are.
5. If a registry for a later step has a version that depends on the failed one (for example a package that calls the Rust library), check it after the repair; yank it too when it does not work.
6. Write the result in `CHANGELOG.md` only when a user can see it, in one plain sentence.
