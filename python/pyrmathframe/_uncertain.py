"""Numbers with an uncertainty: the same function names accept objects with `nominal` and `std_dev`.

The package does not import any uncertainty library. An argument is looked at for the two
attributes only after the plain test finds that it is not an int or a float.
"""

from __future__ import annotations

import ctypes
import functools
import inspect
import sys
import warnings
from collections.abc import Iterator
from typing import TYPE_CHECKING

from . import _errors
from ._native import LIB, ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable

# Inputs in C order, the release code position (or None) and the number of outputs per function.
SPECS: dict[str, tuple[tuple[str, ...], bool, int]] = {
    "frame_local_stiffness": (("e", "a", "i", "l"), False, 36),
    "frame_local_geometric_stiffness": (("n", "l"), False, 36),
    "released_local_stiffness": (("e", "a", "i", "l"), True, 36),
    "timoshenko_local_stiffness": (("e", "g", "a", "a_shear", "i", "l"), False, 36),
    "spring_local_stiffness": (("e", "a", "i", "l", "k1", "k2"), False, 36),
    "inclined_rotation": (("cos", "sin"), False, 9),
    "fef_uniform": (("w", "l"), False, 6),
    "fef_partial_uniform": (("w", "a", "b", "l"), False, 6),
    "fef_point": (("p", "a", "l"), False, 6),
    "fef_couple": (("m", "a", "l"), False, 6),
    "fef_linear": (("w1", "w2", "a", "b", "l"), False, 6),
    "fef_axial_uniform": (("n", "l"), False, 6),
    "fef_axial_point": (("p", "a", "l"), False, 6),
    "fef_thermal": (("e", "a", "i", "alpha", "dt", "dt_grad", "depth"), False, 6),
    "frame3d_local_stiffness": (("e", "g", "area", "iy", "iz", "j", "l"), False, 144),
    "frame3d_amplify_p_delta_af": (("first_order", "p", "p_cr"), False, 1),
}
_SIDE = {36: 6, 9: 3, 144: 12}
_NOTE_NEAR_LIMIT = 1
_NOTE_UNAVAILABLE = 2
_ERROR_KIND_STATUS_BAD = 7


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of the end of its range; the result is valid."""


class UncertainResult:
    """A result with an uncertain value in each field; `unavailable` maps a field to its reason."""

    __slots__ = ("_rows", "unavailable")

    def __init__(self, rows: tuple, unavailable: dict[str, str]) -> None:
        """Keep the rows and the reasons."""
        self._rows = rows
        self.unavailable = unavailable

    def __getitem__(self, index: int) -> object:
        """Return one row (or one field of a flat result)."""
        return self._rows[index]

    def __iter__(self) -> Iterator[object]:
        """Iterate over the rows."""
        return iter(self._rows)

    def __len__(self) -> int:
        """Return the number of rows."""
        return len(self._rows)

    def __repr__(self) -> str:
        """Show the fields and the unavailable fields with their reasons."""
        return f"UncertainResult({self._rows!r}, unavailable={self.unavailable!r})"


def is_measured(value: object) -> bool:
    """Tell whether the value is not an int or a float and has `nominal` and `std_dev`."""
    return (
        not isinstance(value, (int, float))
        and hasattr(value, "nominal")
        and hasattr(value, "std_dev")
    )


def _function(name: str, suffix: str, ctype: type, *, release: bool) -> Callable[..., int]:
    function = getattr(LIB, f"rm_frame_{name}{suffix}_propagate")
    pointer = ctypes.POINTER(ctype)
    function.argtypes = [
        pointer,
        pointer,
        pointer,
        *([ctypes.c_int32] if release else []),
        pointer,
        pointer,
        ctypes.POINTER(ctypes.c_int32),
        pointer,
        ctypes.POINTER(ErrorDetail),
    ]
    function.restype = ctypes.c_int32
    return function


def _correlation(values: list[object]) -> list[float] | None:
    """Give the matrix of linked inputs: the same object, or `covariance` of the caller's type."""
    count = len(values)
    matrix = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    linked = False
    for i in range(count):
        for j in range(i + 1, count):
            a, b = values[i], values[j]
            if not (is_measured(a) and is_measured(b)):
                continue
            sa, sb = float(a.std_dev), float(b.std_dev)  # type: ignore[attr-defined]
            if sa <= 0.0 or sb <= 0.0:
                continue
            if a is b:
                rho = 1.0
            elif callable(getattr(a, "covariance", None)):
                rho = float(a.covariance(b)) / (sa * sb)  # type: ignore[attr-defined]
            else:
                continue
            matrix[i * count + j] = matrix[j * count + i] = rho
            linked = linked or rho != 0.0
    return matrix if linked else None


