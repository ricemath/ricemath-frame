"""Each test is one Given / When / Then criterion of the pyo3 row, part (b): API parity."""

from __future__ import annotations

import array
import ast
import importlib
import inspect
import math
import os
import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathframe
from pyrmathframe import _functions

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

    import pytest

ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmathframe._native_pyo3"
CTYPES = _functions.public()
NAN = math.nan
# One argument per kind letter of _functions._KINDS that makes the C library fail.
FAILING = {
    "f": NAN,
    "p": (0.0, 0.0),
    "t": (0.0, 0.0, 0.0),
    "v": (NAN,) * 6,
    "h": (NAN,) * 4,
    "i": 0,
    "M": [0.0],
    "n": 0,
    "P": {"nodes": [], "bars": [(0, 1, 1.0, 1.0)], "members": [(0, 1, 1.0, 1.0, 1.0, 0)]},
    "R": [],
    "W": [],
}
# Arguments that make each inclined or band function fail (these functions have no _KINDS row).
INCLINED_FAILING: dict[str, list[object]] = {
    "inclined_rotation": [1.0, 1.0],
    "inclined_restrain": [[1.0] * 9, [0.0] * 3, 1, 1.0, 0.0],
    "inclined_restore": [[0.0] * 3, 2, 1.0, 0.0],
    "half_bandwidth": [[1.0] * 3, 2],
    "band_from_dense": [[1.0] * 3, 2, 1],
    "band_ldlt_solve": [[1.0, 0.0, 1.0, 1.0], 1, [1.0, 1.0]],
}


def native() -> ModuleType:
    """Import pyrmathframe._native_pyo3 from the folder that the gate gives."""
    folder = os.environ.get("RICEMATH_FRAME_PYO3_DIR")
    assert folder, "RICEMATH_FRAME_PYO3_DIR is not set (the gate pyo3 step sets it)"
    if folder not in pyrmathframe.__path__:
        pyrmathframe.__path__.append(folder)
    return importlib.import_module(NAME)


def outcome(call: Callable[..., object], *args: object) -> tuple[str, object]:
    """Return ("ok", result) or ("raise", class name, status) of call(*args)."""
    try:
        return ("ok", call(*args))
    except (ArithmeticError, ValueError, TypeError, RuntimeError) as error:
        return ("raise", (type(error).__name__, getattr(error, "status", None)))


def failing_args(name: str) -> list[object]:
    """Return arguments that make the C function of name return an error status."""
    base = name.removesuffix("_f32")
    if base == "frame3d_combine":
        return [[[1.0]], [NAN]]
    if base in INCLINED_FAILING:
        return INCLINED_FAILING[base]
    kinds = vars(_functions)["_KINDS"][base][0]
    args: list[object] = [FAILING[kind] for kind in kinds]
    if base == "work_len":
        args = [2**64 - 1]
    if base == "check_slices":
        args = [2, 0, 0, 0]
    if base == "ldlt_solve":
        args = [[0.0], [1.0]]
    if base in {"released_local_stiffness", "released_fixed_end"}:
        args[-1] = 9
    return args


def test_every_public_name_exists() -> None:
    """Given both layers, when the public names are compared, then each exists in pyo3."""
    module = native()
    missing = sorted(name for name in CTYPES if not hasattr(module, name))
    assert not missing


