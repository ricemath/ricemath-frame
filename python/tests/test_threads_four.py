"""Four threads give the same bits as one thread; the module keeps the GIL state."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_records
from test_threads import run

WORKERS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each runs the replay rows, then every result equals the single-thread run."""
    records, _ = read_records()
    serial = [run(record) for record in records]
    assert any(item[0] == "value" for item in serial)
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        results = list(pool.map(lambda _: [run(record) for record in records], range(WORKERS)))
    assert all(got == serial for got in results)


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then the GIL is still off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        return
    code = (
        "import sys\n"
        "assert not sys._is_gil_enabled()\n"
        "import pyrmathframe\n"
        "assert not sys._is_gil_enabled()\n"
    )
    subprocess.run([sys.executable, "-c", code], check=True)
