"""Bindings for the ricemath-frame library: the pyo3 module when present, else ctypes.

`pyrmathframe._native_pyo3` (the pyo3 extension) is used when it can be imported; the
environment variable RICEMATH_FRAME_PYO3_DIR names an extra folder to search for it.
Otherwise the public functions and the error classes come from the ctypes layer.
"""

import importlib
import os

from ._errors import (
    BadCorrelationError,
    BadStdDevError,
    FrameError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnavailableError,
    UnknownError,
    UnstableError,
)
from ._functions import Release, public
from ._native import LIB, LibraryNotFoundError
from ._numbers import _install
from ._uncertain import SPECS, NearLimitWarning, UncertainResult, wrap


def _pyo3() -> object | None:
    """Return the pyo3 module, or None when it cannot be imported."""
    folder = os.environ.get("RICEMATH_FRAME_PYO3_DIR")
    if folder and folder not in __path__:
        __path__.append(folder)
    try:
        return importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None


_FUNCTIONS = public()
_NATIVE = _pyo3()
if _NATIVE is not None:
    _FUNCTIONS = {name: getattr(_NATIVE, name) for name in _FUNCTIONS}
    for _class in (
        "FrameError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
        "UnstableError",
    ):
        globals()[_class] = getattr(_NATIVE, _class)
_FUNCTIONS = {
    name: wrap(name, function) if name.removesuffix("_f32") in SPECS else function
    for name, function in _FUNCTIONS.items()
}
_FUNCTIONS = _install(_FUNCTIONS)
globals().update(_FUNCTIONS)
__version__: str = LIB.rm_frame_version().decode()
__all__ = [
    "BadCorrelationError",
    "BadStdDevError",
    "FrameError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Release",
    "UnavailableError",
    "UncertainResult",
    "UnknownError",
    "UnstableError",
]
__all__ += [name for name in sorted(_FUNCTIONS) if name not in __all__]
