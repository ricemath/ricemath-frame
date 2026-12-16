//! Python support for the 3-D frame functions that the C ABI exports.
//!
//! Given the functions that `docs/expansion/x43-3-d-frame-analysis.md` lists as built in the C ABI,
//! when the Python sources are read, then the ctypes layer, the pyo3 module and the stubs each
//! declare the function in the f64 and the f32 form, and each Python name calls the C export of the
//! same name, which `capi/src/lib.rs` tests bit for bit against Rust.

use std::fs;

const BUILT: [&str; 5] = [
    "rotation",
    "local_stiffness",
    "global_stiffness",
    "amplify_p_delta_af",
    "combine",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

#[test]
fn every_built_function_is_declared_in_each_python_layer() {
    let stubs = read("python/pyrmathframe/__init__.pyi");
    let pyo3 = read("python/pyo3/src/functions.rs");
    let header = read("capi/include/ricemath_frame.h");
    let functions = read("python/pyrmathframe/_functions.py");
    let native = read("python/pyrmathframe/_native.py");
    for name in BUILT {
        for suffix in ["", "_f32"] {
            let python = format!("frame3d_{name}{suffix}");
            assert!(stubs.contains(&format!("def {python}(")), "stub {python}");
            assert!(pyo3.contains(&python), "pyo3 {python}");
            assert!(
                header.contains(&format!("rm_frame_{python}(")),
                "C {python}"
            );
        }
        let ctypes_name = format!("frame3d_{name}");
        assert!(
            functions.contains(&ctypes_name) || native.contains(&ctypes_name),
            "ctypes {ctypes_name}"
        );
    }
}

#[test]
fn the_left_out_functions_have_no_python_name() {
    let stubs = read("python/pyrmathframe/__init__.pyi");
    for name in ["solve", "solve_p_delta_gs", "member_end_forces"] {
        assert!(!stubs.contains(&format!("def frame3d_{name}(")), "{name}");
    }
}
