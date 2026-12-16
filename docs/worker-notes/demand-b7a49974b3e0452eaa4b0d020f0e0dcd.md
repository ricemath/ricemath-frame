Plan: add frame3d_{rotation,local_stiffness,global_stiffness,amplify_p_delta_af,combine} (+_f32) to the python ctypes layer and the pyo3 module.
Prove agreement with Rust in a Rust test. solve, solve_p_delta_gs and member_end_forces stay left out (no C ABI layout). Update the doc.
Done: pyo3 + ctypes + stubs + tests/python_frame3d.rs + doc rows. Gate running (target/gate.log).
- 2026-12-16T09:32:19Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/expansion/x43-3-d-frame-analysis.md, docs/worker-notes/demand-b7a49974b3e0452eaa4b0d020f0e0dcd.md, python/pyo3/src/functions.rs, python/pyrmathframe/__init__.pyi, python/pyrmathframe/_functions.py, python/pyrmathframe/_native.py, tests/python_frame3d.rs.
