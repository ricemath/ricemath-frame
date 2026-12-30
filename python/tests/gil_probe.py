"""Print the state of the interpreter lock before and after the import of the package.

Run it in a fresh process: `python3 gil_probe.py`. It prints two words, `before` and `after`,
each `True` or `False`. A Python with a lock gives two equal values. A free-threaded Python
gives `False` twice, because the compiled module says `gil_used = false`.
"""

import sys


def lock_state() -> bool:
    """Return True when the interpreter lock is on."""
    return sys._is_gil_enabled()  # noqa: SLF001


def compare(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the pair of values is right for this kind of Python."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = lock_state()
    import pyrmathframe  # noqa: F401, PLC0415

    print(before, lock_state())


if __name__ == "__main__":
    main()
