"""Inclined supports and banded solver: values of the Rust results and the error kinds."""

from __future__ import annotations

import struct
from pathlib import Path

import pyrmathframe as frame
import pytest

TSV = Path(__file__).resolve().parents[2] / "ada" / "tests" / "inclined_band_vectors.tsv"
AXES = (0.6, 0.8)
NAMES = (
    "inclined_rotation",
    "inclined_restrain",
    "inclined_restore",
    "half_bandwidth",
    "band_from_dense",
    "band_ldlt_solve",
)


def _rust() -> dict[str, dict[str, list[float]]]:
    """Read the Rust results; a f32 value sits in the low 8 hex digits."""
    table: dict[str, dict[str, list[float]]] = {}
    for line in TSV.read_text().splitlines()[1:]:
        kind, name, bits = line.split("\t")
        words = bits.split(",")
        if kind == "f32":
            values = [struct.unpack(">f", bytes.fromhex(w[8:]))[0] for w in words]
        else:
            values = [struct.unpack(">d", bytes.fromhex(w))[0] for w in words]
        table.setdefault(kind, {})[name] = values
    return table


RUST = _rust()


def _close(got: object, want: list[float], kind: str) -> None:
    flat = [x for row in got for x in row] if isinstance(got[0], tuple) else list(got)
    assert len(flat) == len(want)
    tolerance = 1e-12 if kind == "f64" else 1e-5
    for a, b in zip(flat, want, strict=True):
        assert abs(a - b) <= tolerance * max(1.0, abs(b))


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_functions_match_rust_values(kind: str) -> None:
    """Given the Rust inputs, when each function runs, then the values match the Rust results."""
    suffix = "_f32" if kind == "f32" else ""
    call = {name: getattr(frame, name + suffix) for name in NAMES}
    want = RUST[kind]
    matrix, load = want["matrix"], want["load"]
    _close(call["inclined_rotation"](*AXES), want["rotation"], kind)
    k, f = call["inclined_restrain"](matrix, load, 1, *AXES)
    _close(k, want["restrain_k"], kind)
    _close(f, want["restrain_f"], kind)
    _close(call["inclined_restore"](load, 1, *AXES), want["restore"], kind)
    width = call["half_bandwidth"](matrix, 6)
    assert width == 2
    band = call["band_from_dense"](matrix, 6, width)
    _close(band, want["band"], kind)
    _close(call["band_ldlt_solve"](band, width, load), want["solution"], kind)


def test_inputs_are_not_changed() -> None:
    """Given lists, when the in-place functions run, then the lists keep their values."""
    k, f = [10.0, 0, 0, 0, 20.0, 0, 0, 0, 5.0], [7.0, 0.0, 0.0]
    frame.inclined_restrain(k, f, 0, *AXES)
    assert k == [10.0, 0, 0, 0, 20.0, 0, 0, 0, 5.0]
    assert f == [7.0, 0.0, 0.0]


def test_rust_example_values() -> None:
    """Given the Rust doc examples, when run, then the values equal them."""
    assert frame.inclined_rotation(*AXES) == ((0.6, 0.8, 0.0), (-0.8, 0.6, 0.0), (0.0, 0.0, 1.0))
    assert frame.inclined_restore([1.0, 0.0, 0.0], 0, *AXES) == (0.6, 0.8, 0.0)
    assert frame.band_from_dense([2.0, -1.0, -1.0, 2.0], 2, 1) == (2.0, 0.0, 2.0, -1.0)
    assert frame.half_bandwidth([2.0, -1, 0, -1, 2, -1, 0, -1, 2], 3) == 1
    x = frame.band_ldlt_solve([2.0, 0.0, 2.0, -1.0], 1, [1.0, 1.0])
    assert all(abs(v - 1.0) < 1e-15 for v in x)


def _name(call: object, *args: object) -> tuple[type, str | None]:
    with pytest.raises(frame.FrameError) as caught:
        call(*args)  # type: ignore[operator]
    return type(caught.value), caught.value.name


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_inputs_name_the_argument(suffix: str) -> None:
    """Given a bad input, when called, then the error kind and argument name are those of Rust."""

    def get(name: str) -> object:
        return getattr(frame, name + suffix)

    assert _name(get("inclined_rotation"), 1.0, 1.0) == (frame.InvalidInputError, "cos")
    assert _name(get("inclined_restrain"), [1.0] * 9, [0.0] * 3, 1, 1.0, 0.0) == (
        frame.InvalidInputError,
        "node",
    )
    assert _name(get("inclined_restore"), [0.0] * 3, 2, 1.0, 0.0) == (
        frame.InvalidInputError,
        "node",
    )
    assert _name(get("half_bandwidth"), [1.0] * 3, 2) == (frame.InvalidInputError, "a")
    assert _name(get("band_from_dense"), [1.0] * 3, 2, 1) == (frame.InvalidInputError, "a")
    assert (
        _name(get("band_ldlt_solve"), [1.0, 0.0, 1.0, 1.0], 1, [1.0, 1.0])[0] is frame.UnstableError
    )
    assert _name(get("band_ldlt_solve"), [1.0] * 3, 1, [1.0, 1.0]) == (
        frame.InvalidInputError,
        "band",
    )
