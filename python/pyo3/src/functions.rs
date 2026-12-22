//! The public functions of `pyrmathframe._native_pyo3`.
//!
//! Each function has the name, the parameter names and the order of the function of the
//! ctypes layer (`python/pyrmathframe/_functions.py`), in the f64 form and the `_f32` form. A
//! failed call raises the class of the C status, with the same status number. The code is
//! grouped by the source module of the core function that the C library calls.
//!
//! A slice input is read through the Python buffer protocol when the buffer is C-contiguous
//! and holds items of the precision of the function; any other object is read item by
//! item, as the ctypes layer reads it. The math runs with the GIL released.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PySlice, PyTuple};
use ricemath_frame::{
    Bar, Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss,
};

use super::frame_error;

/// A precision of the functions: `f64` or `f32`.
trait Value: Float + Element + Send + Sync {}
impl<T: Float + Element + Send + Sync> Value for T {}

/// The model field names that the C library reports as the argument `model`.
const MODEL_FIELDS: [&str; 6] = [
    "nodes",
    "bars",
    "members",
    "supports",
    "loads",
    "member_loads",
];

/// The status of kind `kind` at the argument `name` of the C argument list `inputs`.
fn position(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .position(|input| *input == name)
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|offset| kind.checked_add(offset))
        .unwrap_or(kind)
}

/// The exception of a core error, with the status that the C library gives for `inputs`.
fn fail(py: Python<'_>, error: &Error, inputs: &[&str]) -> PyErr {
    let (status, name, reason, index) = match *error {
        Error::InvalidInput { name, reason } => {
            let argument = if MODEL_FIELDS.contains(&name) {
                "model"
            } else {
                name
            };
            (position(1, argument, inputs), name, reason, None)
        }
        Error::Unstable { dof } => (2, "", "", u64::try_from(dof).ok()),
        Error::NoValue { reason } => (3, "", reason, None),
        _ => (6, "", "", None),
    };
    frame_error(py, status, name, reason, index).unwrap_or_else(|failure| failure)
}

/// The release of a C release code; another code raises `InvalidInputError`.
fn release(py: Python<'_>, code: i32, inputs: &[&str]) -> PyResult<Release> {
    match code {
        0 => Ok(Release::Neither),
        1 => Ok(Release::Start),
        2 => Ok(Release::End),
        3 => Ok(Release::Both),
        _ => Err(frame_error(
            py,
            position(1, "release", inputs),
            "release",
            "the code is not 0, 1, 2 or 3",
            None,
        )?),
    }
}

/// The values of a slice input: a C-contiguous buffer of `T`, else each item as a float.
fn values<T: Value>(object: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(object)
        && buffer.is_c_contiguous()
    {
        return buffer.to_vec(object.py());
    }
    object
        .try_iter()?
        .map(|item| item.and_then(|v| v.extract::<f64>()).map(T::from_f64))
        .collect()
}

/// The `N` values of a fixed-length input; another length raises `ValueError`.
fn fixed<T: Value, const N: usize>(object: &Bound<'_, PyAny>) -> PyResult<[T; N]> {
    <[T; N]>::try_from(values::<T>(object)?)
        .map_err(|_| PyValueError::new_err(format!("expected {N} values")))
}

/// A float scalar input in the precision `T`.
fn scalar<T: Value>(object: &Bound<'_, PyAny>) -> PyResult<T> {
    Ok(T::from_f64(object.extract::<f64>()?))
}

/// A tuple of the values `v` as Python floats.
fn vector<T: Value>(py: Python<'_>, v: &[T]) -> PyResult<Py<PyAny>> {
    Ok(PyTuple::new(py, v.iter().map(|x| x.to_f64()))?
        .into_any()
        .unbind())
}

/// The value `v` as a Python float.
fn real<T: Value>(py: Python<'_>, v: &T) -> PyResult<Py<PyAny>> {
    Ok(v.to_f64().into_pyobject(py)?.into_any().unbind())
}

/// A tuple of the rows of `m`, each a tuple of Python floats.
fn matrix<T: Value, const N: usize>(py: Python<'_>, m: &[[T; N]; N]) -> PyResult<Py<PyAny>> {
    let rows = m
        .iter()
        .map(|row| PyTuple::new(py, row.iter().map(|x| x.to_f64())))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new(py, rows)?.into_any().unbind())
}

/// Writes `v` into the writable input `object` (`object[:] = v`) after a successful call.
fn write<T: Value>(object: &Bound<'_, PyAny>, v: &[T]) -> PyResult<()> {
    let py = object.py();
    object.set_item(
        PySlice::full(py),
        PyList::new(py, v.iter().map(|x| x.to_f64()))?,
    )
}

/// Converts one argument by its kind, as the ctypes layer does.
macro_rules! convert {
    (scalar, $t:ty, $arg:ident, $py:ident, $inputs:ident) => {
        scalar::<$t>($arg)?
    };
    (point, $t:ty, $arg:ident, $py:ident, $inputs:ident) => {
        fixed::<$t, 2>($arg)?
    };
    (four, $t:ty, $arg:ident, $py:ident, $inputs:ident) => {
        fixed::<$t, 4>($arg)?
    };
    (six, $t:ty, $arg:ident, $py:ident, $inputs:ident) => {
        fixed::<$t, 6>($arg)?
    };
    (triple, $t:ty, $arg:ident, $py:ident, $inputs:ident) => {
        fixed::<$t, 3>($arg)?
    };
    (release, $t:ty, $arg:ident, $py:ident, $inputs:ident) => {
        release($py, $arg.extract::<i32>()?, $inputs)?
    };
}

