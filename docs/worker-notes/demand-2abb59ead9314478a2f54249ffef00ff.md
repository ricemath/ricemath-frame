# Worker notes: FRAME-PYTHON-PYO3-PYRMFRAME-3, post-check fix

- Fix pyright reportArgumentType at python/tests/test_bdd_pyo3_wheel.py:65-66: `native.__file__` is `str | None`.
- Fix: bind it to a local, assert it is not None, then build the Path. No behaviour change.
- Next: run pyright and ruff on the file, then tools/gate.sh.
- pyright 0 errors; ruff check and format (tools/lint/ruff.toml) pass. Running tools/gate.sh next.
- 2026-12-07T22:48:00Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2abb59ead9314478a2f54249ffef00ff.md, python/.gitignore, python/build/lib.linux-x86_64-cpython-314/pyrmframe/__init__.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/__init__.pyi, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_errors.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_functions.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_lib/libricemath_frame_capi.so, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_native.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/py.typed, python/pyproject.toml.
