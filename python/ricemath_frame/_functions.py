"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


class Release(enum.IntEnum):
    """Which member ends are released."""

    NEITHER = 0
    START = 1
    END = 2
    BOTH = 3


# Name and the parameter names in C order; the kinds come from PROTOTYPES.
PARAMETERS: dict[str, tuple[str, ...]] = {
    "frame_local_stiffness": ("e", "a", "i", "l"),
    "frame_global_stiffness": ("e", "a", "i", "start", "end"),
    "truss_global_stiffness": ("e", "a", "start", "end"),
    "frame_local_geometric_stiffness": ("n", "l"),
    "frame_global_geometric_stiffness": ("n", "start", "end"),
    "fef_uniform": ("w", "l"),
    "fef_partial_uniform": ("w", "a", "b", "l"),
    "fef_point": ("p", "a", "l"),
    "fef_couple": ("m", "a", "l"),
    "ldlt_solve": ("a", "b"),
    "work_len": ("n",),
    "check_slices": ("n", "work", "disp", "react"),
    "local_load": ("qx", "qy", "start", "end"),
    "projected_load": ("qy", "start", "end"),
    "released_local_stiffness": ("e", "a", "i", "l", "release"),
    "timoshenko_local_stiffness": ("e", "g", "a", "a_shear", "i", "l"),
    "timoshenko_global_stiffness": ("e", "g", "a", "a_shear", "i", "start", "end"),
    "released_fixed_end": ("l", "fef", "release"),
    "spring_local_stiffness": ("e", "a", "i", "l", "k1", "k2"),
    "spring_fixed_end": ("e", "i", "l", "k1", "k2", "fef"),
}
_KINDS = {name: (kinds, out) for name, kinds, out in PROTOTYPES}
_ANNOTATION = {"f": float, "p": "Sequence[float]", "v": "Sequence[float]", "i": int, "n": "int"}


def _length(value: Sequence[float] | int) -> int:
    return value if isinstance(value, int) else len(value)


def _make(name: str, suffix: str) -> Callable[..., object]:
    """Build one function that calls `rm_frame_<name><suffix>`."""
    kinds, out = _KINDS[name]
    ctype = ctypes.c_float if suffix else ctypes.c_double
    function = getattr(LIB, f"rm_frame_{name}{suffix}")
    names = PARAMETERS[name]

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        detail = ErrorDetail()
        converted: list[object] = []
        keep: list[ctypes.Array] = []
        for kind, value in zip(kinds, bound.arguments.values(), strict=True):
            if kind == "f":
                converted.append(float(value))  # type: ignore[arg-type]
            elif kind in "pv":
                length = 2 if kind == "p" else 6
                if len(value) != length:
                    message = f"expected {length} values"
                    raise ValueError(message)
                converted.append((ctype * length)(*value))  # type: ignore[arg-type]
            elif kind == "i":
                converted.append(int(value))  # type: ignore[call-overload]
            elif kind == "M":
                array = (ctype * len(value))(*value)  # type: ignore[arg-type]
                keep.append(array)
                converted += [array, len(array)]
            else:
                converted.append(_length(value))  # type: ignore[arg-type]
        if out == "n":
            result = ctypes.c_size_t()
            check(function(*converted, ctypes.byref(result), ctypes.byref(detail)), detail)
            return result.value if name == "work_len" else None
        if isinstance(out, int) and out:
            result = (ctype * out)()
            check(function(*converted, result, ctypes.byref(detail)), detail)
            values = tuple(result)
            side = {36: 6, 16: 4}.get(out)
            return tuple(values[k : k + side] for k in range(0, out, side)) if side else values
        check(function(*converted, ctypes.byref(detail)), detail)
        return tuple(keep[1])  # the solution held in b

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Call `rm_frame_{name}{suffix}` and return its result."
    shape = kinds
    signature = inspect.Signature(
        [
            inspect.Parameter(
                parameter,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=_ANNOTATION.get(kind, "Sequence[float]"),
            )
            for parameter, kind in zip(names, shape, strict=True)
        ],
    )
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


def public() -> dict[str, Callable[..., object]]:
    """Every public function with its `_f32` twin (`work_len` has none)."""
    return {
        name + suffix: _make(name, suffix)
        for name in PARAMETERS
        for suffix in ("", "_f32")
        if not (name == "work_len" and suffix)
    }
