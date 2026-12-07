"""Pure-Python ctypes bindings for the ricemath-frame C library."""

from ._errors import (
    FrameError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
    UnstableError,
)
from ._functions import Release, public
from ._native import LIB, LibraryNotFoundError

_FUNCTIONS = public()
globals().update(_FUNCTIONS)
__version__: str = LIB.rm_frame_version().decode()
__all__ = [
    "FrameError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Release",
    "UnknownError",
    "UnstableError",
]
__all__ += [name for name in sorted(_FUNCTIONS) if name not in __all__]
