# Worker notes demand-2abb59ead9314478a2f54249ffef00ff
Plan: switch python/pyproject.toml to maturin (pyo3, abi3, module pyrmframe._native_pyo3), keep ctypes layer + capi lib in wheel,
wheels.yml to maturin-action, gate wheel step (build wheel, fresh venv, assert _native_pyo3, run replay), docs/python.md note,
plain pytest test python/tests/test_pyo3_wheel.py for the criteria.
- pyproject now maturin; removed tracked build junk + setup.py; trying maturin build offline
- 2026-12-07T22:25:26Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-2abb59ead9314478a2f54249ffef00ff.md, python/.gitignore, python/build/lib.linux-x86_64-cpython-314/pyrmframe/__init__.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/__init__.pyi, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_errors.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_functions.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_lib/libricemath_frame_capi.so, python/build/lib.linux-x86_64-cpython-314/pyrmframe/_native.py, python/build/lib.linux-x86_64-cpython-314/pyrmframe/py.typed, python/pyproject.toml, python/pyrmframe.egg-info/PKG-INFO, python/pyrmframe.egg-info/SOURCES.txt.
- wrote test_bdd_pyo3_wheel.py and wheels.yml (maturin-action); next gate step
