"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from itertools import chain
from typing import TYPE_CHECKING, cast

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail, _argtypes

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence

    Scalar = ctypes.c_float | ctypes.c_double


# Which member ends are released; the stub `__init__.pyi` declares the members.
Release = enum.IntEnum("Release", [("NEITHER", 0), ("START", 1), ("END", 2), ("BOTH", 3)])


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
    "frame3d_rotation": ("start", "end", "up"),
    "frame3d_local_stiffness": ("e", "g", "area", "iy", "iz", "j", "l"),
    "frame3d_global_stiffness": ("e", "g", "area", "iy", "iz", "j", "start", "end", "up"),
    "frame3d_amplify_p_delta_af": ("first_order", "p", "p_cr"),
}
PART2 = {
    "frame_solve": ("frame work disp react", "PWWW", 0),
    "member_end_forces": ("frame disp out", "PRW", 0),
    "frame_solve_with_axial": ("frame axial work disp react", "PRWWW", 0),
    "frame_solve_p_delta": ("frame max_iter tol axial work disp react", "PnfWWWW", "n"),
    "frame_solve_prescribed": ("frame prescribed work disp react", "PRWWW", 0),
    "fef_thermal": ("e a i alpha dt dt_grad depth", "fffffff", 6),
    "truss_solve": ("truss work disp react", "PWWW", 0),
    "bar_forces": ("truss disp out", "PRW", 0),
    "truss_solve_imposed": ("truss strain prescribed work disp react", "PRRWWW", 0),
    "bar_forces_imposed": ("truss strain disp out", "PRRW", 0),
    "fef_linear": ("w1 w2 a b l", "fffff", 6),
    "fef_axial_uniform": ("n l", "ff", 6),
    "fef_axial_point": ("p a l", "fff", 6),
    "section_forces": ("q w n l x", "vffff", 3),
    "section_deflection": ("d e i w l x", "vfffff", 2),
    "section_forces_point": ("q p a l x", "vffff", 3),
    "section_forces_linear": ("q w1 w2 a b l x", "vffffff", 3),
    "section_forces_couple": ("q m a l x", "vffff", 3),
    "section_deflection_point": ("d e i p a l x", "vffffff", 2),
    "section_deflection_couple": ("d e i m a l x", "vffffff", 2),
    "section_deflection_linear": ("d e i load l x", "vffhff", 2),
}
PART2 = {name: (tuple(args.split()), kinds, out) for name, (args, kinds, out) in PART2.items()}
_KINDS = {name: (kinds, out) for name, kinds, out in PROTOTYPES}
for _name, (_names, *_rest) in PART2.items():
    PARAMETERS[_name], _KINDS[_name] = _names, tuple(_rest)
_ANNOTATION = {"f": float, "i": int, "n": "int"}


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
    types.update({} if truss else {"member_loads": member_load})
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
        return float(cast("str | float", value))
    if kind == "i":
        return int(cast("str | int", value))
    if kind in "pvht":
        length = {"p": 2, "v": 6, "h": 4, "t": 3}[kind]
        values = cast("Sequence[float]", value)
        if len(values) != length:
            message = f"expected {length} values"
            raise ValueError(message)
        return (ctype * length)(*values)
    return _length(cast("Sequence[float] | int", value))