/// Makes the f64 and the f32 function of a core function with a fixed-size result.
macro_rules! export {
    ($path:path, $out:ident, $f64:ident, $f32:ident, ($($arg:ident: $kind:ident),+)) => {
        export!(@one $path, $out, $f64, f64, ($($arg: $kind),+));
        export!(@one $path, $out, $f32, f32, ($($arg: $kind),+));
    };
    (@one $path:path, $out:ident, $name:ident, $t:ty, ($($arg:ident: $kind:ident),+)) => {
        #[doc = concat!("Calls `", stringify!($path), "` in `", stringify!($t), "`.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            let inputs: &[&str] = &[$(stringify!($arg),)+ "out"];
            $(let $arg = convert!($kind, $t, $arg, py, inputs);)+
            let value = py.detach(move || $path($($arg),+)).map_err(|e| fail(py, &e, inputs))?;
            $out(py, &value)
        }
    };
}

/// Makes the f64 and the f32 function of a generic function that takes the arguments.
macro_rules! pair {
    ($generic:ident, $f64:ident, $f32:ident, ($($arg:ident),+)) => {
        #[doc = concat!("The f64 form of `", stringify!($f64), "`.")]
        #[pyfunction]
        fn $f64(py: Python<'_>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $generic::<f64>(py, $($arg),+)
        }
        #[doc = concat!("The f32 form of `", stringify!($f64), "`.")]
        #[pyfunction]
        fn $f32(py: Python<'_>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $generic::<f32>(py, $($arg),+)
        }
    };
}

