# Worker notes: FRAME-PYTHON-README-FOR-PYPI
Plan: write python/README.md, point pyproject readme to it, add Install to docs/python.md.
The repo forbids Python tests (AGENTS 3.9, project rules), so the README checks go in a Rust test under tests/.
Read docs/python.md, wheels.yml, tests/readme_for_users.rs first.
- README and pyproject done; next docs/python.md Install and Rust test tests/readme_for_python.rs
- docs and test written; running cargo fmt, test, clippy
- new test 8/8 pass, clippy clean; running tools/gate.sh
- gate failed: old prefix string in test; removed it, rerunning gate
- 2026-12-08T18:36:40Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- 2026-12-08T18:37:40Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- 2026-12-08T18:38:40Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- 2026-12-08T18:39:40Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- gate failed on test_docs_name_the_compiled_module wording; restored phrase, rerunning gate
- 2026-12-08T18:41:11Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- 2026-12-08T18:42:11Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- 2026-12-08T18:43:12Z launcher: no commit for 60 s; 572 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-04a27be8fec24ccaa0ebe294c5a66f73.md, python/README.md, python/pyproject.toml, tests/readme_for_python.rs.
- gate green; done
