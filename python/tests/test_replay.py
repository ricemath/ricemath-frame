"""Replay every native Rust fixture record through the public Python package."""

from __future__ import annotations

import os
import re
import struct
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

import ricemath_frame as frame

if TYPE_CHECKING:
    from collections.abc import Callable

# Layout: f scalar, p point, v six-vector, h four-vector; special layouts have decoders.
# Integer positions refer to the flattened native argument list, before grouping.
FUNCTIONS = {
    name: (getattr(frame, name), layout, integers)
    for name, layout, integers in (
        ("frame_local_stiffness", "ffff", ()),
        ("frame_global_stiffness", "fffpp", ()),
        ("truss_global_stiffness", "ffpp", ()),
        ("released_local_stiffness", "fffff", (4,)),
        ("released_fixed_end", "fvf", (7,)),
        ("local_load", "ffpp", ()),
        ("projected_load", "fpp", ()),
        ("fef_uniform", "ff", ()),
        ("fef_partial_uniform", "ffff", ()),
        ("fef_point", "fff", ()),
        ("fef_couple", "fff", ()),
        ("fef_linear", "fffff", ()),
        ("fef_axial_uniform", "ff", ()),
        ("fef_axial_point", "fff", ()),
        ("fef_thermal", "fffffff", ()),
        ("section_forces", "vffff", ()),
        ("section_deflection", "vfffff", ()),
        ("ldlt_solve", "ldlt", (0,)),
        ("work_len", "f", (0,)),
        ("truss_solve", "model", (0, 1, 2, 3)),
        ("bar_forces", "model", (0, 1, 2, 3)),
        ("frame_solve", "model", (0, 1, 2, 3, 4)),
        ("member_end_forces", "model", (0, 1, 2, 3, 4)),
        ("section_forces_point", "vffff", ()),
        ("section_forces_linear", "vffffff", ()),
        ("section_forces_couple", "vffff", ()),
        ("section_deflection_point", "vffffff", ()),
        ("section_deflection_couple", "vffffff", ()),
        ("section_deflection_linear", "vffhff", ()),
        ("frame_local_geometric_stiffness", "ff", ()),
        ("frame_global_geometric_stiffness", "fpp", ()),
        ("frame_solve_with_axial", "model", (0, 1, 2, 3, 4)),
        ("frame_solve_p_delta", "model", (0, 1, 2, 3, 4)),
        ("frame_solve_prescribed", "model", (0, 1, 2, 3, 4)),
        ("check_slices", "slices", (0, 1, 2)),
        ("timoshenko_local_stiffness", "ffffff", ()),
        ("timoshenko_global_stiffness", "fffffpp", ()),
        ("spring_local_stiffness", "ffffff", ()),
        ("spring_fixed_end", "fffffv", ()),
        ("truss_solve_imposed", "model", (0, 1, 2, 3)),
        ("bar_forces_imposed", "model", (0, 1, 2, 3)),
    )
}


@dataclass(frozen=True)
class Record:
    """One native call, with expected bits and the available error detail field."""

    precision: str
    name: str
    case: str
    arguments: tuple[float, ...]
    bits: str
    status: int
    field: str


def decode_numbers(raw: str) -> tuple[float, ...]:
    """Decode the native f64 slots, including exact f32 values widened to f64."""
    if raw == "-":
        return ()
    words = raw.split(",")
    assert all(re.fullmatch(r"[0-9a-f]{16}", word) for word in words), raw
    return tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words)


def read_records() -> tuple[list[Record], int]:
    """Read a complete stream; a missing environment variable is a hard failure."""
    path = os.environ.get("RICEMATH_FRAME_RESULTS")
    assert path, "RICEMATH_FRAME_RESULTS must name the native fixture_results.tsv"
    source = (Path(__file__).resolve().parents[2] / "wasm/src/lib.rs").read_text()
    catalog = source.split("pub const FUNCTION_NAMES:", 1)[1].split("];", 1)[0]
    names = re.findall(r'c"([^"]+)"', catalog)
    records, end = [], None
    for line in Path(path).read_text().splitlines():
        assert end is None, "END must occur exactly once, at the end"
        if line.startswith("END "):
            end = int(line[4:])
            continue
        tag, precision, index, case, raw, bits, status, field = line.split("\t")
        assert tag == "R"
        assert precision in {"f64", "f32"}
        number = int(index)
        assert 0 <= number < len(names), f"unknown function number {index}"
        decode_numbers(bits)
        records.append(
            Record(precision, names[number], case, decode_numbers(raw), bits, int(status), field)
        )
    assert end is not None, "missing END count"
    return records, end


def _model_row(key: str, row: list) -> list | tuple:
    if key == "nodes":
        return row
    if key == "supports":
        return int(row[0]), list(map(int, row[1:4])), row[4:]
    if key in {"loads", "member_loads"}:
        return int(row[0]), row[1:]
    tail = row[2:] if key == "bars" else [*row[2:-1], int(row[-1])]
    return [int(row[0]), int(row[1]), *tail]


