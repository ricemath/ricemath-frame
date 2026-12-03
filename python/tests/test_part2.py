"""Given Rust core records, all part 2 bindings preserve bits and C errors."""

import ctypes
import os
import struct

import pytest
import ricemath_frame as frame
from ricemath_frame._functions import PART2, _convert
from ricemath_frame._native import LIB, ErrorDetail
from test_part1 import ROOT, _numbers


def _rows(key: str, rows: list, *, truss: bool) -> list:
    if key in {"bars", "members"}:
        rows = [[int(r[0]), int(r[1]), *r[2:]] for r in rows]
        if not truss:
            rows = [[*r[:-1], int(r[-1])] for r in rows]
    elif key == "supports":
        rows = [(int(r[0]), list(map(int, r[1:4])), r[4:]) for r in rows]
    elif key in {"loads", "member_loads"}:
        rows = [(int(r[0]), r[1:]) for r in rows]
    return rows


def _model_args(name: str, values: list) -> list:
    truss = name.startswith(("truss", "bar_"))
    keys = ["nodes", "bars" if truss else "members", "supports", "loads"]
    widths = [2, 4 if truss else 6, 7, 4]
    if not truss:
        keys.append("member_loads")
        widths.append(7)
    counts, values = values[: len(keys)], values[len(keys) :]
    model = {}
    for key, width, count in zip(keys, widths, counts, strict=True):
        rows = [values[k : k + width] for k in range(0, width * int(count), width)]
        values = values[width * int(count) :]
        rows = _rows(key, rows, truss=truss)
        model[key] = rows
    dofs = int(counts[0]) * (2 if truss else 3)
    work, disp, react = [0.0] * (dofs * (dofs + 1)), [0.0] * dofs, [0.0] * dofs
    if name in {"bar_forces", "member_end_forces"}:
        return [model, values, [0.0] * int(counts[1]) * (1 if truss else 6)]
    if name in {"bar_forces_imposed", "truss_solve_imposed"}:
        count = int(values[0])
        strain, rest = values[1 : 1 + count], values[1 + count :]
        if name == "bar_forces_imposed":
            return [model, strain, rest, [0.0] * int(counts[1])]
        return [model, strain, rest, work, disp, react]
    if name == "frame_solve_p_delta":
        return [model, int(values[0]), values[1], [0.0] * int(counts[1]), work, disp, react]
    return [model, *([values] if values else []), work, disp, react]


def _records() -> list:
    # Hex patterns are produced by one native Rust fixture_results run, never hand-entered.
    source = (ROOT / "wasm/src/lib.rs").read_text().split("pub const FUNCTION_NAMES:", 1)[1]
    names = [
        line.split('c"')[1].split('"')[0]
        for line in source.split("];", 1)[0].splitlines()
        if 'c"' in line
    ]
    records, seen = [], {}
    for line in (ROOT / os.environ["RICEMATH_FRAME_RESULTS"]).read_text().splitlines():
        if line.startswith("END "):
            continue
        _, precision, index, _, raw, want, status, _ = line.split("\t")
        name = names[int(index)]
        used = seen.setdefault((name, precision), set())
        if name not in PART2 or int(status) or raw in used or len(used) == 2:
            continue
        values = _numbers(raw)
        if PART2[name][1].startswith("P"):
            args = _model_args(name, values)
        else:
            args = []
            for kind in PART2[name][1]:
                size = {"v": 6, "h": 4}.get(kind, 1)
                part, values = values[:size], values[size:]
                args.append(part if size > 1 else part[0])
        records.append((name, precision, args, _numbers(want)))
        used.add(raw)
    return records


RECORDS = _records()


@pytest.mark.parametrize(("name", "precision", "args", "want"), RECORDS)
def test_native_bits(name: str, precision: str, args: list, want: list) -> None:
    """Given two valid inputs, when called, then each precision preserves Rust bits."""
    result = getattr(frame, name + ("_f32" if precision == "f32" else ""))(*args)
    parameters, kinds, _ = PART2[name]
    if "P" in kinds:
        outputs = dict(zip(parameters, args, strict=True))
        result_values = outputs["disp"] + outputs["react"] if "work" in outputs else outputs["out"]
        if name == "frame_solve_p_delta":
            result_values += outputs["axial"] + [result]
    else:
        result_values = result
    fmt = "<f" if precision == "f32" else "<d"
    assert [struct.pack(fmt, v) for v in result_values] == [struct.pack(fmt, v) for v in want]


def test_coverage() -> None:
    """Then every new function has two distinct valid inputs in each precision."""
    assert all(
        sum(n == name and p == precision for n, p, _, _ in RECORDS) == 2
        for name in PART2
        for precision in ("f64", "f32")
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "name", ["frame_solve", "truss_solve", "fef_thermal", "fef_linear", "section_forces"]
)
def test_error_details(name: str, suffix: str) -> None:
    """Given invalid input, when called, then class and detail match the C call."""
    args = next(a for n, p, a, _ in RECORDS if n == name and p == "f64")
    args = list(args)
    if name.endswith("solve"):
        args[1] = []
    else:
        args[-1] = -1.0
    parameters, kinds, out = PART2[name]
    ctype = ctypes.c_float if suffix else ctypes.c_double
    converted, _keep, _writes = _convert(name, kinds, parameters, args, ctype)
    detail = ErrorDetail()
    if out:
        converted.append((ctype * out)())
    status = getattr(LIB, "rm_frame_" + name + suffix)(*converted, ctypes.byref(detail))
    assert status & 255 == 1
    with pytest.raises(frame.InvalidInputError) as caught:
        getattr(frame, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        detail.field.decode(),
        detail.reason.decode(),
        (status >> 8) - 1,
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_keywords_and_short_vectors(suffix: str) -> None:
    """Given keyword inputs or a short vector, then binding and length checks hold."""
    function = getattr(frame, "fef_axial_point" + suffix)
    assert function(p=3, a=1, l=4) == function(3, 1, 4)
    function = getattr(frame, "section_deflection_linear" + suffix)
    with pytest.raises(ValueError, match="expected 4 values"):
        function([0.0] * 6, 1, 1, [1, 2, 3], 4, 2)
