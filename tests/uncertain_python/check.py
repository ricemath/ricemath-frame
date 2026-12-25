"""Checks of the uncertain path of pyrmathframe with a small test class (no network).

Run by tests/uncertain_python.rs. Prints one line `OK <name>` for each check that passes;
a failed check raises.
"""

from __future__ import annotations

import importlib
import math
import sys
import warnings
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))
pf = importlib.import_module("pyrmathframe")


class U:
    """A number with a std_dev; the sources are tracked to first order, so x - x is exact."""

    def __init__(
        self,
        nominal: float,
        std_dev: float,
        terms: dict[int, tuple[U, float]] | None = None,
    ) -> None:
        """Keep the value, the std_dev and the sources with their coefficients."""
        self.nominal, self.std_dev = nominal, std_dev
        own: dict[int, tuple[U, float]] = {id(self): (self, 1.0)}
        self.terms: dict[int, tuple[U, float]] = terms if terms is not None else own

    def _lin(self, other: object, sign: float, value: float) -> U:
        """Combine the sources of self and of other with the sign of other."""
        o = other if isinstance(other, U) else U(float(other), 0.0, {})  # type: ignore[arg-type]
        merged: dict[int, tuple[U, float]] = self.terms.copy()
        for key, (source, coefficient) in o.terms.items():
            previous = merged.get(key, (source, 0.0))[1]
            merged[key] = (source, previous + sign * coefficient)
        result = U(value, 0.0, merged)
        result.std_dev = math.sqrt(sum((c * s.std_dev) ** 2 for s, c in merged.values()))
        return result

    def __add__(self, other: object) -> U:
        """Add a number or an uncertain number."""
        return self._lin(other, 1.0, self.nominal + getattr(other, "nominal", other))  # type: ignore[operator]

    __radd__ = __add__

    def __sub__(self, other: object) -> U:
        """Subtract a number or an uncertain number."""
        return self._lin(other, -1.0, self.nominal - getattr(other, "nominal", other))  # type: ignore[operator]

    def __mul__(self, factor: float) -> U:
        """Multiply by a plain factor."""
        scaled = U(
            self.nominal * factor,
            0.0,
            {k: (s, c * factor) for k, (s, c) in self.terms.items()},
        )
        scaled.std_dev = math.sqrt(sum((c * s.std_dev) ** 2 for s, c in scaled.terms.values()))
        return scaled

    __rmul__ = __mul__


def check(name: str, *, ok: bool) -> None:
    """Fail when the check does not hold; print its name when it does."""
    if not ok:
        sys.exit(f"FAILED {name}")
    print("OK", name)


def run_plain_checks() -> tuple[float, ...]:
    """Check the plain call; return its result."""
    plain = pf.fef_uniform(2.0, 5.0)
    check("plain_tuple", ok=isinstance(plain, tuple) and not hasattr(plain, "unavailable"))
    check("no_import", ok="pyrmathuncertain" not in sys.modules)
    return plain


def run_value_checks(plain: tuple[float, ...]) -> None:
    """Check the value bits, the std_dev and the x - x cancellation."""
    w = U(2.0, 0.1)
    out = pf.fef_uniform(w, 5.0)
    check("value_bits", ok=[float(v.nominal) for v in out] == list(plain))
    expected = [abs(p / 2.0) * 0.1 for p in plain]
    close = all(abs(v.std_dev - e) < 1e-12 for v, e in zip(out, expected, strict=True))
    check("std_dev_linear", ok=close)
    check("exact_inputs", ok=pf.fef_uniform(U(2.0, 0.0), 5.0)[0].std_dev == 0.0)
    a, b = pf.fef_uniform(w, 5.0), pf.fef_uniform(w, 5.0)
    check("x_minus_x", ok=all((p - q).std_dev == 0.0 for p, q in zip(a, b, strict=True)))
    half = pf.fef_uniform(w, 5.0)[1] - pf.fef_uniform(w, 5.0)[1] * 0.5
    check("x_minus_half", ok=abs(half.std_dev - 0.5 * abs(plain[1] / 2.0) * 0.1) < 1e-12)


def error_of(call: Callable[[], object]) -> Exception | None:
    """Return the exception that the call raises, or None."""
    try:
        call()
    except (ValueError, ArithmeticError) as error:
        return error
    return None


def run_error_checks() -> None:
    """Check that errors name the input and that near_limit warns."""
    bad = error_of(lambda: pf.fef_uniform(U(2.0, -1.0), 5.0))
    named_w = getattr(bad, "name", None) == "w"
    check("bad_std_dev_name", ok=isinstance(bad, pf.BadStdDevError) and named_w)
    low = error_of(lambda: pf.fef_uniform(U(2.0, 0.1), U(-5.0, 0.1)))
    named_l = getattr(low, "name", None) == "l"
    check("plain_error_class", ok=isinstance(low, pf.InvalidInputError) and named_l)
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        near = pf.fef_uniform(2.0, U(0.1, 0.06))
    named = any(
        issubclass(c.category, pf.NearLimitWarning) and "'l'" in str(c.message) for c in caught
    )
    check("near_limit", ok=named)
    check("near_limit_result", ok=len(near) == 6)
    check("warning_class", ok=issubclass(pf.NearLimitWarning, UserWarning))


def flatten(result: object) -> list[object]:
    """Flatten a tuple or a matrix of fields into one list in row order."""
    if result is None or hasattr(result, "std_dev"):
        return [result]
    return [leaf for item in result for leaf in flatten(item)]  # type: ignore[attr-defined]


# Rust-only reference rows: the C forms of these functions come in the next task.
RUST_ONLY = {
    "frame_global_stiffness",
    "truss_global_stiffness",
    "local_load",
    "projected_load",
    "released_fixed_end",
    "section_forces",
    "section_deflection",
}


def run_reference_check() -> None:
    """Compare the std_dev with the derivatives of tests/data/uncertain_reference.tsv."""
    path = Path(__file__).resolve().parents[1] / "data" / "uncertain_reference.tsv"
    compared = 0
    for line in path.read_text().splitlines():
        if line.startswith("#"):
            continue
        name, inputs, out, which, derivative = line.split("\t")
        if name in RUST_ONLY:
            continue
        values = [float(v) for v in inputs.split(",")]
        spread = 1.0e-3 * max(abs(values[int(which)]), 1.0)
        args = [U(v, spread) if i == int(which) else v for i, v in enumerate(values)]
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            field = flatten(getattr(pf, name)(*args))[int(out)]
        if caught or field is None:
            continue
        expected = abs(float(derivative)) * spread
        if abs(field.std_dev - expected) > 1e-9 * max(expected, 1.0):
            sys.exit(f"FAILED reference {line}: {field.std_dev} != {expected}")
        compared += 1
    check("reference_tsv", ok=compared > 100)


run_value_checks(run_plain_checks())
run_error_checks()
run_reference_check()
