# Worker notes: FRAME-PYTHON-PYO3-PYRMFRAME-3, post-check fix

- Fix pyright reportArgumentType at python/tests/test_bdd_pyo3_wheel.py:65-66: `native.__file__` is `str | None`.
- Fix: bind it to a local, assert it is not None, then build the Path. No behaviour change.
- Next: run pyright and ruff on the file, then tools/gate.sh.
