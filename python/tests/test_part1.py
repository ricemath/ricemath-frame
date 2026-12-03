"""Given native Rust bit records, ctypes must preserve results and error details."""

from __future__ import annotations

import ast
import ctypes
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_frame as frame
from ricemath_frame._functions import PARAMETERS
from ricemath_frame._native import LIB, PROTOTYPES, ROOT, ErrorDetail


def _numbers(text: str) -> list[float]:
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]


def _records() -> list[tuple[str, str, list[object], list[float]]]:
    # Hex bit patterns come from one native Rust fixture_results run, never hand-entered.
    names = [n.value for n in ast.walk(ast.parse("[]")) if isinstance(n, ast.Constant)]
    source = (ROOT / "wasm/src/lib.rs").read_text().split("pub const FUNCTION_NAMES:", 1)[1]
    names = [
        line.split('c"')[1].split('"')[0]
        for line in source.split("];", 1)[0].splitlines()
        if 'c"' in line
    ]
    kinds = {name: kinds for name, kinds, _ in PROTOTYPES}
    records = []
    seen: dict[tuple[str, str], set[str]] = {}
    path = Path(os.environ["RICEMATH_FRAME_RESULTS"])
    for line in path.read_text().splitlines():
        if line.startswith("END "):
            continue
        _, precision, index, _, raw, want, status, _ = line.split("\t")
        name = names[int(index)]
        key = (name, precision)
        used = seen.setdefault(key, set())
        if name not in PARAMETERS or int(status) or raw in used or len(used) == 2:
            continue
        values = _numbers(raw)
        if name == "ldlt_solve":
            n = int(values[0])
            args = [values[1 : 1 + n * n], values[1 + n * n :]]
        elif name == "check_slices":
            n = int(values[0])
            args = [n, *map(int, values[1:])]
        else:
            args = []
            for kind in kinds[name]:
                size = {"p": 2, "v": 6}.get(kind, 1)
                part, values = values[:size], values[size:]
                args.append(part if size > 1 else int(part[0]) if kind in "in" else part[0])
        records.append((name, precision, args, _numbers(want)))
        used.add(raw)
    return records


RECORDS = _records()


@pytest.mark.parametrize(("name", "precision", "args", "want"), RECORDS)
def test_native_bits(name: str, precision: str, args: list, want: list) -> None:
    """When a binding runs, then its output bits equal the native Rust output bits."""
    function = getattr(frame, name + ("_f32" if precision == "f32" and name != "work_len" else ""))
    result = function(*args)
    if name == "check_slices":
        assert result is None
        return
    values = (
        [result]
        if isinstance(result, int)
        else [v for row in result for v in (row if isinstance(row, tuple) else (row,))]
    )
    fmt = "<f" if precision == "f32" else "<d"
    assert [struct.pack(fmt, v) for v in values] == [struct.pack(fmt, v) for v in want]


def test_coverage() -> None:
    """Every row function has native records in both precisions."""
    assert {(n, p) for n, p, _, _ in RECORDS} == {
        (n, p) for n in PARAMETERS for p in ("f64", "f32")
    }


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("frame_local_stiffness", [-1, 1, 1, 1]),
        ("fef_uniform", [1, -1]),
        ("local_load", [1, 1, [0, 0], [0, 0]]),
        ("released_local_stiffness", [1, 1, 1, 1, 9]),
        ("ldlt_solve", [[0], [1]]),
        ("check_slices", [2, 0, 2, 2]),
    ],
)
def test_error_details(name: str, args: list, suffix: str) -> None:
    """Each module error preserves the status, class and caller-owned C detail."""
    ctype = ctypes.c_float if suffix else ctypes.c_double
    kinds, out = next((k, o) for n, k, o in PROTOTYPES if n == name)
    converted = []
    for kind, value in zip(kinds, args, strict=True):
        if kind in "pvM":
            converted.append((ctype * len(value))(*value))
            if kind == "M":
                converted.append(len(value))
        else:
            converted.append(value)
    if out:
        result = ctypes.c_size_t() if out == "n" else (ctype * out)()
        converted.append(ctypes.byref(result))
    detail = ErrorDetail()
    status = getattr(LIB, "rm_frame_" + name + suffix)(*converted, ctypes.byref(detail))
    assert status != 0
    with pytest.raises(frame.FrameError) as caught:
        getattr(frame, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        detail.field.decode(),
        detail.reason.decode(),
        (status >> 8) - 1 if status >= 256 else None,
    )
    assert isinstance(error, ValueError if status & 255 == 1 else ArithmeticError)


def test_stub_and_version() -> None:
    """The stub names and parameters match runtime; version matches Cargo.toml."""
    tree = ast.parse((ROOT / "python/ricemath_frame/__init__.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    for name in frame.__all__:
        node = nodes[name]
        if isinstance(node, ast.FunctionDef):
            assert list(inspect.signature(getattr(frame, name)).parameters) == [
                a.arg for a in node.args.args
            ]
    assert f'version = "{frame.__version__}"' in (ROOT / "Cargo.toml").read_text()


def test_missing_library(tmp_path: Path) -> None:
    """An explicit missing library fails import and names both search locations."""
    missing = str(tmp_path / "missing.so")
    result = subprocess.run(  # The interpreter and script are fixed, with no shell.
        [sys.executable, "-c", "import ricemath_frame"],
        env={**os.environ, "RICEMATH_FRAME_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert str(ROOT / "target/release") in result.stderr


def test_keyword_calls() -> None:
    """Keyword calls obey the declared signature; short points fail before C reads."""
    assert frame.fef_uniform(w=2, l=3) == frame.fef_uniform(2, 3)
    with pytest.raises(TypeError):
        frame.fef_uniform(2)
    with pytest.raises(ValueError, match="expected 2 values"):
        frame.projected_load(2, [0], [1, 1])
