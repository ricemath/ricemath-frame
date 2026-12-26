start: read AGENTS.md, Cargo.toml include, gate.sh; then edit Cargo.toml include, gate.sh step, release-ci.yml, test, CHANGELOG.
plan: exclude repo tests in Cargo.toml include; split frame3d baseline assert to tests/frame3d_repo.rs; gate step; release-ci; capi test; changelog
gate step + Cargo include done, package test 398 pass; now release-ci.yml
release-ci, cross.toml done; now capi test, changelog, docs, aarch64 check
all done: gate step verified (398 tests), capi test 4 pass, node prereq 82 pass
