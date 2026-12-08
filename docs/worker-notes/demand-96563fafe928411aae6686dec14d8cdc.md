# FRAME-PYPI-VERSION-0-1-1
- Plan: set 0.1.1 in all manifests, own lock entries, constants and docs that state the current version.
- Add a gate check: python/pyproject.toml version must equal root Cargo.toml version, with a self-test.
- Keep history text of 0.1.0 and publish = false.
