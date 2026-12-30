"""The documents that the PyPI page of pyrmathframe links to."""

from __future__ import annotations

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-frame/blob/main/"


def read(path: str) -> str:
    """Return the text of one file of the repository."""
    return (ROOT / path).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", NAMES)
def test_document_title_links_and_words(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no internal words."""
    text = read(f"docs/{name}")
    assert text.startswith("# ")
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if not target.startswith(("https://", "#")):
            assert (ROOT / "docs" / target.split("#")[0]).is_file(), target
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "not published"):
        # Case matters: the class name `UnknownError` holds the letters of "owner".
        assert word not in text, word


def test_project_urls_and_readme_links() -> None:
    """Given the head, when pyproject and the readme are read, then they link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    assert urls["Install"] == BASE + "docs/python-install.md"
    assert urls["Wheels"] == BASE + "docs/python-wheels.md"
    assert urls["Python notes"] == BASE + "docs/python-notes.md"
    assert urls["Changelog"] == BASE + "CHANGELOG.md"
    assert all(url.startswith("https://") for url in urls.values())
    readme = read("python/README.md")
    for name in NAMES:
        assert f"]({BASE}docs/{name})" in readme, name


def test_install_guide_has_the_required_commands() -> None:
    """Given the install guide, when read, then it has the install and build instructions."""
    text = read("docs/python-install.md")
    for part in (
        "pip install pyrmathframe",
        "Python 3.11 or later",
        "On Linux and macOS",
        "On Windows",
        "maturin build --release --locked",
        "RICEMATH_FRAME_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathframe",
    ):
        assert part in text, part


def test_wheel_table_matches_the_workflow() -> None:
    """Given the workflow matrix, when the table is read, then each platform has a row."""
    workflow = read(".github/workflows/wheels.yml")
    names = set(re.findall(r"\{ name: (\S+),", workflow))
    table = read("docs/python-wheels.md")
    rows = re.findall(r"^\|.*\| `([^`]+)` \| `cp311-abi3` \|$", table, re.MULTILINE)
    assert rows
    for tag in rows:
        if tag.startswith("manylinux"):
            name = "linux-" + ("x86_64" if tag.endswith("x86_64") else "aarch64")
        elif tag.startswith("musllinux"):
            name = "musllinux-" + ("x86_64" if tag.endswith("x86_64") else "aarch64")
        elif tag.startswith("macosx"):
            name = "macos-" + ("x86_64" if tag.endswith("x86_64") else "arm64")
        else:
            name = "windows-x64"
        assert name in names, (tag, name)


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str) -> None:
    """Given each python block, when it runs on its own, then it ends without an error."""
    text = read(f"docs/{name}")
    found = re.findall(r"^```python\n(.*?)^```$", text, re.MULTILINE | re.DOTALL)
    assert found
    for code in found:
        if code.splitlines()[0] == "# not run":
            continue
        # The block goes to a new interpreter on stdin, with the environment of this run.
        done = subprocess.run(
            [sys.executable, "-"],
            input=code,
            capture_output=True,
            text=True,
            timeout=30,
            check=False,
        )
        assert done.returncode == 0, f"{code}\n{done.stderr}"