def test_signatures_are_equal() -> None:
    """Given each function, when inspect.signature is taken, then the parameters are equal."""
    module = native()
    for name, function in CTYPES.items():
        expected = [
            (p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()
        ]
        found = [
            (p.name, p.kind, p.default)
            for p in inspect.signature(getattr(module, name)).parameters.values()
        ]
        assert found == expected, name
    assert any(name.endswith("_f32") for name in CTYPES)


def test_error_classes_are_equal() -> None:
    """Given an input that makes C fail, when called in both layers, then the errors agree."""
    module = native()
    for name, function in CTYPES.items():
        args = failing_args(name)
        expected = outcome(function, *args)
        assert expected[0] == "raise", (name, expected)
        assert outcome(getattr(module, name), *args) == expected, name


def test_buffer_protocol_inputs() -> None:
    """Given buffer inputs, when a pyo3 function is called, then it agrees with ctypes."""
    module = native()
    a, b = [4.0, 1.0, 1.0, 3.0], [1.0, 2.0]
    packed = bytearray(array.array("d", a).tobytes())
    cases = [
        ("ldlt_solve", (array.array("d", a), array.array("d", b))),
        ("ldlt_solve", (memoryview(packed).cast("d"), memoryview(array.array("d", b)))),
        ("ldlt_solve_f32", (array.array("f", a), array.array("f", b))),
        ("ldlt_solve", (array.array("d"), array.array("d"))),
        ("ldlt_solve", (memoryview(array.array("d", a + a))[::2], b)),
        ("frame_global_stiffness", (1.0, 2.0, 3.0, array.array("d", [0, 0]), (4.0, 3.0))),
        ("frame_global_stiffness_f32", (1.0, 2.0, 3.0, array.array("i", [0, 0]), (4.0, 3.0))),
        ("section_forces", (memoryview(array.array("d", range(12)))[::2], 1, 2, 3, 1)),
    ]
    for name, args in cases:
        expected = outcome(CTYPES[name], *args)
        assert outcome(getattr(module, name), *args) == expected, (name, expected)
    assert outcome(module.ldlt_solve, *cases[0][1])[0] == "ok"
    failing = [
        array.array("d"),
        array.array("w", "ab"),
        memoryview(array.array("d", [0, 0, 0, 0, 0]))[::2],
    ]
    for start in failing:
        args = (1.0, 2.0, 3.0, start, (4.0, 3.0))
        expected = outcome(CTYPES["frame_global_stiffness"], *args)
        assert expected[0] == "raise", expected
        assert outcome(module.frame_global_stiffness, *args) == expected


def test_import_switch_with_fallback(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given pyo3 importable or blocked, when pyrmathframe is imported, then the right layer."""
    module = native()
    saved = {key: value for key, value in sys.modules.items() if key.startswith("pyrmathframe")}
    try:
        for key in saved:
            del sys.modules[key]
        fresh = importlib.import_module("pyrmathframe")
        # The uncertain-value wrapper (functools.wraps) keeps the pyo3 function as __wrapped__.
        assert fresh.frame_local_stiffness.__wrapped__ is sys.modules[NAME].frame_local_stiffness
        assert fresh.InvalidInputError is sys.modules[NAME].InvalidInputError
        for key in [key for key in sys.modules if key.startswith("pyrmathframe")]:
            del sys.modules[key]
        monkeypatch.setitem(sys.modules, NAME, None)
        blocked = importlib.import_module("pyrmathframe")
        assert not inspect.isbuiltin(blocked.frame_local_stiffness)
        assert blocked.fef_uniform(1.0, 2.0) == CTYPES["fef_uniform"](1.0, 2.0)
        assert blocked.InvalidInputError.__module__ == "pyrmathframe._errors"
    finally:
        for key in [key for key in sys.modules if key.startswith("pyrmathframe")]:
            del sys.modules[key]
        sys.modules.update(saved)
    assert module is sys.modules[NAME]


def test_stubs_match_the_module() -> None:
    """Given the .pyi stubs, when compared with the pyo3 module, then the names agree."""
    module = native()
    tree = ast.parse((ROOT / "python" / "pyrmathframe" / "__init__.pyi").read_text())
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    for name in CTYPES:
        stub = stubs[name]
        parameters = list(inspect.signature(getattr(module, name)).parameters.values())
        assert [arg.arg for arg in stub.args.args] == [p.name for p in parameters], name
        assert not stub.args.defaults
        assert all(p.default is inspect.Parameter.empty for p in parameters), name


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3, when searched, then no `unsafe` keyword and no numpy dependency."""
    package = ROOT / "python" / "pyo3"
    for path in (package / "src").rglob("*.rs"):
        assert not re.search(r"\bunsafe\b", path.read_text()), path
    assert "numpy" not in (package / "Cargo.toml").read_text()
