"""The pyo3 module pyrmframe._native_pyo3 has the exception classes of the ctypes layer.

Each test is one Given / When / Then criterion of the pyo3 row, part (a). The gate
builds the module and sets RICEMATH_FRAME_PYO3_DIR to the folder that holds
_native_pyo3.abi3.so.
"""

from __future__ import annotations

import importlib
import inspect
import os
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmframe
import pytest
from pyrmframe import _errors
from pyrmframe._native import ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
NAME = "pyrmframe._native_pyo3"


def native() -> ModuleType:
    """Import pyrmframe._native_pyo3 from the folder that the gate gives."""
    folder = os.environ.get("RICEMATH_FRAME_PYO3_DIR")
    assert folder, "RICEMATH_FRAME_PYO3_DIR is not set (the gate pyo3 step sets it)"
    if folder not in pyrmframe.__path__:
        pyrmframe.__path__.append(folder)
    return importlib.import_module(NAME)


def ctypes_classes() -> dict[str, type[_errors.FrameError]]:
    """Return FrameError and each subclass in python/pyrmframe/_errors.py, by name."""
    return {
        name: value
        for name, value in vars(_errors).items()
        if inspect.isclass(value) and issubclass(value, _errors.FrameError)
    }


def raised(base: type[Exception], call: Callable[..., object], *args: object) -> Exception:
    """Return the exception of class base (or a subclass) that call(*args) raises."""
    with pytest.raises(base) as info:
        call(*args)
    return info.value


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """Given the root Cargo.toml, when parsed, then python/pyo3 is excluded, not a member.

    The gate pyo3 step also runs cargo metadata at the root and checks that no package
    of the root workspace has its manifest under python/pyo3.
    """
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    assert workspace["exclude"] == ["python/pyo3"]
    assert all(not member.startswith("python") for member in workspace["members"])
    assert "workspace" in tomllib.loads((PACKAGE / "Cargo.toml").read_text())


def test_pyo3_manifest_is_pinned_and_linted() -> None:
    """Given python/pyo3/Cargo.toml, when parsed, then it is a pinned, linted cdylib."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    version = pyo3["version"]
    assert version.startswith("=")
    assert version[1:].count(".") == 2
    assert sorted(pyo3["features"]) == ["abi3-py311", "extension-module"]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text())
    locked = [p["version"] for p in lock["package"] if p["name"] == "pyo3"]
    assert locked == [version[1:]]
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]


def test_compiled_module_imports() -> None:
    """Given the built module, when it is imported, then its __name__ is the full name."""
    module = native()
    assert module.__name__ == NAME
    assert importlib.import_module(NAME) is module


def test_exception_classes_match_the_ctypes_layer() -> None:
    """Given each ctypes class, when read from the pyo3 module, then it matches."""
    module = native()
    status = {cls.__name__: kind for kind, cls in _errors.KINDS.items()}
    assert {cls.__name__: kind for kind, cls in module.KINDS.items()} == status
    fields = set(vars(_errors.FrameError(1, ErrorDetail())))
    pyo3_fields = set(vars(raised(module.FrameError, module.raise_status, 1)))
    assert pyo3_fields == fields
    for name, cls in ctypes_classes().items():
        other = getattr(module, name)
        assert inspect.isclass(other)
        assert other.__module__ == NAME
        assert [c.__name__ for c in other.__mro__] == [c.__name__ for c in cls.__mro__]
        assert other.__doc__ == cls.__doc__


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 6, 7, 255, 1 + 256, 4 + 3 * 256])
def test_status_maps_to_the_same_class(status: int) -> None:
    """Given a C status, when pyo3 raises its error, then the class is the ctypes class."""
    module = native()
    expected = raised(_errors.FrameError, _errors.check, status, ErrorDetail())
    error = raised(module.FrameError, module.raise_status, status)
    assert type(error).__name__ == type(expected).__name__
    assert isinstance(error, module.FrameError)
    assert vars(error) == vars(expected)
    assert str(error) == str(expected)


@pytest.mark.parametrize(
    ("variant", "name", "kind"),
    [
        ("invalid_input", "InvalidInputError", 1),
        ("unstable", "UnstableError", 2),
        ("no_value", "NoValueError", 3),
    ],
)
def test_core_error_maps_to_the_class_of_its_status(variant: str, name: str, kind: int) -> None:
    """Given a core error, when pyo3 raises it, then the class is that of its C status."""
    module = native()
    error = raised(module.FrameError, module.raise_core_error, variant)
    assert type(error).__name__ == name
    assert type(error).__name__ == _errors.KINDS[kind].__name__
    assert vars(error)["status"] == kind
    assert vars(error)["kind"] == kind
    assert module.raise_core_error("none") == 0
    assert module.raise_status(0) is None
