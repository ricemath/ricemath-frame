"""The PyPI page python/README.md: section order, links and examples that run."""

from __future__ import annotations

import ast
import contextlib
import io
import os
import re
import runpy
import sys
import tempfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
EXAMPLE = re.compile(
    r"^```python\n(?P<code>(?:(?!```).*\n)*)```\n\nOutput:\n\n```text\n(?P<out>(?:(?!```).*\n)*)```$",
    re.MULTILINE,
)
SECTIONS = [
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
]


def examples() -> list[tuple[str, str]]:
    """Return each (code, output) pair of the page."""
    return [(m["code"], m["out"]) for m in EXAMPLE.finditer(README)]


def run(code: str) -> str:
    """Run one example in a fresh namespace and return what it prints."""
    library = ROOT / "target/release/libricemath_frame_capi.so"
    if "RICEMATH_FRAME_LIB" not in os.environ and library.is_file():
        os.environ["RICEMATH_FRAME_LIB"] = str(library)
    if str(ROOT / "python") not in sys.path:
        sys.path.insert(0, str(ROOT / "python"))
    out = io.StringIO()
    with tempfile.TemporaryDirectory() as folder:
        script = Path(folder) / "example.py"
        script.write_text(code, encoding="utf-8")
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script), run_name="__main__")
    return out.getvalue()


def test_sections_in_order() -> None:
    """Given the page, when the headings are read, then they come in the task order."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathframe"
    positions = [lines.index(heading) for heading in SECTIONS]
    assert positions == sorted(positions)
    assert lines[-1] == "<!-- user-page -->"


def test_links_are_absolute_or_in_page() -> None:
    """Given the page, when the links are read, then each is https or a # link to a heading."""
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", line.lstrip("# ").lower()).replace(" ", "-")
        for line in README.splitlines()
        if line.startswith("#")
    }
    targets = re.findall(r"\]\(([^)\s]+)\)", README)
    assert targets
    for target in targets:
        if target.startswith("#"):
            assert target[1:] in anchors, target
        else:
            assert target.startswith("https://"), target


def test_every_public_function_has_a_full_section() -> None:
    """Given the stub, when the page is read, then each function has all the parts."""
    stub = ast.parse((ROOT / "python/pyrmathframe/__init__.pyi").read_text(encoding="utf-8"))
    names = [n.name for n in stub.body if isinstance(n, ast.FunctionDef)]
    assert names
    for name in names:
        if name.endswith("_f32"):
            continue
        match = re.search(rf"^### `{name}`\n(.*?)(?=^##)", README, re.MULTILINE | re.DOTALL)
        assert match, name
        body = match[1]
        for part in ("**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**"):
            assert part in body, (name, part)
        for part in ("- **Errors:**", "- **Example:**", "- **Method:**"):
            assert part in body, (name, part)
        if name != "work_len":
            assert f"`{name}_f32`" in body, name


def test_examples_exist() -> None:
    """Given the page, when the examples are counted, then there is one for each function."""
    stub = ast.parse((ROOT / "python/pyrmathframe/__init__.pyi").read_text(encoding="utf-8"))
    count = sum(
        1 for n in stub.body if isinstance(n, ast.FunctionDef) and not n.name.endswith("_f32")
    )
    assert len(examples()) >= count + 3


@pytest.mark.parametrize(("code", "output"), examples())
def test_example_prints_the_page_output(code: str, output: str) -> None:
    """Given an example, when it runs, then its output is the output on the page."""
    assert run(code) == output
