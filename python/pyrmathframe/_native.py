"""Load the C library and declare its functions with ctypes."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
_PREFIX = "" if sys.platform == "win32" else "lib"


class LibraryNotFoundError(OSError):
    """The C library is in none of the four places that are searched."""


class ErrorDetail(ctypes.Structure):
    """Mirror of `rm_frame_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


# Argument kinds: f float, p point of 2, v vector of 6, i int32 code, n size_t, M mutable array
# with its length, R read-only array with its length, W writable array with its length,
# P model pointer. The output is an array of OUT[name] values, or "n" for a size_t.
PROTOTYPES: tuple[tuple[str, str, int | str], ...] = (
    ("frame_local_stiffness", "ffff", 36),
    ("frame_global_stiffness", "fffpp", 36),
    ("truss_global_stiffness", "ffpp", 16),
    ("released_local_stiffness", "ffffi", 36),
    ("released_fixed_end", "fvi", 6),
    ("local_load", "ffpp", 2),
    ("projected_load", "fpp", 2),
    ("fef_uniform", "ff", 6),
    ("fef_partial_uniform", "ffff", 6),
    ("fef_point", "fff", 6),
    ("fef_couple", "fff", 6),
    ("fef_linear", "fffff", 6),
    ("fef_axial_uniform", "ff", 6),
    ("fef_axial_point", "fff", 6),
    ("fef_thermal", "fffffff", 6),
    ("section_forces", "vffff", 3),
    ("section_deflection", "vfffff", 2),
    ("ldlt_solve", "MM", ""),
    ("work_len", "n", "n"),
    ("frame_local_geometric_stiffness", "ff", 36),
    ("frame_global_geometric_stiffness", "fpp", 36),
    ("timoshenko_local_stiffness", "ffffff", 36),
    ("timoshenko_global_stiffness", "fffffpp", 36),
    ("spring_local_stiffness", "ffffff", 36),
    ("spring_fixed_end", "fffffv", 6),
    ("check_slices", "nnnn", "n"),
    ("truss_check", "P", ""),
    ("frame_check", "P", ""),
    ("truss_solve", "PWWW", ""),
    ("bar_forces", "PRW", ""),
    ("frame_solve", "PWWW", ""),
    ("member_end_forces", "PRW", ""),
    ("frame3d_rotation", "ttt", 9),
    ("frame3d_local_stiffness", "fffffff", 144),
    ("frame3d_global_stiffness", "ffffffttt", 144),
    ("frame3d_amplify_p_delta_af", "fff", 1),
)


def _argtypes(kinds: str, ctype: type, out: int | str) -> list[object]:
    pointer = ctypes.POINTER(ctype)
    table = {
        "f": [ctype],
        "p": [pointer],
        "v": [pointer],
        "t": [pointer],
        "i": [ctypes.c_int32],
        "n": [ctypes.c_size_t],
        "P": [ctypes.c_void_p],
    }
    types: list[object] = []
    for kind in kinds:
        types += table.get(kind, [pointer, ctypes.c_size_t])
    if out == "n":
        types.append(ctypes.POINTER(ctypes.c_size_t))
    elif out:
        types.append(pointer)
    return [*types, ctypes.POINTER(ErrorDetail)]


def _module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    origin = spec.origin if spec else None
    return Path(origin) if origin and Path(origin).is_file() else None


def load() -> ctypes.CDLL:
    """Find and open the library, then declare every function."""
    name = f"{_PREFIX}ricemath_frame_capi{_SUFFIX}"
    bundled = Path(__file__).resolve().parent / "_lib" / name
    here = ROOT / "target" / "release" / name
    given = os.environ.get("RICEMATH_FRAME_LIB")
    module = _module_file()
    path = (
        Path(given)
        if given
        else bundled
        if bundled.is_file()
        else here
        if here.is_file()
        else module
    )
    if path is None or not path.is_file():
        message = (
            f"library not found: RICEMATH_FRAME_LIB={given!r}, "
            f"installed {str(bundled)!r}, default {str(here)!r}, "
            f"pyo3 module {str(module) if module else None!r}"
        )
        raise LibraryNotFoundError(message)
    lib = ctypes.CDLL(str(path))
    lib.rm_frame_error_kind.argtypes = [ctypes.c_int32]
    lib.rm_frame_error_kind.restype = ctypes.c_int32
    lib.rm_frame_error_kind_name.argtypes = [ctypes.c_int32]
    lib.rm_frame_error_kind_name.restype = ctypes.c_char_p
    lib.rm_frame_version.argtypes = []
    lib.rm_frame_version.restype = ctypes.c_char_p
    for name, kinds, out in PROTOTYPES:
        for suffix, ctype in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            if name == "work_len" and suffix:
                continue
            function = getattr(lib, f"rm_frame_{name}{suffix}")
            function.argtypes = _argtypes(kinds, ctype, out)
            function.restype = ctypes.c_int32
    return lib


LIB = load()
