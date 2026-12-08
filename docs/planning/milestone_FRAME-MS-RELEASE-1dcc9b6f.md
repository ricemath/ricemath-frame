# Milestone FRAME-MS-RELEASE-1dcc9b6f: Release: the next version

- FRAME-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/frame: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 6d60b565a6d86a546187483cbd208dea55baa548
- FRAME-PYTHON-PYO3-PYRMATHFRAME | Python pyrmathframe by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - FRAME-PYTHON-PYO3-PYRMATHFRAME-1 | pyo3 package python/pyo3 with module pyrmathframe._native_pyo3 and the exception classes of _errors.py | 43f7115d4b7a4177798d106490edb68d5a07b3b5
    - FRAME-PYTHON-WHEEL-PYRMATHFRAME | Python wheel pyrmathframe: the Rust C library inside a platform wheel, import package pyrmathframe, gate step, wheel workflow | e2dcbb603897c48a16a709eded74a924a818dcb6
  - FRAME-PYTHON-PYO3-PYRMATHFRAME-2 | pyo3 functions with the ctypes names, signatures and defaults, import switch in __init__.py, parity test and .pyi stubs | 3044a2a700016499ad9fcda9a2e4862912d147cd
  - FRAME-PYTHON-PYO3-PYRMATHFRAME-3 | pyo3 replay with equal bits, maturin wheel build, wheels.yml, gate wheel step and docs/python.md | 95cf40a12dcc63b9af45de78d011c62a582882ff
