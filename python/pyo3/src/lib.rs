//! The pyo3 extension module `pyrmathframe._native_pyo3` over `ricemath-frame`.
//!
//! This part holds the exception classes. They have the names, the base classes and the
//! fields of the classes of `python/pyrmathframe/_errors.py` (the ctypes layer), and a status
//! code maps to the same class as there: the kind is the low byte of the status, the
//! argument position (if any) is the rest minus 1.

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_frame::Error;

mod functions;
mod keep;

/// The full name of the module; it is the `__module__` of each class.
const MODULE: &str = "pyrmathframe._native_pyo3";

/// The kind names of `rm_frame_error_kind_name`, by kind number (0 to 9).
const KIND_NAMES: [&str; 10] = [
    "ok",
    "invalid_input",
    "unstable",
    "no_value",
    "null_pointer",
    "panic",
    "unknown_error",
    "bad_std_dev",
    "bad_correlation",
    "unavailable",
];

/// The subclasses of `FrameError`: name, kind number (0: no kind), Python base and doc.
#[rustfmt::skip]
const SUBCLASSES: [(&str, i32, &str, &str); 9] = [
    ("InvalidInputError", 1, "ValueError", "An input is invalid."),
    ("UnstableError", 2, "ArithmeticError", "The model is unstable."),
    ("NoValueError", 3, "ArithmeticError", "No finite result exists."),
    ("NullPointerError", 4, "ValueError", "A required pointer is null."),
    ("PanicError", 5, "RuntimeError", "The core call panicked."),
    ("UnknownError", 0, "RuntimeError", "An unrecognized core error."),
    ("BadStdDevError", 7, "ValueError", "A std_dev is negative, infinite or NaN; `name` is the input."),
    ("BadCorrelationError", 8, "ValueError", "The correlation matrix is not valid."),
    ("UnavailableError", 9, "ArithmeticError", "Every output is unavailable: no correct std_dev exists."),
];

/// The first kind number of the uncertain-value errors; they are in `UNCERTAIN_KINDS`, not in `KINDS`.
const FIRST_UNCERTAIN_KIND: i32 = 7;

/// The detail fields that are `None` for each error that this module raises.
const UNSET: [&str; 4] = ["expected", "found", "expected_value", "found_value"];

/// The classes of the module, made once per interpreter.
#[derive(Debug)]
struct Classes {
    /// `FrameError` and the subclasses, in the order of [`SUBCLASSES`].
    all: Vec<(&'static str, Py<PyType>)>,
    /// The `KINDS` dictionary: kind number to class.
    kinds: Py<PyDict>,
    /// The `UNCERTAIN_KINDS` dictionary: kind number (7 to 9) to class.
    uncertain: Py<PyDict>,
    /// The class of a status with no kind in `KINDS`.
    unknown: Py<PyType>,
}

/// The classes of the module.
static CLASSES: PyOnceLock<Classes> = PyOnceLock::new();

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
    Ok(py
        .get_type::<PyType>()
        .call1((name, bases, namespace))?
        .cast_into::<PyType>()?)
}

/// Makes `FrameError`, its subclasses and `KINDS`.
fn make_classes(py: Python<'_>) -> PyResult<Classes> {
    let builtins = py.import("builtins")?;
    let doc = "A C call failed; the fields copy the status code and the detail.";
    let frame = make_class(
        py,
        "FrameError",
        PyTuple::new(py, [builtins.getattr("Exception")?])?,
        doc,
    )?;
    let kinds = PyDict::new(py);
    let uncertain = PyDict::new(py);
    let mut all = vec![("FrameError", frame.clone().unbind())];
    let mut unknown = frame.clone();
    for (name, kind, base, doc) in SUBCLASSES {
        let class = make_class(
            py,
            name,
            PyTuple::new(py, [frame.as_any().clone(), builtins.getattr(base)?])?,
            doc,
        )?;
        if kind == 0 {
            unknown = class.clone();
        } else if kind >= FIRST_UNCERTAIN_KIND {
            uncertain.set_item(kind, &class)?;
        } else {
            kinds.set_item(kind, &class)?;
        }
        all.push((name, class.unbind()));
    }
    Ok(Classes {
        all,
        kinds: kinds.unbind(),
        uncertain: uncertain.unbind(),
        unknown: unknown.unbind(),
    })
}

/// The classes of the module, made on the first call.
fn classes(py: Python<'_>) -> PyResult<&Classes> {
    CLASSES.get_or_try_init(py, || make_classes(py))
}

/// The exception of `status` with the detail `name`, `reason` and `index`: the class of
/// the kind, or `UnknownError`.
fn frame_error(
    py: Python<'_>,
    status: i32,
    name: &str,
    reason: &str,
    index: Option<u64>,
) -> PyResult<PyErr> {
    let classes = classes(py)?;
    let kind = status & 255;
    let class = match classes.kinds.bind(py).get_item(kind)? {
        Some(class) => class.cast_into::<PyType>()?,
        None => classes.unknown.bind(py).clone(),
    };
    let kind_name = usize::try_from(kind)
        .ok()
        .and_then(|k| KIND_NAMES.get(k))
        .unwrap_or(&"unknown");
    let error = class.call1((format!("{kind_name} ({status}): {name}: {reason}"),))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    error.setattr("position", (status >= 256).then_some((status >> 8) - 1))?;
    error.setattr("index", index)?;
    for field in UNSET {
        error.setattr(field, py.None())?;
    }
    Ok(PyErr::from_value(error))
}

/// The Python exception of a core error, with the status and the detail of the C library.
fn core_error(py: Python<'_>, error: &Error) -> PyErr {
    let (status, name, reason, index) = match *error {
        Error::InvalidInput { name, reason } => (1, name, reason, None),
        Error::Unstable { dof } => (2, "", "", u64::try_from(dof).ok()),
        Error::NoValue { reason } => (3, "", reason, None),
        _ => (6, "", "", None),
    };
    frame_error(py, status, name, reason, index).unwrap_or_else(|failure| failure)
}

/// Raises the exception of `status` with an empty detail; returns `None` for status 0.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(frame_error(py, status, "", "", None)?)
}

/// Raises the exception of a sample core error: `invalid_input`, `unstable` or
/// `no_value`; returns 0 (no error) for any other name.
#[pyfunction]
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

/// The module `pyrmathframe._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let classes = classes(py)?;
    for (name, class) in &classes.all {
        module.add(*name, class.bind(py))?;
    }
    module.add("KINDS", classes.kinds.bind(py))?;
    module.add("UNCERTAIN_KINDS", classes.uncertain.bind(py))?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    functions::add(module)?;
    Ok(())
}
