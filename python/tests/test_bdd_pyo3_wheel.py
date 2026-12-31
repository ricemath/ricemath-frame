"""Each test is one Given / When / Then criterion of the pyo3 row, part (c): the maturin wheel.

The gate runs this file with the interpreter of a fresh virtual environment that holds the
wheel, from a folder outside the checkout. RICEMATH_FRAME_WHEEL names the wheel file.
"""

from __future__ import annotations

import importlib.util
import os
import re
import sys
import tomllib
import zipfile
from importlib.resources import files
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathframe

if TYPE_CHECKING:
    from types import ModuleType

TESTS = Path(__file__).resolve().parent
PYTHON = TESTS.parent
REPO = PYTHON.parent
NATIVE = "pyrmathframe._native_pyo3"
# The runners of the wheels workflow, from the template: (runner, platform name).
RUNNERS = {
    "ubuntu-24.04",
    "ubuntu-24.04-arm",
    "macos-15-intel",
    "macos-15",
    "windows-2025",
    "windows-11-arm",
}


def plain(function: object) -> object:
    """Return the function that an uncertain-path wrapper calls, or the function itself."""
    return getattr(function, "__wrapped__", function)


def wheel() -> Path:
    """Return the wheel file that RICEMATH_FRAME_WHEEL names."""
    path = os.environ.get("RICEMATH_FRAME_WHEEL")
    assert path, "RICEMATH_FRAME_WHEEL must name the built pyrmathframe wheel"
    return Path(path)


def replay() -> ModuleType:
    """Load python/tests/test_replay.py of the checkout as a module."""
    spec = importlib.util.spec_from_file_location("pyrmathframe_replay", TESTS / "test_replay.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def test_installed_wheel_uses_the_compiled_module() -> None:
    """Given the installed wheel, when pyrmathframe is imported, then _native_pyo3 is in use."""
    package = Path(pyrmathframe.__file__).resolve().parent
    assert package != PYTHON / "pyrmathframe", f"pyrmathframe comes from the checkout: {package}"
    assert sys.prefix != sys.base_prefix, "the interpreter is not a virtual environment"
    assert Path(sys.prefix).resolve() in package.parents, (
        f"pyrmathframe is not installed: {package}"
    )
    assert "RICEMATH_FRAME_PYO3_DIR" not in os.environ
    native = sys.modules.get(NATIVE)
    assert native is not None, f"{NATIVE} is not imported"
    assert vars(pyrmathframe)["_NATIVE"] is native
    native_file = native.__file__
    assert native_file is not None, f"{NATIVE} has no file"
    assert Path(native_file).resolve().parent == package
    assert Path(native_file).name.startswith("_native_pyo3.")
    for name in vars(pyrmathframe)["_FUNCTIONS"]:
        assert plain(getattr(pyrmathframe, name)) is getattr(native, name), name
    assert pyrmathframe.FrameError is native.FrameError


def test_replay_through_pyo3_has_equal_bits() -> None:
    """Given the installed wheel, when the replay runs, then every f64 and f32 line passes."""
    module = replay()
    native = sys.modules[NATIVE]
    for name, (function, _, _) in module.FUNCTIONS.items():
        assert plain(function) is getattr(native, name), name
        if name != "work_len":
            assert plain(getattr(pyrmathframe, name + "_f32")) is getattr(native, name + "_f32"), (
                name
            )
    module.test_every_function_covered()
    module.test_fixture_rows_replay()


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    names = set(zipfile.ZipFile(wheel()).namelist())
    assert any(re.fullmatch(r"pyrmathframe/_native_pyo3\.(abi3\.so|pyd)", name) for name in names)
    for layer in (
        "__init__.py",
        "_native.py",
        "_functions.py",
        "_errors.py",
        "__init__.pyi",
    ):
        assert f"pyrmathframe/{layer}" in names, layer
    assert any(name.startswith("pyrmathframe/_lib/") for name in names), "no C library"


def test_installed_wheel_assistant_resource() -> None:
    """Given the installed wheel, its assistant resource equals the repository catalog."""
    resource = files("pyrmathframe").joinpath("assistant.json").read_bytes()
    assert resource == (REPO / "docs/assistant/functions.json").read_bytes()
    with zipfile.ZipFile(wheel()) as archive:
        assert archive.read("pyrmathframe/assistant.json") == resource


def test_pyproject_uses_maturin() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    data = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    assert any(item.startswith("maturin") for item in data["build-system"]["requires"])
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == NATIVE
    cargo = tomllib.loads((PYTHON / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    features = cargo["dependencies"]["pyo3"]["features"] + maturin.get("features", [])
    assert any(re.fullmatch(r"(pyo3/)?abi3(-py3\d+)?", feature) for feature in features)


def test_workflow_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, then only the publish job publishes, on a py-v tag, with no secret."""
    text = (REPO / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "maturin" in text
    assert "cibuildwheel" not in text
    assert set(re.findall(r"os: ([a-z0-9.-]+),", text)) == RUNNERS
    assert "secrets." not in text
    assert 'tags: ["py-v*"]' in text
    assert 'tags: ["v*"]' not in text
    assert text.count("pypa/gh-action-pypi-publish@") == 1
    publish = text[text.index("\n  publish:") :]
    assert "pypa/gh-action-pypi-publish@" in publish
    assert "needs: wheels" in publish
    assert "if: startsWith(github.ref, 'refs/tags/py-v')" in publish
    assert text.count("id-token") == 1
    assert "id-token: write" in publish
    assert not re.search(r"twine|upload-pypi", text)


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the overhead note."""
    text = (REPO / "docs" / "python.md").read_text(encoding="utf-8")
    assert "the wheel uses the compiled pyo3 module" in text.lower()
    assert "## Call overhead: ctypes and pyo3" in text
