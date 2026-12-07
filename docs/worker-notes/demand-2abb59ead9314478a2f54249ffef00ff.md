# Worker notes demand-2abb59ead9314478a2f54249ffef00ff
Plan: switch python/pyproject.toml to maturin (pyo3, abi3, module pyrmframe._native_pyo3), keep ctypes layer + capi lib in wheel,
wheels.yml to maturin-action, gate wheel step (build wheel, fresh venv, assert _native_pyo3, run replay), docs/python.md note,
plain pytest test python/tests/test_pyo3_wheel.py for the criteria.
- pyproject now maturin; removed tracked build junk + setup.py; trying maturin build offline
