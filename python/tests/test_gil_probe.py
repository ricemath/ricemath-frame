"""The import of the package does not turn the interpreter lock on again."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).resolve().parent / "gil_probe.py"
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_probe_in_fresh_process() -> None:
    """The two values of a fresh process are right for this Python."""
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=60
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert compare(before, after, FREE)


def test_compare_accepts_equal_pair_with_lock() -> None:
    """A Python with a lock must give the same value twice."""
    assert compare(True, True, False)
    assert compare(False, False, False)


def test_compare_rejects_wrong_pair() -> None:
    """A lock that turns on during the import is a fault."""
    assert not compare(False, True, False)
    assert not compare(False, True, True)
    assert not compare(True, True, True)
