# Exact values use integer fractions; cited marks measured values, exact-ok marks limits or tables.
"""Check scoped Rust decimal literals without rounding their decimal values."""

import sys


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for Rust code held in memory."""
    return []


def self_test() -> None:
    """Reject rounded decimal text with its source location."""
    actual = check_text("\n0.3333333333333333", "case.rs")
    expected = ["case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]
    assert actual == expected, (actual, expected)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
