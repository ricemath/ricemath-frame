"""The example output equals the block of docs/python.md and the C example block."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import ricemath_frame as frame

ROOT = Path(__file__).resolve().parents[2]


def block(document: str, marker: str) -> str:
    """Return the text block that follows the marker comment."""
    tail = document.split(f"<!-- expected output of {marker} -->", 1)[1]
    return tail.split("```text\n", 1)[1].split("```", 1)[0]


def test_example_output_matches_documents() -> None:
    """Given the example, when run, then its output equals both blocks."""
    done = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    python_block = block((ROOT / "docs/python.md").read_text(), "python/examples/example.py")
    c_block = block((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    assert python_block.strip()
    assert done.stdout == python_block
    assert python_block == c_block


def test_api_table_names_every_export() -> None:
    """Given the API table, when read, then every name of __all__ appears in it."""
    document = (ROOT / "docs/python.md").read_text()
    table = [line for line in document.splitlines() if line.startswith("|")]
    text = "\n".join(table)
    exports: list[str] = list(vars(frame)["__all__"])
    missing = [name for name in exports if f"`{name}`" not in text]
    assert not missing, missing
