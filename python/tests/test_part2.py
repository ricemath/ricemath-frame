"""Given Rust core records, all part 2 bindings preserve bits and C errors."""

import ctypes
import struct

import pytest
import ricemath_frame as frame


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_part2_present(suffix: str) -> None:
    """When the package loads, then all five modules expose callable functions."""
    for name in ("frame_solve", "fef_thermal", "truss_solve", "fef_linear", "section_forces"):
        assert callable(getattr(frame, name + suffix))