// Source module `element`.
#[rustfmt::skip]
export!(ricemath_frame::element::frame_local_stiffness, matrix, frame_local_stiffness, frame_local_stiffness_f32, (e: scalar, a: scalar, i: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::element::frame_global_stiffness, matrix, frame_global_stiffness, frame_global_stiffness_f32, (e: scalar, a: scalar, i: scalar, start: point, end: point));
#[rustfmt::skip]
export!(ricemath_frame::element::truss_global_stiffness, matrix, truss_global_stiffness, truss_global_stiffness_f32, (e: scalar, a: scalar, start: point, end: point));
#[rustfmt::skip]
export!(ricemath_frame::element::frame_local_geometric_stiffness, matrix, frame_local_geometric_stiffness, frame_local_geometric_stiffness_f32, (n: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::element::frame_global_geometric_stiffness, matrix, frame_global_geometric_stiffness, frame_global_geometric_stiffness_f32, (n: scalar, start: point, end: point));

// Source module `fixed_end`.
#[rustfmt::skip]
export!(ricemath_frame::fixed_end::fef_uniform, vector, fef_uniform, fef_uniform_f32, (w: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::fixed_end::fef_partial_uniform, vector, fef_partial_uniform, fef_partial_uniform_f32, (w: scalar, a: scalar, b: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::fixed_end::fef_point, vector, fef_point, fef_point_f32, (p: scalar, a: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::fixed_end::fef_couple, vector, fef_couple, fef_couple_f32, (m: scalar, a: scalar, l: scalar));

// Source module `projection`.
#[rustfmt::skip]
export!(ricemath_frame::projection::local_load, vector, local_load, local_load_f32, (qx: scalar, qy: scalar, start: point, end: point));
#[rustfmt::skip]
export!(ricemath_frame::projection::projected_load, vector, projected_load, projected_load_f32, (qy: scalar, start: point, end: point));

// Source module `release`.
#[rustfmt::skip]
export!(ricemath_frame::release::released_local_stiffness, matrix, released_local_stiffness, released_local_stiffness_f32, (e: scalar, a: scalar, i: scalar, l: scalar, release: release));
#[rustfmt::skip]
export!(ricemath_frame::release::timoshenko_local_stiffness, matrix, timoshenko_local_stiffness, timoshenko_local_stiffness_f32, (e: scalar, g: scalar, a: scalar, a_shear: scalar, i: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::release::timoshenko_global_stiffness, matrix, timoshenko_global_stiffness, timoshenko_global_stiffness_f32, (e: scalar, g: scalar, a: scalar, a_shear: scalar, i: scalar, start: point, end: point));
#[rustfmt::skip]
export!(ricemath_frame::release::released_fixed_end, vector, released_fixed_end, released_fixed_end_f32, (l: scalar, fef: six, release: release));
#[rustfmt::skip]
export!(ricemath_frame::release::spring_local_stiffness, matrix, spring_local_stiffness, spring_local_stiffness_f32, (e: scalar, a: scalar, i: scalar, l: scalar, k1: scalar, k2: scalar));
#[rustfmt::skip]
export!(ricemath_frame::release::spring_fixed_end, vector, spring_fixed_end, spring_fixed_end_f32, (e: scalar, i: scalar, l: scalar, k1: scalar, k2: scalar, fef: six));

// Source module `varying`.
#[rustfmt::skip]
export!(ricemath_frame::varying::fef_linear, vector, fef_linear, fef_linear_f32, (w1: scalar, w2: scalar, a: scalar, b: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::varying::fef_axial_uniform, vector, fef_axial_uniform, fef_axial_uniform_f32, (n: scalar, l: scalar));
#[rustfmt::skip]
export!(ricemath_frame::varying::fef_axial_point, vector, fef_axial_point, fef_axial_point_f32, (p: scalar, a: scalar, l: scalar));

// Source module `thermal`.
#[rustfmt::skip]
export!(ricemath_frame::thermal::fef_thermal, vector, fef_thermal, fef_thermal_f32, (e: scalar, a: scalar, i: scalar, alpha: scalar, dt: scalar, dt_grad: scalar, depth: scalar));

// Source module `diagram`.
/// Calls `section_deflection_linear` with the load `[w1, w2, a, b]`, as the C library does.
fn deflection_linear<T: Float>(
    d: [T; 6],
    e: T,
    i: T,
    load: [T; 4],
    l: T,
    x: T,
) -> Result<[T; 2], Error> {
    let [w1, w2, a, b] = load;
    let load = ricemath_frame::diagram::LinearLoad { w1, w2, a, b };
    ricemath_frame::diagram::section_deflection_linear(d, e, i, load, l, x)
}
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_forces, vector, section_forces, section_forces_f32, (q: six, w: scalar, n: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_deflection, vector, section_deflection, section_deflection_f32, (d: six, e: scalar, i: scalar, w: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_forces_point, vector, section_forces_point, section_forces_point_f32, (q: six, p: scalar, a: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_forces_linear, vector, section_forces_linear, section_forces_linear_f32, (q: six, w1: scalar, w2: scalar, a: scalar, b: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_forces_couple, vector, section_forces_couple, section_forces_couple_f32, (q: six, m: scalar, a: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_deflection_point, vector, section_deflection_point, section_deflection_point_f32, (d: six, e: scalar, i: scalar, p: scalar, a: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(ricemath_frame::diagram::section_deflection_couple, vector, section_deflection_couple, section_deflection_couple_f32, (d: six, e: scalar, i: scalar, m: scalar, a: scalar, l: scalar, x: scalar));
#[rustfmt::skip]
export!(deflection_linear, vector, section_deflection_linear, section_deflection_linear_f32, (d: six, e: scalar, i: scalar, load: four, l: scalar, x: scalar));

// Source module `linalg`.
/// Solves `A x = b` and returns `x`; `a` and `b` are slice inputs.
fn ldlt<T: Value>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["a", "a_len", "b", "n"];
    let mut a = values::<T>(a)?;
    let mut b = values::<T>(b)?;
    let x = py
        .detach(move || ricemath_frame::linalg::ldlt_solve(&mut a, &mut b).map(|()| b))
        .map_err(|e| fail(py, &e, inputs))?;
    vector(py, &x)
}
pair!(ldlt, ldlt_solve, ldlt_solve_f32, (a, b));

// Source modules `inclined` and `band`. Each works on copies and returns new tuples.
/// The count `v` as a `usize`, or `ValueError` when it is negative.
fn count(v: &Bound<'_, PyAny>) -> PyResult<usize> {
    v.extract::<usize>()
        .map_err(|_| PyValueError::new_err("a count must be a non-negative integer"))
}

/// The rotation matrix of an inclined support.
fn rotation<T: Value>(
    py: Python<'_>,
    cos: &Bound<'_, PyAny>,
    sin: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["cos", "sin", "out"];
    let (cos, sin) = (scalar::<T>(cos)?, scalar::<T>(sin)?);
    let value =
        ricemath_frame::inclined::inclined_rotation(cos, sin).map_err(|e| fail(py, &e, inputs))?;
    matrix(py, &value)
}
pair!(
    rotation,
    inclined_rotation,
    inclined_rotation_f32,
    (cos, sin)
);

/// Rotates one node of a copy of the system; returns the new `(k, f)`.
fn restrain<T: Value>(
    py: Python<'_>,
    k: &Bound<'_, PyAny>,
    f: &Bound<'_, PyAny>,
    node: &Bound<'_, PyAny>,
    cos: &Bound<'_, PyAny>,
    sin: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["k", "k_len", "f", "n", "node", "cos", "sin"];
    let (mut k, mut f) = (values::<T>(k)?, values::<T>(f)?);
    let (node, cos, sin) = (count(node)?, scalar::<T>(cos)?, scalar::<T>(sin)?);
    let (k, f) = py
        .detach(move || {
            ricemath_frame::inclined::inclined_restrain(&mut k, &mut f, node, cos, sin)
                .map(|()| (k, f))
        })
        .map_err(|e| fail(py, &e, inputs))?;
    Ok(PyTuple::new(py, [vector(py, &k)?, vector(py, &f)?])?
        .into_any()
        .unbind())
}
pair!(
    restrain,
    inclined_restrain,
    inclined_restrain_f32,
    (k, f, node, cos, sin)
);

/// Rotates the local values of one node of a copy of `v` back to global axes.
fn restore<T: Value>(
    py: Python<'_>,
    v: &Bound<'_, PyAny>,
    node: &Bound<'_, PyAny>,
    cos: &Bound<'_, PyAny>,
    sin: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["v", "n", "node", "cos", "sin"];
    let mut v = values::<T>(v)?;
    let (node, cos, sin) = (count(node)?, scalar::<T>(cos)?, scalar::<T>(sin)?);
    let v = py
        .detach(move || {
            ricemath_frame::inclined::inclined_restore(&mut v, node, cos, sin).map(|()| v)
        })
        .map_err(|e| fail(py, &e, inputs))?;
    vector(py, &v)
}
pair!(
    restore,
    inclined_restore,
    inclined_restore_f32,
    (v, node, cos, sin)
);

/// The half-bandwidth of the dense `n x n` matrix `a`.
fn bandwidth<T: Value>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["a", "a_len", "n", "out"];
    let (a, n) = (values::<T>(a)?, count(n)?);
    let bw = py
        .detach(move || ricemath_frame::band::half_bandwidth(&a, n))
        .map_err(|e| fail(py, &e, inputs))?;
    Ok(bw.into_pyobject(py)?.into_any().unbind())
}
pair!(bandwidth, half_bandwidth, half_bandwidth_f32, (a, n));

/// The lower band of the dense `n x n` matrix `a` as a new tuple of `n * (bw + 1)` values.
fn from_dense<T: Value>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    bw: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["a", "a_len", "n", "bw", "band", "band_len"];
    let (a, n, bw) = (values::<T>(a)?, count(n)?, count(bw)?);
    let size = bw
        .checked_add(1)
        .and_then(|w| w.checked_mul(n))
        .ok_or_else(|| PyValueError::new_err("n * (bw + 1) is too large"))?;
    let band = py
        .detach(move || {
            let mut band = vec![T::ZERO; size];
            ricemath_frame::band::band_from_dense(&a, n, bw, &mut band).map(|()| band)
        })
        .map_err(|e| fail(py, &e, inputs))?;
    vector(py, &band)
}
pair!(from_dense, band_from_dense, band_from_dense_f32, (a, n, bw));

/// Solves the banded system on copies and returns `x`.
fn band_solve<T: Value>(
    py: Python<'_>,
    band: &Bound<'_, PyAny>,
    bw: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["band", "band_len", "bw", "b", "n"];
    let (mut band, bw, mut b) = (values::<T>(band)?, count(bw)?, values::<T>(b)?);
    let x = py
        .detach(move || ricemath_frame::band::band_ldlt_solve(&mut band, bw, &mut b).map(|()| b))
        .map_err(|e| fail(py, &e, inputs))?;
    vector(py, &x)
}
pair!(
    band_solve,
    band_ldlt_solve,
    band_ldlt_solve_f32,
    (band, bw, b)
);

// Source module `frame3d`.
#[rustfmt::skip]
export!(ricemath_frame::frame3d::rotation, matrix, frame3d_rotation, frame3d_rotation_f32, (start: triple, end: triple, up: triple));
#[rustfmt::skip]
export!(ricemath_frame::frame3d::local_stiffness, matrix, frame3d_local_stiffness, frame3d_local_stiffness_f32, (e: scalar, g: scalar, area: scalar, iy: scalar, iz: scalar, j: scalar, l: scalar));
/// The global stiffness of a 3-D member from the nine arguments in `args`.
///
/// It takes the arguments as a tuple: a function of nine arguments is too long for the lint.
fn global3<T: Value>(py: Python<'_>, args: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    let inputs = &[
        "e", "g", "area", "iy", "iz", "j", "start", "end", "up", "out",
    ];
    if args.len() != 9 {
        return Err(PyTypeError::new_err("expected 9 arguments"));
    }
    let number = |k: usize| args.get_item(k).and_then(|v| scalar::<T>(&v));
    let point = |k: usize| args.get_item(k).and_then(|v| fixed::<T, 3>(&v));
    let [e, g, area, iy, iz, j] = [0, 1, 2, 3, 4, 5].map(number);
    let (start, end, up) = (point(6)?, point(7)?, point(8)?);
    let (e, g, area, iy, iz, j) = (e?, g?, area?, iy?, iz?, j?);
    let value = py
        .detach(move || {
            ricemath_frame::frame3d::global_stiffness(
                ricemath_frame::frame3d::Section3 {
                    e,
                    g,
                    area,
                    iy,
                    iz,
                    j,
                },
                start,
                end,
                up,
            )
        })
        .map_err(|error| fail(py, &error, inputs))?;
    matrix(py, &value)
}
/// The f64 form of `frame3d_global_stiffness`.
#[pyfunction]
#[pyo3(signature = (*args), text_signature = "(e, g, area, iy, iz, j, start, end, up)")]
fn frame3d_global_stiffness(py: Python<'_>, args: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    global3::<f64>(py, args)
}
/// The f32 form of `frame3d_global_stiffness`.
#[pyfunction]
#[pyo3(signature = (*args), text_signature = "(e, g, area, iy, iz, j, start, end, up)")]
fn frame3d_global_stiffness_f32(py: Python<'_>, args: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    global3::<f32>(py, args)
}
#[rustfmt::skip]
export!(ricemath_frame::frame3d::amplify_p_delta_af, real, frame3d_amplify_p_delta_af, frame3d_amplify_p_delta_af_f32, (first_order: scalar, p: scalar, p_cr: scalar));

/// Linear superposition of the result vectors `cases` with `factors`; at most 64 cases.
fn combine<T: Value>(
    py: Python<'_>,
    cases: &Bound<'_, PyAny>,
    factors: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["cases", "factors", "count", "len", "out"];
    let rows = cases
        .try_iter()?
        .map(|row| row.and_then(|r| values::<T>(&r)))
        .collect::<PyResult<Vec<_>>>()?;
    let factors = values::<T>(factors)?;
    let len = rows.first().map_or(0, Vec::len);
    if rows.len() > 64 {
        let error = Error::InvalidInput {
            name: "count",
            reason: "at most 64 cases are allowed",
        };
        return Err(fail(py, &error, inputs));
    }
    let mut out = vec![T::from_f64(0.0); len];
    let result = py.detach(move || {
        let used: Vec<&[T]> = rows.iter().map(Vec::as_slice).collect();
        ricemath_frame::frame3d::combine(&used, &factors, &mut out).map(|()| out)
    });
    vector(py, &result.map_err(|e| fail(py, &e, inputs))?)
}
pair!(
    combine,
    frame3d_combine,
    frame3d_combine_f32,
    (cases, factors)
);

// Source module `model`.
/// The work slice length for `n` degrees of freedom.
#[pyfunction]
fn work_len(py: Python<'_>, n: usize) -> PyResult<usize> {
    if n.checked_add(1)
        .and_then(|next| n.checked_mul(next))
        .is_none()
    {
        let error = Error::InvalidInput {
            name: "n",
            reason: "n * (n + 1) must fit in usize",
        };
        return Err(fail(py, &error, &["n", "out"]));
    }
    Ok(ricemath_frame::model::work_len(n))
}

/// Checks the slice lengths of a solve; `work`, `disp` and `react` are lengths.
fn slices<T: Value>(
    py: Python<'_>,
    n: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = &["n", "work", "disp", "react", "out"];
    let [n, work, disp, react] = [n, work, disp, react].map(PyAnyMethods::extract::<usize>);
    let (work, disp, react) = (vec![(); work?], vec![(); disp?], vec![(); react?]);
    ricemath_frame::model::check_slices(n?, &work, &disp, &react)
        .map_err(|e| fail(py, &e, inputs))?;
    Ok(py.None())
}
pair!(
    slices,
    check_slices,
    check_slices_f32,
    (n, work, disp, react)
);

/// The rows of `model[key]`, each a list of its fields; a missing key has no rows.
fn rows<'py>(model: &Bound<'py, PyAny>, key: &str) -> PyResult<Vec<Vec<Bound<'py, PyAny>>>> {
    let empty = PyTuple::empty(model.py());
    model
        .call_method1("get", (key, empty))?
        .try_iter()?
        .map(|row| row?.try_iter()?.collect::<PyResult<Vec<_>>>())
        .collect()
}

/// Field `k` of a row; a missing field is 0, as in a ctypes structure.
fn field<V: for<'a, 'py> FromPyObject<'a, 'py> + Default>(
    row: &[Bound<'_, PyAny>],
    k: usize,
) -> PyResult<V> {
    row.get(k).map_or_else(
        || Ok(V::default()),
        |v| v.extract::<V>().map_err(Into::into),
    )
}

/// Field `k` of a row as a value in precision `T`.
fn number<T: Value>(row: &[Bound<'_, PyAny>], k: usize) -> PyResult<T> {
    field::<f64>(row, k).map(T::from_f64)
}

/// Field `k` of a row as `N` values; a missing field is all 0.
fn array<T: Value, const N: usize>(row: &[Bound<'_, PyAny>], k: usize) -> PyResult<[T; N]> {
    row.get(k).map_or(Ok([T::from_f64(0.0); N]), fixed::<T, N>)
}

/// The owned arrays of a model.
#[derive(Debug)]
struct Parts<T> {
    /// Node coordinates.
    nodes: Vec<[T; 2]>,
    /// Truss bars.
    bars: Vec<Bar<T>>,
    /// Frame members.
    members: Vec<Member<T>>,
    /// Supports.
    supports: Vec<Support<T>>,
    /// Nodal loads.
    loads: Vec<NodalLoad<T>>,
    /// Member loads.
    member_loads: Vec<MemberLoad<T>>,
}

impl<T> Default for Parts<T> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            bars: Vec::new(),
            members: Vec::new(),
            supports: Vec::new(),
            loads: Vec::new(),
            member_loads: Vec::new(),
        }
    }
}

impl<T: Value> Parts<T> {
    /// The truss of these arrays.
    fn truss(&self) -> Truss<'_, T> {
        Truss {
            nodes: &self.nodes,
            bars: &self.bars,
            supports: &self.supports,
            loads: &self.loads,
        }
    }

    /// The frame of these arrays.
    fn frame(&self) -> Frame<'_, T> {
        Frame {
            nodes: &self.nodes,
            members: &self.members,
            supports: &self.supports,
            loads: &self.loads,
            member_loads: &self.member_loads,
        }
    }
}

/// Converts the model dictionary `model` in C field order, as the ctypes layer does.
fn parts<T: Value>(
    py: Python<'_>,
    model: &Bound<'_, PyAny>,
    truss: bool,
    inputs: &[&str],
) -> PyResult<Parts<T>> {
    let invalid = |name, reason| fail(py, &Error::InvalidInput { name, reason }, inputs);
    let mut parts = Parts::<T> {
        nodes: rows(model, "nodes")?
            .iter()
            .map(|row| Ok([number(row, 0)?, number(row, 1)?]))
            .collect::<PyResult<_>>()?,
        ..Parts::default()
    };
    if truss {
        for row in rows(model, "bars")? {
            let (start, end) = (field(&row, 0)?, field(&row, 1)?);
            let (e, area) = (number(&row, 2)?, number(&row, 3)?);
            parts.bars.push(Bar {
                start,
                end,
                e,
                area,
            });
        }
    } else {
        for row in rows(model, "members")? {
            let code: i32 = field(&row, 5)?;
            parts.members.push(Member {
                start: field(&row, 0)?,
                end: field(&row, 1)?,
                e: number(&row, 2)?,
                area: number(&row, 3)?,
                inertia: number(&row, 4)?,
                release: release(py, code, &["release"])
                    .map_err(|_| invalid("members", "the code is not 0, 1, 2 or 3"))?,
            });
        }
    }
    for row in rows(model, "supports")? {
        let fix = row.get(1).map_or(Ok(vec![0; 3]), |v| {
            v.try_iter()?
                .map(|f| f?.extract::<i32>())
                .collect::<PyResult<Vec<_>>>()
        })?;
        let fix =
            <[i32; 3]>::try_from(fix).map_err(|_| PyTypeError::new_err("expected 3 flags"))?;
        if !fix.iter().all(|&v| v == 0 || v == 1) {
            return Err(invalid("supports", "a fix flag must be 0 or 1"));
        }
        let node = field(&row, 0)?;
        let spring = array(&row, 2)?;
        parts.supports.push(Support {
            node,
            fix: fix.map(|v| v == 1),
            spring,
        });
    }
    for row in rows(model, "loads")? {
        let (node, force) = (field(&row, 0)?, array(&row, 1)?);
        parts.loads.push(NodalLoad { node, force });
    }
    if !truss {
        for row in rows(model, "member_loads")? {
            let (member, fef) = (field(&row, 0)?, array(&row, 1)?);
            parts.member_loads.push(MemberLoad { member, fef });
        }
    }
    Ok(parts)
}

/// The C argument list of a model function: the model, then each slice and its length.
fn model_inputs(slices: &[&'static str]) -> Vec<&'static str> {
    let mut inputs = vec!["model"];
    for name in slices {
        inputs.extend([*name, "len"]);
    }
    inputs
}

// Source module `truss`.
/// Solves a truss; `work`, `disp` and `react` are written on success.
fn truss_solve_any<T: Value>(
    py: Python<'_>,
    truss: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = model_inputs(&["work", "disp", "react"]);
    let parts = parts::<T>(py, truss, true, &inputs)?;
    let (mut w, mut d, mut r) = (values(work)?, values(disp)?, values(react)?);
    py.detach(|| ricemath_frame::truss::truss_solve(&parts.truss(), &mut w, &mut d, &mut r))
        .map_err(|e| fail(py, &e, &inputs))?;
    write(work, &w)?;
    write(disp, &d)?;
    write(react, &r)?;
    Ok(py.None())
}
pair!(
    truss_solve_any,
    truss_solve,
    truss_solve_f32,
    (truss, work, disp, react)
);

/// Recovers the bar forces into `out`.
fn bar_forces_any<T: Value>(
    py: Python<'_>,
    truss: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = model_inputs(&["disp", "out"]);
    let parts = parts::<T>(py, truss, true, &inputs)?;
    let (d, mut o) = (values::<T>(disp)?, values(out)?);
    py.detach(|| ricemath_frame::truss::bar_forces(&parts.truss(), &d, &mut o))
        .map_err(|e| fail(py, &e, &inputs))?;
    write(out, &o)?;
    Ok(py.None())
}
pair!(
    bar_forces_any,
    bar_forces,
    bar_forces_f32,
    (truss, disp, out)
);

/// Solves a truss with initial bar strains and prescribed displacements.
fn truss_solve_imposed_any<T: Value>(
    py: Python<'_>,
    truss: &Bound<'_, PyAny>,
    strain: &Bound<'_, PyAny>,
    prescribed: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = model_inputs(&["strain", "prescribed", "work", "disp", "react"]);
    let parts = parts::<T>(py, truss, true, &inputs)?;
    let (s, p) = (values::<T>(strain)?, values::<T>(prescribed)?);
    let (mut w, mut d, mut r) = (values(work)?, values(disp)?, values(react)?);
    py.detach(|| {
        ricemath_frame::truss::truss_solve_imposed(&parts.truss(), &s, &p, &mut w, &mut d, &mut r)
    })
    .map_err(|e| fail(py, &e, &inputs))?;
    write(work, &w)?;
    write(disp, &d)?;
    write(react, &r)?;
    Ok(py.None())
}
pair!(
    truss_solve_imposed_any,
    truss_solve_imposed,
    truss_solve_imposed_f32,
    (truss, strain, prescribed, work, disp, react)
);

/// Recovers the bar forces with initial bar strains into `out`.
fn bar_forces_imposed_any<T: Value>(
    py: Python<'_>,
    truss: &Bound<'_, PyAny>,
    strain: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = model_inputs(&["strain", "disp", "out"]);
    let parts = parts::<T>(py, truss, true, &inputs)?;
    let (s, d, mut o) = (values::<T>(strain)?, values::<T>(disp)?, values(out)?);
    py.detach(|| ricemath_frame::truss::bar_forces_imposed(&parts.truss(), &s, &d, &mut o))
        .map_err(|e| fail(py, &e, &inputs))?;
    write(out, &o)?;
    Ok(py.None())
}
pair!(
    bar_forces_imposed_any,
    bar_forces_imposed,
    bar_forces_imposed_f32,
    (truss, strain, disp, out)
);

// Source module `frame`.
/// Solves a frame with the optional `axial` or `prescribed` input of `kind`.
fn frame_solve_kind<T: Value>(
    py: Python<'_>,
    kind: &'static str,
    frame: &Bound<'_, PyAny>,
    extra: Option<&Bound<'_, PyAny>>,
    outputs: [&Bound<'_, PyAny>; 3],
) -> PyResult<Py<PyAny>> {
    let names: &[&str] = if extra.is_some() {
        &[kind, "work", "disp", "react"]
    } else {
        &["work", "disp", "react"]
    };
    let inputs = model_inputs(names);
    let parts = parts::<T>(py, frame, false, &inputs)?;
    let x = extra.map(values::<T>).transpose()?.unwrap_or_default();
    let [work, disp, react] = outputs;
    let has_extra = extra.is_some();
    let (mut w, mut d, mut r) = (values(work)?, values(disp)?, values(react)?);
    py.detach(|| {
        let model = parts.frame();
        match (kind, has_extra) {
            ("axial", true) => {
                ricemath_frame::frame::frame_solve_with_axial(&model, &x, &mut w, &mut d, &mut r)
            }
            (_, true) => {
                ricemath_frame::frame::frame_solve_prescribed(&model, &x, &mut w, &mut d, &mut r)
            }
            _ => ricemath_frame::frame::frame_solve(&model, &mut w, &mut d, &mut r),
        }
    })
    .map_err(|e| fail(py, &e, &inputs))?;
    write(work, &w)?;
    write(disp, &d)?;
    write(react, &r)?;
    Ok(py.None())
}

/// Solves a frame.
fn frame_solve_any<T: Value>(
    py: Python<'_>,
    frame: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    frame_solve_kind::<T>(py, "", frame, None, [work, disp, react])
}
pair!(
    frame_solve_any,
    frame_solve,
    frame_solve_f32,
    (frame, work, disp, react)
);

/// Solves a frame with known member axial forces.
fn frame_solve_with_axial_any<T: Value>(
    py: Python<'_>,
    frame: &Bound<'_, PyAny>,
    axial: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    frame_solve_kind::<T>(py, "axial", frame, Some(axial), [work, disp, react])
}
pair!(
    frame_solve_with_axial_any,
    frame_solve_with_axial,
    frame_solve_with_axial_f32,
    (frame, axial, work, disp, react)
);

/// Solves a frame with prescribed support displacements.
fn frame_solve_prescribed_any<T: Value>(
    py: Python<'_>,
    frame: &Bound<'_, PyAny>,
    prescribed: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    frame_solve_kind::<T>(
        py,
        "prescribed",
        frame,
        Some(prescribed),
        [work, disp, react],
    )
}
pair!(
    frame_solve_prescribed_any,
    frame_solve_prescribed,
    frame_solve_prescribed_f32,
    (frame, prescribed, work, disp, react)
);

/// Recovers the member end forces into `out`, six values per member.
fn member_end_forces_any<T: Value>(
    py: Python<'_>,
    frame: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = model_inputs(&["disp", "out"]);
    let parts = parts::<T>(py, frame, false, &inputs)?;
    let d = values::<T>(disp)?;
    let flat = values::<T>(out)?;
    let mut o: Vec<[T; 6]> = flat
        .chunks_exact(6)
        .map(|c| <[T; 6]>::try_from(c).unwrap_or([T::from_f64(0.0); 6]))
        .collect();
    py.detach(|| ricemath_frame::frame::member_end_forces(&parts.frame(), &d, &mut o))
        .map_err(|e| fail(py, &e, &inputs))?;
    let mut result = o.concat();
    result.extend(flat.get(result.len()..).unwrap_or_default());
    write(out, &result)?;
    Ok(py.None())
}
pair!(
    member_end_forces_any,
    member_end_forces,
    member_end_forces_f32,
    (frame, disp, out)
);

/// Solves a P-delta frame and returns the iteration count.
fn p_delta<T: Value>(
    py: Python<'_>,
    frame: &Bound<'_, PyAny>,
    max_iter: &Bound<'_, PyAny>,
    tol: &Bound<'_, PyAny>,
    axial: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    disp: &Bound<'_, PyAny>,
    react: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let mut inputs = vec!["model", "max_iter", "tol"];
    for name in ["axial", "work", "disp", "react"] {
        inputs.extend([name, "len"]);
    }
    inputs.push("iterations");
    let parts = parts::<T>(py, frame, false, &inputs)?;
    let max_iter = max_iter.extract::<usize>()?;
    let tol = scalar::<T>(tol)?;
    let (mut a, mut w) = (values(axial)?, values(work)?);
    let (mut d, mut r) = (values(disp)?, values(react)?);
    let count = py
        .detach(|| {
            ricemath_frame::frame::frame_solve_p_delta(
                &parts.frame(),
                max_iter,
                tol,
                &mut a,
                &mut w,
                &mut d,
                &mut r,
            )
        })
        .map_err(|e| fail(py, &e, &inputs))?;
    write(axial, &a)?;
    write(work, &w)?;
    write(disp, &d)?;
    write(react, &r)?;
    Ok(count.into_pyobject(py)?.into_any().unbind())
}
pair!(
    p_delta,
    frame_solve_p_delta,
    frame_solve_p_delta_f32,
    (frame, max_iter, tol, axial, work, disp, react)
);

/// Adds each named function to the module.
macro_rules! add {
    ($module:ident, $($name:ident),+ $(,)?) => {
        $($module.add_function(wrap_pyfunction!($name, $module)?)?;)+
    };
}

/// Adds the first half of the public functions to `module`.
fn add_first(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(
        module,
        frame_local_stiffness,
        frame_local_stiffness_f32,
        frame_global_stiffness,
        frame_global_stiffness_f32,
        truss_global_stiffness,
        truss_global_stiffness_f32,
        frame_local_geometric_stiffness,
        frame_local_geometric_stiffness_f32,
        frame_global_geometric_stiffness,
        frame_global_geometric_stiffness_f32,
        fef_uniform,
        fef_uniform_f32,
        fef_partial_uniform,
        fef_partial_uniform_f32,
        fef_point,
        fef_point_f32,
        fef_couple,
        fef_couple_f32,
        ldlt_solve,
        ldlt_solve_f32,
        inclined_rotation,
        inclined_rotation_f32,
        inclined_restrain,
        inclined_restrain_f32,
        inclined_restore,
        inclined_restore_f32,
        half_bandwidth,
        half_bandwidth_f32,
        band_from_dense,
        band_from_dense_f32,
        band_ldlt_solve,
        band_ldlt_solve_f32,
        work_len,
        check_slices,
        check_slices_f32,
        local_load,
        local_load_f32,
        projected_load,
        projected_load_f32,
        released_local_stiffness,
        released_local_stiffness_f32,
        timoshenko_local_stiffness,
        timoshenko_local_stiffness_f32,
        timoshenko_global_stiffness,
        timoshenko_global_stiffness_f32,
        released_fixed_end,
        released_fixed_end_f32,
        spring_local_stiffness,
        spring_local_stiffness_f32,
        spring_fixed_end,
        spring_fixed_end_f32,
        frame_solve,
        frame3d_rotation,
        frame3d_rotation_f32,
        frame3d_local_stiffness,
        frame3d_local_stiffness_f32,
        frame3d_global_stiffness,
        frame3d_global_stiffness_f32,
        frame3d_amplify_p_delta_af,
        frame3d_amplify_p_delta_af_f32,
        frame3d_combine,
        frame3d_combine_f32,
    );
    Ok(())
}

/// Adds the second half of the public functions to `module`.
fn add_second(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add!(
        module,
        frame_solve_f32,
        member_end_forces,
        member_end_forces_f32,
        frame_solve_with_axial,
        frame_solve_with_axial_f32,
        frame_solve_p_delta,
        frame_solve_p_delta_f32,
        frame_solve_prescribed,
        frame_solve_prescribed_f32,
        fef_thermal,
        fef_thermal_f32,
        truss_solve,
        truss_solve_f32,
        bar_forces,
        bar_forces_f32,
        truss_solve_imposed,
        truss_solve_imposed_f32,
        bar_forces_imposed,
        bar_forces_imposed_f32,
        fef_linear,
        fef_linear_f32,
        fef_axial_uniform,
        fef_axial_uniform_f32,
        fef_axial_point,
        fef_axial_point_f32,
        section_forces,
        section_forces_f32,
        section_deflection,
        section_deflection_f32,
        section_forces_point,
        section_forces_point_f32,
        section_forces_linear,
        section_forces_linear_f32,
        section_forces_couple,
        section_forces_couple_f32,
        section_deflection_point,
        section_deflection_point_f32,
        section_deflection_couple,
        section_deflection_couple_f32,
        section_deflection_linear,
        section_deflection_linear_f32,
    );
    Ok(())
}

/// Adds each public function to `module`.
pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_first(module)?;
    add_second(module)
}
