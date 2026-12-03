"""Calls from eight threads give the same bits and errors as the serial run."""

from __future__ import annotations

import struct
from concurrent.futures import ThreadPoolExecutor

import ricemath_frame as frame
from test_replay import Record, _arguments, _flatten, read_records

# The C library has no state, and each call makes its own detail struct on the
# calling thread, so calls share nothing. ctypes releases the interpreter lock
# during a foreign call, so these calls really overlap. Every call below also
# builds its own argument buffers.
ROUNDS = 4
WORKERS = 8


def run(record: Record) -> tuple:
    """Make one call with fresh buffers; return the result bits or the error fields."""
    function, args, output = _arguments(record)
    try:
        result = function(*args)
    except frame.FrameError as error:
        return "error", type(error), error.status, error.name
    values = _flatten(output) if output else _flatten(result)
    if record.name == "frame_solve_p_delta":
        values.append(result)
    return "value", tuple(struct.pack(">d", value) for value in values)


def test_threads_equal_serial() -> None:
    """Given 8 threads, when every row runs 4 times, then each result equals the serial one."""
    records, _ = read_records()
    serial = [run(record) for record in records]
    assert any(item[0] == "error" for item in serial)
    assert any(item[0] == "value" for item in serial)
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        rounds = [list(pool.map(run, records)) for _ in range(ROUNDS)]
    differences = [
        f"{record.precision} {record.name} {record.case}"
        for results in rounds
        for record, want, got in zip(records, serial, results, strict=True)
        if got != want
    ]
    assert not differences, f"{len(differences)} differences, first: {differences[:10]}"
