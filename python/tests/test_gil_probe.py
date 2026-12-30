"""The import of the package does not turn the interpreter lock on again."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

ROOT = Path(__file__).resolve().parents[2]
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_probe_in_fresh_process() -> None:
    """Given a fresh process, when the probe runs, then the two values are right for this Python."""
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    pair = tuple(word == "True" for word in done.stdout.split())
    assert len(pair) == len(("before", "after"))
    assert compare((pair[0], pair[1]), free_threaded=FREE)


def test_compare_accepts_equal_pair_with_lock() -> None:
    """A Python with a lock must give the same value twice."""
    assert compare((True, True), free_threaded=False)
    assert compare((False, False), free_threaded=False)


def test_compare_rejects_wrong_pair() -> None:
    """A lock that turns on during the import is a fault."""
    assert not compare((False, True), free_threaded=False)
    assert not compare((False, True), free_threaded=True)
    assert not compare((True, True), free_threaded=True)
