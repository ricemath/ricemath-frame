//! The pyo3 extension module `pyrmframe._native_pyo3` over `ricemath-frame`.
//!
//! This part holds the exception classes. They have the names, the base classes and the
//! fields of the classes of `python/pyrmframe/_errors.py` (the ctypes layer), and a status
//! code maps to the same class as there: the kind is the low byte of the status, the
//! argument position (if any) is the rest minus 1.

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_frame::Error;

/// The full name of the module; it is the `__module__` of each class.
const MODULE: &str = "pyrmframe._native_pyo3";

/// The status kind of an invalid input (`RM_FRAME_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// The status kind of an unstable model (`RM_FRAME_UNSTABLE`).
const UNSTABLE: i32 = 2;
/// The status kind of a missing finite result (`RM_FRAME_NO_VALUE`).
const NO_VALUE: i32 = 3;
/// The status kind of an unrecognized core error (`RM_FRAME_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 6;

/// The subclasses of `FrameError`: name, kind number (0: no kind), Python base and doc.
const SUBCLASSES: [(&str, i32, &str, &str); 6] = [
    (
        "InvalidInputError",
        INVALID_INPUT,
        "ValueError",
        "An input is invalid.",
    ),
    (
        "UnstableError",
        UNSTABLE,
        "ArithmeticError",
        "The model is unstable.",
    ),
    (
        "NoValueError",
        NO_VALUE,
        "ArithmeticError",
        "No finite result exists.",
    ),
    (
        "NullPointerError",
        4,
        "ValueError",
        "A required pointer is null.",
    ),
    ("PanicError", 5, "RuntimeError", "The core call panicked."),
    (
        "UnknownError",
        0,
        "RuntimeError",
        "An unrecognized core error.",
    ),
];

/// The classes of the module, made once per interpreter.
#[derive(Debug)]
struct Classes {
    /// `FrameError` and the subclasses, in the order of [`SUBCLASSES`].
    all: Vec<(&'static str, Py<PyType>)>,
    /// The `KINDS` dictionary: kind number to class.
    kinds: Py<PyDict>,
    /// The class of a status with no kind in `KINDS`.
    unknown: Py<PyType>,
}

/// The classes of the module.
static CLASSES: PyOnceLock<Classes> = PyOnceLock::new();

/// The detail fields of one error, as in `rm_frame_error_detail`.
#[derive(Debug, Default)]
struct Detail {
    /// The name of the argument.
    name: &'static str,
    /// What is wrong.
    reason: &'static str,
    /// The expected length.
    expected: Option<u64>,
    /// The found length.
    found: Option<u64>,
    /// The index of the element or degree of freedom.
    index: Option<u64>,
    /// The expected value.
    expected_value: Option<f64>,
    /// The found value.
    found_value: Option<f64>,
}

/// Makes the class `name` with the bases `bases` in this module.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyType>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    let class = py.get_type::<PyType>().call1((name, bases, namespace))?;
    Ok(class.cast_into::<PyType>()?)
}

/// Makes `FrameError`, its subclasses and `KINDS`.
fn make_classes(py: Python<'_>) -> PyResult<Classes> {
    let builtins = py.import("builtins")?;
    let frame = make_class(
        py,
        "FrameError",
        PyTuple::new(py, [builtins.getattr("Exception")?])?,
        "A C call failed; the fields copy the status code and the detail.",
    )?;
    let kinds = PyDict::new(py);
    let mut all = vec![("FrameError", frame.clone().unbind())];
    let mut unknown = frame.clone();
    for (name, kind, base, doc) in SUBCLASSES {
        let bases = PyTuple::new(py, [frame.as_any().clone(), builtins.getattr(base)?])?;
        let class = make_class(py, name, bases, doc)?;
        if kind == 0 {
            unknown = class.clone();
        } else {
            kinds.set_item(kind, &class)?;
        }
        all.push((name, class.unbind()));
    }
    Ok(Classes {
        all,
        kinds: kinds.unbind(),
        unknown: unknown.unbind(),
    })
}

/// The classes of the module, made on the first call.
fn classes(py: Python<'_>) -> PyResult<&Classes> {
    CLASSES.get_or_try_init(py, || make_classes(py))
}

/// The name of the kind of `status`, as `rm_frame_error_kind_name` gives it.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        UNSTABLE => "unstable",
        NO_VALUE => "no_value",
        4 => "null_pointer",
        5 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The exception of `status` with `detail`: the class of the kind, or `UnknownError`.
fn frame_error(py: Python<'_>, status: i32, detail: &Detail) -> PyResult<PyErr> {
    let classes = classes(py)?;
    let kind = status & 255;
    let class = match classes.kinds.bind(py).get_item(kind)? {
        Some(class) => class.cast_into::<PyType>()?,
        None => classes.unknown.bind(py).clone(),
    };
    let kind_name = kind_name(kind);
    let message = format!("{kind_name} ({status}): {}: {}", detail.name, detail.reason);
    let error = class.call1((message,))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", detail.name)?;
    error.setattr("reason", detail.reason)?;
    error.setattr("position", (status >= 256).then_some((status >> 8) - 1))?;
    error.setattr("expected", detail.expected)?;
    error.setattr("found", detail.found)?;
    error.setattr("index", detail.index)?;
    error.setattr("expected_value", detail.expected_value)?;
    error.setattr("found_value", detail.found_value)?;
    Ok(PyErr::from_value(error))
}

/// The status kind and the detail of a core error, as the C library reports them.
fn status_of(error: &Error) -> (i32, Detail) {
    match error {
        Error::InvalidInput { name, reason } => (
            INVALID_INPUT,
            Detail {
                name,
                reason,
                ..Detail::default()
            },
        ),
        Error::Unstable { dof } => (
            UNSTABLE,
            Detail {
                index: u64::try_from(*dof).ok(),
                ..Detail::default()
            },
        ),
        Error::NoValue { reason } => (
            NO_VALUE,
            Detail {
                reason,
                ..Detail::default()
            },
        ),
        _ => (UNKNOWN_ERROR, Detail::default()),
    }
}

/// The Python exception of a core error.
fn core_error(py: Python<'_>, error: &Error) -> PyErr {
    let (status, detail) = status_of(error);
    frame_error(py, status, &detail).unwrap_or_else(|failure| failure)
}

/// Raises the exception of `status` with an empty detail; returns `None` for status 0.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i32) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(frame_error(py, status, &Detail::default())?)
}

/// Raises the exception of a sample core error: `invalid_input`, `unstable` or
/// `no_value`; returns 0 (no error) for any other name.
#[pyfunction]
#[pyo3(name = "_raise_core_error")]
fn raise_core_error(py: Python<'_>, variant: &str) -> PyResult<i32> {
    let error = match variant {
        "invalid_input" => Error::InvalidInput {
            name: "a",
            reason: "sample",
        },
        "unstable" => Error::Unstable { dof: 3 },
        "no_value" => Error::NoValue { reason: "sample" },
        _ => return Ok(0),
    };
    Err(core_error(py, &error))
}

/// The module `pyrmframe._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let classes = classes(py)?;
    for (name, class) in &classes.all {
        module.add(*name, class.bind(py))?;
    }
    module.add("KINDS", classes.kinds.bind(py))?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    Ok(())
}
