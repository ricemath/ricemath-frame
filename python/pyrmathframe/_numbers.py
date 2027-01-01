"""Dispatch real arguments without importing optional numeric packages."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING

from ._errors import check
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
    if isinstance(value, (list, tuple)) or (hasattr(value, "shape") and not _float32(value)):
        return [leaf for item in value for leaf in _leaves(item)]
    return [value]


def _checked(value: object) -> float:
    if isinstance(value, bool):
        message = "bool is not a real argument"
        raise TypeError(message)
    result = float(value)
    if isinstance(value, (int, Fraction)) and Fraction(value).denominator == 1 and result != value:
        message = "integer is not exactly representable in float"
        raise ValueError(message)
    return result


def _map(value: object, convert: Callable) -> object:
    if isinstance(value, (list, tuple)) or (hasattr(value, "shape") and not _float32(value)):
        return tuple(_map(v, convert) for v in value)
    return convert(value)


def _ratio(value: object) -> _Ratio:
    fraction = Fraction(value)
    if not (-(2**63) <= fraction.numerator < 2**63 and 0 < fraction.denominator < 2**63):
        message = "fraction does not fit the signed 64-bit ratio ABI"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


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
    check(function(*converted, result, ctypes.byref(detail)), detail)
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


def _install(functions: dict) -> dict:
    return {
        name: _wrap(name, function, functions[name + "_f32"])
        if name in SPECS and name + "_f32" in functions
        else function
        for name, function in functions.items()
    }
