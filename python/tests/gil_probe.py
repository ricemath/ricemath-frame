"""Print the state of the interpreter lock before and after the import of the package.

Run it in a fresh process: `python3 gil_probe.py`. It prints two words, each `True` or `False`.
A Python with a lock gives two equal values. A free-threaded Python gives `False` twice,
because the compiled module says `gil_used = false`.
"""

import importlib
import sys


def lock_state() -> bool:
    """Return True when the interpreter lock is on."""
    return bool(vars(sys)["_is_gil_enabled"]())


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair (before, after) is right for this kind of Python."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = lock_state()
    importlib.import_module("pyrmathframe")
    print(before, lock_state())


if __name__ == "__main__":
    main()