def _raise(status: int, detail: ErrorDetail) -> None:
    """Raise the class of the binding that is loaded (ctypes or pyo3) for a failed call."""
    package = sys.modules[__name__.rpartition(".")[0]]
    kind = LIB.rm_frame_error_kind(status)
    if kind >= _ERROR_KIND_STATUS_BAD:
        raise _errors.UNCERTAIN_KINDS[kind](status, detail)
    cls = _errors.KINDS.get(kind, _errors.UnknownError)
    raise getattr(package, cls.__name__, cls)(status, detail)


def _terms(grad: list[float], inputs: list[object], row: int) -> object:
    """Give the sum of g[i] * (x[i] - x[i].nominal), made with the caller's operators."""
    total = None
    count = len(inputs)
    first = None
    for i, x in enumerate(inputs):
        g = grad[row * count + i]
        if not is_measured(x):
            continue
        first = first or (g, x)
        if g == 0.0:
            continue
        term = g * (x - x.nominal)  # type: ignore[operator, attr-defined]
        total = term if total is None else total + term
    if total is None and first is not None:
        total = first[0] * (first[1] - first[1].nominal)  # type: ignore[operator, attr-defined]
    return total


def _note_text(note: int) -> str:
    LIB.rm_frame_note_text.argtypes = [ctypes.c_int32]
    LIB.rm_frame_note_text.restype = ctypes.c_char_p
    return LIB.rm_frame_note_text(note).decode()


def _field_name(size: int, index: int) -> str:
    side = _SIDE.get(size)
    return f"[{index // side}][{index % side}]" if side else f"[{index}]"


def call(name: str, suffix: str, arguments: dict[str, object]) -> object:
    """Calculate one function with at least one uncertain argument."""
    names, with_release, size = SPECS[name]
    ctype = ctypes.c_float if suffix else ctypes.c_double
    inputs = [arguments[n] for n in names]
    count = len(names)
    nominal = (ctype * count)(*(float(x.nominal) if is_measured(x) else float(x) for x in inputs))  # type: ignore[arg-type, attr-defined]
    spread = (ctype * count)(*(float(x.std_dev) if is_measured(x) else 0.0 for x in inputs))  # type: ignore[attr-defined]
    matrix = _correlation(inputs)
    corr = (ctype * (count * count))(*matrix) if matrix else None
    out_value, out_std = (ctype * size)(), (ctype * size)()
    out_note, out_grad = (ctypes.c_int32 * size)(), (ctype * (size * count))()
    detail = ErrorDetail()
    function = _function(name, suffix, ctype, release=with_release)
    extra = [int(arguments["release"])] if with_release else []  # type: ignore[call-overload]
    status = function(
        nominal, spread, corr, *extra, out_value, out_std, out_note, out_grad, ctypes.byref(detail)
    )
    if status:
        _raise(status, detail)
    gradient = list(out_grad)
    fields: list[object] = []
    unavailable: dict[str, str] = {}
    near: dict[str, None] = {}
    for k in range(size):
        note = out_note[k]
        if note & 255 == _NOTE_UNAVAILABLE:
            unavailable[_field_name(size, k)] = _note_text(note)
            fields.append(None)
            continue
        if note & 255 == _NOTE_NEAR_LIMIT and note >> 8:
            near[names[(note >> 8) - 1]] = None
        total = _terms(gradient, inputs, k)
        fields.append(out_value[k] if total is None else out_value[k] + total)
    for input_name in near:
        message = f"near_limit: input {input_name!r} is within 2 std_dev of the end of its range"
        warnings.warn(message, NearLimitWarning, stacklevel=3)
    return _shape(size, fields, unavailable)


def _shape(size: int, fields: list[object], unavailable: dict[str, str]) -> object:
    side = _SIDE.get(size)
    if size == 1:
        if unavailable:
            return UncertainResult((None,), unavailable)
        return fields[0]
    rows = (
        tuple(tuple(fields[r : r + side]) for r in range(0, size, side)) if side else tuple(fields)
    )
    return UncertainResult(rows, unavailable)


def wrap(name: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Return `plain` with a way to the uncertain path; the plain call keeps its own checks."""
    suffix = "_f32" if name.endswith("_f32") else ""
    base = name.removesuffix("_f32")
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def wrapper(*args: object, **kwargs: object) -> object:
        for value in (*args, *kwargs.values()):
            if (
                not isinstance(value, (int, float))
                and hasattr(value, "nominal")
                and hasattr(value, "std_dev")
            ):
                bound = signature.bind(*args, **kwargs)
                return call(base, suffix, bound.arguments.copy())
        return plain(*args, **kwargs)

    vars(wrapper)["__signature__"] = signature
    return wrapper