def _model_arguments(name: str, values: list) -> tuple[list, list[list]]:
    truss = name.startswith(("truss", "bar_"))
    groups = [("nodes", 2), ("bars" if truss else "members", 4 if truss else 6)]
    groups += [("supports", 7), ("loads", 4)]
    if not truss:
        groups.append(("member_loads", 7))
    counts, values = values[: len(groups)], values[len(groups) :]
    model = {}
    for (key, width), count in zip(groups, counts, strict=True):
        length = int(count) * width
        model[key] = [_model_row(key, values[k : k + width]) for k in range(0, length, width)]
        values = values[length:]
    dofs = int(counts[0]) * (2 if truss else 3)
    work, disp, react = [0.0] * (dofs * (dofs + 1)), [0.0] * dofs, [0.0] * dofs
    extras = []
    if name.endswith("imposed"):
        length = int(values[0])
        extras, values = [values[1 : 1 + length]], values[1 + length :]
    if name == "frame_solve_p_delta":
        axial = [0.0] * int(counts[1])
        args = [model, int(values[0]), values[1], axial, work, disp, react]
        return args, [disp, react, axial]
    if values or name in {
        "frame_solve_with_axial",
        "frame_solve_prescribed",
        "truss_solve_imposed",
        "bar_forces_imposed",
        "bar_forces",
        "member_end_forces",
    }:
        extras.append(values)
    if "solve" in name:
        return [model, *extras, work, disp, react], [disp, react]
    output = [0.0] * (int(counts[1]) * (1 if truss else 6))
    return [model, *extras, output], [output]


def _arguments(record: Record) -> tuple[Callable, list, list[list]]:
    function, layout, integers = FUNCTIONS[record.name]
    if record.precision == "f32" and record.name != "work_len":
        function = getattr(frame, function.__name__ + "_f32")
    values = list(record.arguments)
    for index in integers:
        values[index] = int(values[index])
    if layout == "model":
        args, output = _model_arguments(record.name, values)
        return function, args, output
    if layout == "ldlt":
        length = int(values[0])
        return function, [values[1 : 1 + length], values[1 + length :]], []
    if layout == "slices":
        n, work, disp = values[:3]
        return function, [n, work, disp, len(values) - 3 - work - disp], []
    args = []
    for kind in layout:
        width = {"p": 2, "v": 6, "h": 4}.get(kind, 1)
        part, values = values[:width], values[width:]
        assert len(part) == width, record
        args.append(part if width > 1 else part[0])
    assert not values, record
    return function, args, []


def _flatten(result: object) -> list:
    if result is None:
        return []
    if isinstance(result, (tuple, list)):
        return [value for part in result for value in _flatten(part)]
    return [result]


def expected_status(record: Record) -> int:
    """Translate logical model positions to C positions, counting slice lengths."""
    positions = {
        "truss_solve": (1, 2, 4, 6),
        "frame_solve": (1, 2, 4, 6),
        "bar_forces": (1, 2, 4),
        "member_end_forces": (1, 2, 4),
        "frame_solve_with_axial": (1, 2, 4, 6, 8),
        "frame_solve_prescribed": (1, 2, 4, 6, 8),
        "frame_solve_p_delta": (1, 2, 3, 4, 6, 8, 10),
        "truss_solve_imposed": (1, 2, 4, 6, 8, 10),
        "bar_forces_imposed": (1, 2, 4, 6),
    }
    if record.status & 255 != 1 or record.name not in positions:
        return record.status
    logical = (record.status >> 8) - 1
    return (positions[record.name][logical] << 8) | 1


def compare_call(record: Record) -> str | None:
    """Run one public call with fresh buffers and return its difference, if any."""
    function, args, output = _arguments(record)
    status, kind, field, bits = 0, 0, "-", "-"
    try:
        result = function(*args)
        values = _flatten(output) if output else _flatten(result)
        if record.name == "frame_solve_p_delta":
            values.append(result)
        bits = ",".join(struct.pack(">d", value).hex() for value in values) or "-"
    except frame.FrameError as error:
        status, kind, field = error.status, error.kind, error.name or "-"
    got = status, kind, field, bits
    want = expected_status(record), record.status & 255, record.field, record.bits
    if got != want:
        return f"{record.precision} {record.name} {record.case}: got {got}, expected {want}"
    return None


def test_fixture_rows_replay() -> None:
    """Given native rows, when Python calls each, then bits, status and field agree."""
    records, _ = read_records()
    differences = []
    total = 0
    for record in records:
        difference = compare_call(record)
        if difference is not None:
            total += 1
            if len(differences) < 10:
                differences.append(difference)
    assert total == 0, f"{total} replay differences (first ten):\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given a complete stream, when counted, then END and both precisions agree."""
    records, end = read_records()
    assert len(records) == end
    assert end > 0
    assert {(record.name, record.precision) for record in records} == {
        (name, precision) for name in FUNCTIONS for precision in ("f64", "f32")
    }
