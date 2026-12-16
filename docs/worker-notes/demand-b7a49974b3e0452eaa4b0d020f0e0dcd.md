Plan: add frame3d_{rotation,local_stiffness,global_stiffness,amplify_p_delta_af,combine} (+_f32) to the python ctypes layer and the pyo3 module.
Prove agreement with Rust in a Rust test. solve, solve_p_delta_gs and member_end_forces stay left out (no C ABI layout). Update the doc.
Done: pyo3 + ctypes + stubs + tests/python_frame3d.rs + doc rows. Gate running (target/gate.log).
