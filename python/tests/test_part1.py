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

import pyrmathframe as frame
import pytest
from pyrmathframe._functions import PARAMETERS as ALL_PARAMETERS
from pyrmathframe._native import LIB, PROTOTYPES, ROOT, ErrorDetail

PARAMETERS = dict(list(ALL_PARAMETERS.items())[:20])


def _numbers(text: str) -> list[float]:
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]
    )


def _records() -> list[tuple[str, str, list[object], list[float]]]:
    # Hex bit patterns come from one native Rust fixture_results run, never hand-entered.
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
            length = int(values[0])
            args = [values[1 : 1 + length], values[1 + length :]]
        elif name == "check_slices":
            args = [int(values[1]), *map(int, values)]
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
# Additional native Rust probes: one-by-one LDLT, zero work length, and one-DOF slices.
# Rust printed f64 4008000000000000 and f32 40400000 for the LDLT solution.
for _precision in ("f64", "f32"):
    RECORDS.extend(
        [
            ("ldlt_solve", _precision, [[2], [6]], _numbers("4008000000000000")),
            ("work_len", _precision, [0], [0]),
            ("check_slices", _precision, [1, 2, 1, 1], []),
        ]
    )

# Global geometric stiffness probes below also come from a native Rust run.
RECORDS.extend(
    [
        (
            "frame_global_geometric_stiffness",
            "f64",
            [7, [1, 2], [4, 6]],
            _numbers(
                "3ff13404ea4a8c17,bfe9ce075f6fd220,bfe1eb851eb851eb,bff13404ea4a8c17,"
                "3fe9ce075f6fd220,bfe1eb851eb851eb,bfe9ce075f6fd220,3fe35a858793dd98,"
                "3fdae147ae147ae1,3fe9ce075f6fd220,bfe35a858793dd98,3fdae147ae147ae1,"
                "bfe1eb851eb851eb,3fdae147ae147ae1,4012aaaaaaaaaaab,3fe1eb851eb851eb,"
                "bfdae147ae147ae1,bff2aaaaaaaaaaab,bff13404ea4a8c17,3fe9ce075f6fd220,"
                "3fe1eb851eb851eb,3ff13404ea4a8c17,bfe9ce075f6fd220,3fe1eb851eb851eb,"
                "3fe9ce075f6fd220,bfe35a858793dd98,bfdae147ae147ae1,bfe9ce075f6fd220,"
                "3fe35a858793dd98,bfdae147ae147ae1,bfe1eb851eb851eb,3fdae147ae147ae1,"
                "bff2aaaaaaaaaaab,3fe1eb851eb851eb,bfdae147ae147ae1,4012aaaaaaaaaaab"
            ),
        ),
        (
            "frame_global_geometric_stiffness",
            "f32",
            [7, [1, 2], [4, 6]],
            _numbers(
                "3ff1340500000000,bfe9ce0780000000,bfe1eb8520000000,bff1340500000000,"
                "3fe9ce0780000000,bfe1eb8520000000,bfe9ce0780000000,3fe35a85a0000000,"
                "3fdae147c0000000,3fe9ce0780000000,bfe35a85a0000000,3fdae147c0000000,"
                "bfe1eb8520000000,3fdae147c0000000,4012aaaaa0000000,3fe1eb8520000000,"
                "bfdae147c0000000,bff2aaaaa0000000,bff1340500000000,3fe9ce0780000000,"
                "3fe1eb8520000000,3ff1340500000000,bfe9ce0780000000,3fe1eb8520000000,"
                "3fe9ce0780000000,bfe35a85a0000000,bfdae147c0000000,bfe9ce0780000000,"
                "3fe35a85a0000000,bfdae147c0000000,bfe1eb8520000000,3fdae147c0000000,"
                "bff2aaaaa0000000,3fe1eb8520000000,bfdae147c0000000,4012aaaaa0000000"
            ),
        ),
    ]
)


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
    assert all(
        sum(n == name and p == precision for n, p, _, _ in RECORDS) >= 2
        for name in PARAMETERS
        for precision in ("f64", "f32")
    )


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
        result = (ctype * out)() if isinstance(out, int) else ctypes.c_size_t()
        converted.append(ctypes.byref(result) if out == "n" else result)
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
    for field, flag in (
        ("expected", 1),
        ("found", 2),
        ("index", 4),
        ("expected_value", 8),
        ("found_value", 16),
    ):
        assert getattr(error, field) == (getattr(detail, field) if detail.set & flag else None)


def test_stub_and_version() -> None:
    """The stub names and parameters match runtime; version matches Cargo.toml."""
    tree = ast.parse((ROOT / "python/pyrmathframe/__init__.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    for name in vars(frame)["__all__"]:  # the stub lists names, not `__all__`
        node = nodes[name]
        if isinstance(node, ast.FunctionDef):
            assert list(inspect.signature(getattr(frame, name)).parameters) == [
                a.arg for a in node.args.args
            ]
    assert f'version = "{frame.__version__}"' in (ROOT / "Cargo.toml").read_text()


def test_missing_library(tmp_path: Path) -> None:
    """An explicit missing library fails import and names all three search locations."""
    missing = str(tmp_path / "missing.so")
    result = subprocess.run(  # The interpreter and script are fixed, with no shell.
        [sys.executable, "-c", "import pyrmathframe"],
        env=os.environ | {"RICEMATH_FRAME_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert str(ROOT / "target/release") in result.stderr
    assert str(ROOT / "python/pyrmathframe/_lib") in result.stderr


def test_keyword_calls() -> None:
    """Keyword calls obey the declared signature; short points fail before C reads."""
    assert frame.fef_uniform(w=2, l=3) == frame.fef_uniform(2, 3)
    with pytest.raises(TypeError):
        frame.fef_uniform(*[2])
    with pytest.raises(ValueError, match="expected 2 values"):
        frame.projected_load(2, [0], [1, 1])
