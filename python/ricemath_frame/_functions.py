"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from typing import TYPE_CHECKING, cast

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail, _argtypes

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence
    from typing import SupportsFloat, SupportsInt

    Scalar = ctypes.c_float | ctypes.c_double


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
PART2 = {
    "frame_solve": (("frame", "work", "disp", "react"), "PWWW", 0),
    "member_end_forces": (("frame", "disp", "out"), "PRW", 0),
    "frame_solve_with_axial": (("frame", "axial", "work", "disp", "react"), "PRWWW", 0),
    "frame_solve_p_delta": (
        ("frame", "max_iter", "tol", "axial", "work", "disp", "react"),
        "PnfWWWW",
        "n",
    ),
    "frame_solve_prescribed": (("frame", "prescribed", "work", "disp", "react"), "PRWWW", 0),
    "fef_thermal": (("e", "a", "i", "alpha", "dt", "dt_grad", "depth"), "fffffff", 6),
    "truss_solve": (("truss", "work", "disp", "react"), "PWWW", 0),
    "bar_forces": (("truss", "disp", "out"), "PRW", 0),
    "truss_solve_imposed": (
        ("truss", "strain", "prescribed", "work", "disp", "react"),
        "PRRWWW",
        0,
    ),
    "bar_forces_imposed": (("truss", "strain", "disp", "out"), "PRRW", 0),
    "fef_linear": (("w1", "w2", "a", "b", "l"), "fffff", 6),
    "fef_axial_uniform": (("n", "l"), "ff", 6),
    "fef_axial_point": (("p", "a", "l"), "fff", 6),
    "section_forces": (("q", "w", "n", "l", "x"), "vffff", 3),
    "section_deflection": (("d", "e", "i", "w", "l", "x"), "vfffff", 2),
    "section_forces_point": (("q", "p", "a", "l", "x"), "vffff", 3),
    "section_forces_linear": (("q", "w1", "w2", "a", "b", "l", "x"), "vffffff", 3),
    "section_forces_couple": (("q", "m", "a", "l", "x"), "vffff", 3),
    "section_deflection_point": (("d", "e", "i", "p", "a", "l", "x"), "vffffff", 2),
    "section_deflection_couple": (("d", "e", "i", "m", "a", "l", "x"), "vffffff", 2),
    "section_deflection_linear": (("d", "e", "i", "load", "l", "x"), "vffhff", 2),
}
PARAMETERS.update({name: row[0] for name, row in PART2.items()})
_KINDS = {name: (kinds, out) for name, kinds, out in PROTOTYPES}
_KINDS.update({name: row[1:] for name, row in PART2.items()})
_ANNOTATION = {"f": float, "p": "Sequence[float]", "v": "Sequence[float]", "i": int, "n": "int"}


def _length(value: Sequence[float] | int) -> int:
    return value if isinstance(value, int) else len(value)


def _structure(label: str, fields: list) -> type[ctypes.Structure]:
    return type(label, (ctypes.Structure,), {"_fields_": fields})


def _model(value: dict, ctype: type[Scalar], *, truss: bool) -> ctypes.Structure:
    """Convert model rows in C field order; ctypes retains every backing array."""
    size = ctypes.c_size_t
    bar = _structure("Bar", [("start", size), ("end", size), ("e", ctype), ("area", ctype)])
    member = _structure("Member", [*bar._fields_, ("inertia", ctype), ("release", ctypes.c_int32)])
    support = _structure(
        "Support", [("node", size), ("fix", ctypes.c_int32 * 3), ("spring", ctype * 3)]
    )
    load = _structure("NodalLoad", [("node", size), ("force", ctype * 3)])
    member_load = _structure("MemberLoad", [("member", size), ("fef", ctype * 6)])
    types = {
        "nodes": ctype * 2,
        "bars" if truss else "members": bar if truss else member,
        "supports": support,
        "loads": load,
    }
    if not truss:
        types["member_loads"] = member_load
    fields, arrays = [], []
    for key, row_type in types.items():
        rows = value.get(key, ())
        array = (row_type * len(rows))(
            *(
                row_type(*(tuple(v) if isinstance(v, (list, tuple)) else v for v in row))
                for row in rows
            )
        )
        fields.extend([(key, ctypes.POINTER(row_type)), ("n_" + key, size)])
        arrays.extend([array, len(rows)])
    return _structure("Model", fields)(*arrays)


def _argument(kind: str, value: object, ctype: type[Scalar]) -> object:
    if kind == "f":
        return float(cast("str | SupportsFloat", value))
    if kind == "i":
        return int(cast("str | SupportsInt", value))
    if kind in "pvh":
        length = {"p": 2, "v": 6, "h": 4}[kind]
        values = cast("Sequence[float]", value)
        if len(values) != length:
            message = f"expected {length} values"
            raise ValueError(message)
        return (ctype * length)(*values)
    return _length(cast("Sequence[float] | int", value))


def _convert(
    name: str,
    kinds: str,
    names: tuple,
    values: Iterable,
    ctype: type[Scalar],
) -> tuple:
    converted, keep = [], []
    writes = []
    for parameter, kind, value in zip(names, kinds, values, strict=True):
        if kind == "P":
            model = _model(value, ctype, truss=names[0] == "truss")
            converted.append(ctypes.byref(model))
        elif kind in "MRW":
            array = (ctype * len(value))(*value)  # type: ignore[arg-type]
            keep.append(array)
            length = (
                len(array) // 6
                if name == "member_end_forces" and parameter == "out"
                else len(array)
            )
            converted += [array, length]
            if kind == "W":
                writes.append((value, array))
        else:
            converted.append(_argument(kind, value, ctype))
    return converted, keep, writes


def _make(name: str, suffix: str) -> Callable[..., object]:
    """Build one function that calls `rm_frame_<name><suffix>`."""
    kinds, out = _KINDS[name]
    ctype = ctypes.c_float if suffix else ctypes.c_double
    function = getattr(LIB, f"rm_frame_{name}{suffix}")
    names = PARAMETERS[name]
    if name in PART2:
        function.argtypes = _argtypes(kinds.replace("h", "v"), ctype, out)
        function.restype = ctypes.c_int32

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        detail = ErrorDetail()
        converted, keep, writes = _convert(name, kinds, names, bound.arguments.values(), ctype)
        if out == "n":
            result = ctypes.c_size_t()
            check(function(*converted, ctypes.byref(result), ctypes.byref(detail)), detail)
            for value, array in writes:
                value[:] = array
            return result.value if name in {"work_len", "frame_solve_p_delta"} else None
        if isinstance(out, int) and out:
            result = (ctype * out)()
            check(function(*converted, result, ctypes.byref(detail)), detail)
            values = tuple(result)
            side = {36: 6, 16: 4}.get(out)
            return tuple(values[k : k + side] for k in range(0, out, side)) if side else values
        check(function(*converted, ctypes.byref(detail)), detail)
        for value, array in writes:
            value[:] = array
        return tuple(keep[1]) if name == "ldlt_solve" else None

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Call `rm_frame_{name}{suffix}` and return its result."
    if "P" in kinds:
        call.__doc__ += (
            " Models map C field names to rows: nodes (x,y), bars or members in C order, "
            "supports (node,fix[3],spring[3]), loads (node,force[3]), and member_loads "
            "(member,fef[6]). Writable arguments are flat lists updated on success; "
            "member_end_forces uses six output values per member. P-delta returns iterations."
        )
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
