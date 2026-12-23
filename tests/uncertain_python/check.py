"""Checks of the uncertain path of pyrmathframe with a small test class (no network).

Run by tests/uncertain_python.rs with RICEMATH_FRAME_LIB and the python folder on the path.
Prints one line `OK <name>` for each check that passes; any failure raises.
"""

import importlib
import math
import sys
import warnings
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))
pf = importlib.import_module("pyrmathframe")


class U:
    """A number with a std_dev, with a first-order tracked set of sources (so x - x is exact)."""

    def __init__(self, nominal, std_dev, terms=None):
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = terms if terms is not None else {id(self): (self, 1.0)}

    @property
    def sd(self):
        return math.sqrt(sum((c * s.std_dev) ** 2 for s, c in self.terms.values()))

    def _lift(self, other):
        return other if isinstance(other, U) else U(float(other), 0.0, {})

    def _lin(self, other, a, b, value):
        other = self._lift(other)
        merged = {}
        for k, (s, c) in self.terms.items():
            merged[k] = (s, a * c)
        for k, (s, c) in other.terms.items():
            old = merged.get(k, (s, 0.0))[1]
            merged[k] = (s, old + b * c)
        result = U(value, 0.0, merged)
        result.std_dev = result.sd
        return result

    def __add__(self, other):
        return self._lin(other, 1.0, 1.0, self.nominal + self._lift(other).nominal)

    __radd__ = __add__

    def __sub__(self, other):
        return self._lin(other, 1.0, -1.0, self.nominal - self._lift(other).nominal)

    def __rsub__(self, other):
        return self._lift(other).__sub__(self)

    def __mul__(self, other):
        o = self._lift(other)
        if o.terms:
            raise TypeError("only a plain factor")
        return self._lin(U(0.0, 0.0, {}), o.nominal, 0.0, self.nominal * o.nominal)

    __rmul__ = __mul__


def check(name, ok):
    assert ok, name
    print("OK", name)


def main():
    # Plain call: same types and bits; no uncertainty library is imported.
    plain = pf.fef_uniform(2.0, 5.0)
    check("plain_tuple", isinstance(plain, tuple) and not hasattr(plain, "unavailable"))
    check("no_import", "pyrmathuncertain" not in sys.modules)

    w, length = U(2.0, 0.1), U(5.0, 0.0)
    out = pf.fef_uniform(w, length)
    check("value_bits", [float(v.nominal) for v in out] == list(plain))
    # fef_uniform is linear in w: the std_dev of each field is |field / w| * 0.1.
    check("std_dev_linear", all(abs(v.std_dev - abs(p / 2.0) * 0.1) < 1e-12 for v, p in zip(out, plain)))
    check("exact_inputs", pf.fef_uniform(U(2.0, 0.0), 5.0)[0].std_dev == 0.0)

    # x - x: the same uncertain input in two calls; the difference is exact (all terms cancel).
    a, b = pf.fef_uniform(w, 5.0), pf.fef_uniform(w, 5.0)
    check("x_minus_x", all((p - q).std_dev == 0.0 for p, q in zip(a, b)))
    doubled = pf.fef_uniform(w, 5.0)[1] - 0.5 * pf.fef_uniform(w, 5.0)[1]
    check("x_minus_half", abs(doubled.std_dev - 0.5 * abs(plain[1] / 2.0) * 0.1) < 1e-12)

    # Errors name the input.
    try:
        pf.fef_uniform(U(2.0, -1.0), 5.0)
    except pf.BadStdDevError as error:
        check("bad_std_dev_name", error.name == "w")
    else:
        raise AssertionError("no error")
    try:
        pf.fef_uniform(U(-2.0, 0.1), U(-5.0, 0.1))
    except pf.InvalidInputError as error:
        check("plain_error_class", error.name == "l")
    else:
        raise AssertionError("no error")

    # near_limit: l is within 2 std_dev of 0.
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        near = pf.fef_uniform(2.0, U(0.1, 0.06))
    check("near_limit", any(issubclass(c.category, pf.NearLimitWarning) and "'l'" in str(c.message) for c in caught))
    check("near_limit_result", len(near) == 6)
    check("warning_class", issubclass(pf.NearLimitWarning, UserWarning))


main()