def _convert(name: str, kinds: str, names: tuple, values: Iterable, ctype: type[Scalar]) -> tuple:
    converted, keep, writes = [], [], []
    for parameter, kind, value in zip(names, kinds, values, strict=True):
        if kind == "P":
            model = _model(value, ctype, truss=names[0] == "truss")
            converted.append(ctypes.byref(model))
        elif kind in "MRW":
            array = (ctype * len(value))(*value)  # type: ignore[arg-type]
            keep.append(array)
            width = 6 if (name, parameter) == ("member_end_forces", "out") else 1
            converted += [array, len(array) // width]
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
        count = ctypes.c_size_t()
        size = out if isinstance(out, int) else 0
        result = (ctype * size)()
        output = [ctypes.byref(count)] if out == "n" else [result] if size else []
        check(function(*converted, *output, ctypes.byref(detail)), detail)
        for value, array in writes:
            value[:] = array
        if out == "n":
            return count.value if name in {"work_len", "frame_solve_p_delta"} else None
        if not size:
            return tuple(keep[1]) if name == "ldlt_solve" else None
        values = tuple(result)
        if name == "frame3d_amplify_p_delta_af":
            return values[0]
        side = {36: 6, 16: 4, 144: 12, 9: 3}.get(size)
        return tuple(values[k : k + side] for k in range(0, size, side)) if side else values

    doc = f"Call `rm_frame_{name}{suffix}` and return its result."
    if "P" in kinds:
        doc += (
            " Models map C field names to rows: nodes (x,y), bars or members in C order, "
            "supports (node,fix[3],spring[3]), loads (node,force[3]), "
            "member_loads (member,fef[6]). "
            "Writable arguments are flat lists updated on success; "
            "member_end_forces uses six values per member. "
            "P-delta returns iterations."
        )
    signature = inspect.Signature(
        [
            inspect.Parameter(
                parameter,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=_ANNOTATION.get(kind, "Sequence[float]"),
            )
            for parameter, kind in zip(names, kinds, strict=True)
        ],
    )
    # Set by name: the attributes are read by `inspect` and `help`, not by this package.
    for attribute, value in (
        ("__name__", name + suffix),
        ("__doc__", doc),
        ("__signature__", signature),
    ):
        setattr(call, attribute, value)
    return call


def _make_combine(suffix: str) -> Callable[..., object]:
    """Build `frame3d_combine`: the linear superposition of result vectors."""
    ctype = ctypes.c_float if suffix else ctypes.c_double
    function = getattr(LIB, f"rm_frame_frame3d_combine{suffix}")
    pointer = ctypes.POINTER(ctype)
    size = ctypes.c_size_t
    function.argtypes = [pointer, pointer, size, size, pointer, ctypes.POINTER(ErrorDetail)]
    function.restype = ctypes.c_int32

    def call(cases: Sequence[Sequence[float]], factors: Sequence[float]) -> tuple[float, ...]:
        """Sum of the cases times the factors."""
        rows = [list(row) for row in cases]
        length = len(rows[0]) if rows else 0
        if any(len(row) != length for row in rows):
            message = "every case needs the same length"
            raise ValueError(message)
        flat = (ctype * (length * len(rows)))(*chain.from_iterable(rows))
        weights = (ctype * len(factors))(*factors)
        result = (ctype * length)()
        detail = ErrorDetail()
        status = function(flat, weights, len(rows), length, result, ctypes.byref(detail))
        check(status, detail)
        return tuple(result)

    call.__name__ = "frame3d_combine" + suffix
    return call


def _make_inclined(name: str, suffix: str) -> Callable[..., object]:
    """Build one inclined-support or banded function; input arrays are never changed."""
    ctype = ctypes.c_float if suffix else ctypes.c_double
    function = getattr(LIB, f"rm_frame_{name}{suffix}")
    pointer, size, detail_type = ctypes.POINTER(ctype), ctypes.c_size_t, ctypes.POINTER(ErrorDetail)
    shapes = {
        "inclined_rotation": ([ctype, ctype, pointer], ("cos", "sin")),
        "inclined_restrain": (
            [pointer, size, pointer, size, size, ctype, ctype],
            ("k", "f", "node", "cos", "sin"),
        ),
        "inclined_restore": ([pointer, size, size, ctype, ctype], ("v", "node", "cos", "sin")),
        "half_bandwidth": ([pointer, size, size, ctypes.POINTER(size)], ("a", "n")),
        "band_from_dense": ([pointer, size, size, size, pointer, size], ("a", "n", "bw")),
        "band_ldlt_solve": ([pointer, size, size, pointer, size], ("band", "bw", "b")),
    }
    types, names = shapes[name]
    function.argtypes = [*types, detail_type]
    function.restype = ctypes.c_int32

    def index(value: int) -> int:
        if value < 0:
            message = "a count must not be negative"
            raise ValueError(message)
        return value

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        given = dict(bound.arguments)
        detail = ErrorDetail()
        arrays = {
            k: (ctype * len(v))(*v)
            for k, v in given.items()
            if k in {"k", "f", "v", "a", "band", "b"}
        }
        scalars = {k: float(v) for k, v in given.items() if k in {"cos", "sin"}}
        counts = {k: index(int(v)) for k, v in given.items() if k in {"node", "n", "bw"}}
        if name == "inclined_rotation":
            out = (ctype * 9)()
            check(function(scalars["cos"], scalars["sin"], out, ctypes.byref(detail)), detail)
            return tuple(tuple(out[r : r + 3]) for r in (0, 3, 6))
        if name == "inclined_restrain":
            k, f = arrays["k"], arrays["f"]
            status = function(
                k,
                len(k),
                f,
                len(f),
                counts["node"],
                scalars["cos"],
                scalars["sin"],
                ctypes.byref(detail),
            )
            check(status, detail)
            return tuple(k), tuple(f)
        if name == "inclined_restore":
            v = arrays["v"]
            check(
                function(
                    v, len(v), counts["node"], scalars["cos"], scalars["sin"], ctypes.byref(detail)
                ),
                detail,
            )
            return tuple(v)
        if name == "half_bandwidth":
            a, result = arrays["a"], size()
            check(
                function(a, len(a), counts["n"], ctypes.byref(result), ctypes.byref(detail)), detail
            )
            return result.value
        if name == "band_from_dense":
            a, bw = arrays["a"], counts["bw"]
            band = (ctype * (counts["n"] * (bw + 1)))()
            status = function(a, len(a), counts["n"], bw, band, len(band), ctypes.byref(detail))
            check(status, detail)
            return tuple(band)
        band, b = arrays["band"], arrays["b"]
        check(function(band, len(band), counts["bw"], b, len(b), ctypes.byref(detail)), detail)
        return tuple(b)

    signature = inspect.Signature(
        [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in names]
    )
    doc = f"Call `rm_frame_{name}{suffix}`; returns new values and leaves the inputs unchanged."
    for attribute, value in (
        ("__name__", name + suffix),
        ("__doc__", doc),
        ("__signature__", signature),
    ):
        setattr(call, attribute, value)
    return call


INCLINED = (
    "inclined_rotation",
    "inclined_restrain",
    "inclined_restore",
    "half_bandwidth",
    "band_from_dense",
    "band_ldlt_solve",
)


def public() -> dict[str, Callable[..., object]]:
    """Every public function with its `_f32` twin (`work_len` has none)."""
    sfx = ("", "_f32")
    table = {n + s: _make(n, s) for n in PARAMETERS for s in sfx if (n, s) != ("work_len", "_f32")}
    table |= {"frame3d_combine" + s: _make_combine(s) for s in sfx}
    return table | {n + s: _make_inclined(n, s) for n in INCLINED for s in sfx}
