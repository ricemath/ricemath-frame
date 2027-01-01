"""Dispatch real arguments without importing optional numeric packages."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
import typing
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING

from . import _errors
from ._functions import _KINDS
from ._native import LIB, ErrorDetail
from ._number_data import SPECS

if TYPE_CHECKING:
    from collections.abc import Callable


class _Ratio(ctypes.Structure):
    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _leaves(value: object) -> list:
    if isinstance(value, (list, tuple)) or (
        hasattr(value, "shape") and getattr(value, "ndim", 1) > 0
    ):
        return [
            leaf for item in typing.cast("typing.Iterable[object]", value) for leaf in _leaves(item)
        ]
    return [value]


def _checked(value: object) -> float:
    if isinstance(value, bool):
        message = "bool is not a real argument"
        raise TypeError(message)
    result = float(typing.cast("typing.SupportsFloat", value))
    if isinstance(value, (int, Fraction)) and Fraction(value).denominator == 1 and result != value:
        message = "integer is not exactly representable in float"
        raise ValueError(message)
    return result


def _map(value: object, convert: Callable) -> object:
    if isinstance(value, (list, tuple)) or (
        hasattr(value, "shape") and getattr(value, "ndim", 1) > 0
    ):
        return tuple(_map(v, convert) for v in typing.cast("typing.Iterable[object]", value))
    return convert(value)


def _ratio(value: object) -> _Ratio:
    fraction = Fraction(typing.cast("int | Fraction", value))
    if not (-(2**63) <= fraction.numerator < 2**63 and 0 < fraction.denominator < 2**63):
        message = "fraction does not fit the signed 64-bit ratio ABI"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _check(status: int, detail: ErrorDetail) -> None:
    if not status:
        return
    kind = LIB.rm_frame_error_kind(status)
    error = _errors.KINDS.get(kind, _errors.UnknownError)(status, detail)
    package = sys.modules[__name__.rpartition(".")[0]]
    cls = getattr(package, type(error).__name__)
    if cls is type(error):
        raise error
    translated = cls(str(error))
    vars(translated).update(vars(error))
    raise translated


def _call_ratio(spec: dict, args: list) -> object:
    function = getattr(LIB, spec["forms"]["ratio"])
    converted, types = [], []
    for (_name, kind, count, _const), value in zip(spec["params"], args, strict=True):
        ctype = (
            _Ratio if kind == "double" else ctypes.c_int32 if kind == "int32_t" else ctypes.c_size_t
        )
        if count:
            if len(value) != count:
                message = f"expected {count} values"
                raise ValueError(message)
            converted.append((ctype * count)(*(_ratio(v) for v in value)))
            types.append(ctypes.POINTER(ctype))
        else:
            converted.append(_ratio(value) if kind == "double" else value)
            types.append(ctype)
    output_type = _Ratio if spec["exact"] else ctypes.c_double
    result = (output_type * (spec["out"] or 1))()
    detail = ErrorDetail()
    function.argtypes = [*types, ctypes.POINTER(output_type), ctypes.POINTER(ErrorDetail)]
    function.restype = ctypes.c_int32
    status = function(*converted, result, ctypes.byref(detail))
    _check(status, detail)
    if spec["exact"]:
        return Fraction(result[0].num, result[0].den)
    values = tuple(result)
    side = {36: 6, 16: 4, 144: 12, 9: 3}.get(spec["out"])
    return tuple(values[k : k + side] for k in range(0, len(values), side)) if side else values


def _wrap(name: str, plain: Callable, single: Callable) -> Callable:
    spec = SPECS[name]
    signature = inspect.signature(plain)

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        positions = [i for i, p in enumerate(spec["params"]) if p[1] == "double"]
        leaves = [leaf for i in positions for leaf in _leaves(values[i])]
        if any(isinstance(v, bool) for v in leaves):
            message = "bool is not a real argument"
            raise TypeError(message)
        if leaves and all(_float32(v) for v in leaves):
            if not spec["forms"]["f32"]:
                message = "the catalogue offers no f32 form"
                raise TypeError(message)
            if any(not math.isfinite(float(v)) for v in leaves):
                message = "argument is outside the finite f32 range"
                raise ValueError(message)
            return single(*values)
        exact_input = any(isinstance(v, (int, Fraction)) for v in leaves)
        # Measured values are handled by the existing uncertainty wrapper.
        numeric = all(isinstance(v, (int, float, Fraction)) or _float32(v) for v in leaves)
        if exact_input and numeric:
            if all(isinstance(v, (int, Fraction)) for v in leaves) and spec["forms"]["ratio"]:
                return _call_ratio(spec, values)
            for i in positions:
                values[i] = _map(values[i], _checked)
            return plain(*values)
        return plain(*args, **kwargs)

    call.__wrapped__ = getattr(plain, "__wrapped__", plain)
    return call


def _model_reals(model: dict, convert: Callable) -> dict:
    result = model.copy()
    for key in ("nodes", "bars", "members", "supports", "loads", "member_loads"):
        if key not in model:
            continue
        rows = model[key]
        converted = []
        for row in rows:
            if key == "nodes":
                converted.append(_map(row, convert))
            elif key in {"bars", "members"}:
                stop = len(row) - (key == "members")
                converted.append((*row[:2], *(_map(v, convert) for v in row[2:stop]), *row[stop:]))
            elif key == "supports":
                converted.append((row[0], row[1], _map(row[2], convert)))
            else:
                converted.append((row[0], _map(row[1], convert)))
        result[key] = converted
    return result


def _transform(kinds: str, values: list, convert: Callable) -> list:
    return [
        _model_reals(value, convert)
        if kind == "P"
        else _map(value, convert)
        if kind in "fpvhtMR"
        else value
        for kind, value in zip(kinds, values, strict=True)
    ]


def _generic(name: str, plain: Callable, single: Callable) -> Callable:
    signature = inspect.signature(plain)
    kinds = _KINDS.get(name, ("",))[0]
    if not kinds:
        kinds = {
            "frame3d_combine": "RR",
            "inclined_rotation": "ff",
            "inclined_restrain": "RRnff",
            "inclined_restore": "Rnff",
            "half_bandwidth": "Rn",
            "band_from_dense": "Rnn",
            "band_ldlt_solve": "RnR",
        }.get(name, "")

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        leaves = []

        def collect(value: object) -> object:
            leaves.append(value)
            return value

        _transform(kinds, values, collect)
        if any(isinstance(v, bool) for v in leaves):
            message = "bool is not a real argument"
            raise TypeError(message)
        if leaves and all(_float32(v) for v in leaves):
            if any(not math.isfinite(float(v)) for v in leaves):
                message = "argument is outside the finite f32 range"
                raise ValueError(message)
            return single(*values)
        numeric = all(isinstance(v, (int, float, Fraction)) or _float32(v) for v in leaves)
        if numeric and any(isinstance(v, (int, Fraction)) for v in leaves):
            return plain(*_transform(kinds, values, _checked))
        return plain(*args, **kwargs)

    call.__wrapped__ = getattr(plain, "__wrapped__", plain)
    return call


def _install(functions: dict) -> dict:
    result = functions.copy()
    for name, function in functions.items():
        if name + "_f32" not in functions:
            continue
        factory = _wrap if name in SPECS else _generic
        result[name] = factory(name, function, functions[name + "_f32"])
        result[name + "_f32"] = _generic(name, functions[name + "_f32"], functions[name + "_f32"])
    return result
