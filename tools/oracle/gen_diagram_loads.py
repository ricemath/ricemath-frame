"""Write tests/data/diagram_loads.tsv and diagram_loads_f32.tsv of ricemath-frame.

Run from the repository root:
nice -n 10 <oracle python> -I tools/oracle/gen_diagram_loads.py --date YYYY-MM-DD.
Route O is mpmath at 60 digits of the closed form, route S is mpmath.quad at 100 digits of the
load integrals (the point load: the closed form at 100 digits), route X is scipy quad (the point
load: a plain float64 evaluation). The tolerance factor k comes from a float mirror of the method
of src/diagram.rs. The module shares no code with the crate.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import sys
from typing import TYPE_CHECKING

import mpmath
import numpy as np
import scipy
from scipy import integrate

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
TYPES = {"": (np.float64, 2.0**-52), "_f32": (np.float32, 2.0**-23)}
K_MIN = 16
LENGTH = 4.0
Q = [2.0, 4.0, 3.0, 1.0, -2.0, 0.5]
NAME = "tools/oracle/gen_diagram_loads.py 1.0"
Mpf = mpmath.mpf


def pow2_k(units: float) -> int:
    """Return the smallest power of two at least 4 times the error, at least 16."""
    k = K_MIN
    while k < 4 * units:
        k *= 2
    return k


def point_terms(args: list[Mpf]) -> tuple[Mpf, Mpf, Mpf, Mpf]:
    """Return R, Mw and the scales of V and M of a point load (args: q, p, a, l, x)."""
    p, a, x = args[6], args[7], args[9]
    if x > a:
        return p, p * (x - a), abs(p), abs(p * (x - a))
    return Mpf(0), Mpf(0), Mpf(0), Mpf(0)


def linear_parts(args: list[Mpf]) -> tuple[Mpf, Mpf, Mpf, Mpf]:
    """Return t, wx, w1 and the width of the load of a linear load (args: q, w1, w2, a, b, l, x)."""
    w1, w2, a, b, x = args[6], args[7], args[8], args[9], args[11]
    t = Mpf(0) if x <= a else min(x, b) - a
    return t, w1 + (w2 - w1) * t / (b - a), w1, a


def linear_terms(args: list[Mpf]) -> tuple[Mpf, Mpf, Mpf, Mpf]:
    """Return R, Mw and the scales of V and M of a linear load."""
    t, wx, w1, a = linear_parts(args)
    x = args[11]
    r = t * (w1 + wx) / 2
    mw = t * t * (2 * w1 + wx) / 6 + (x - a - t) * r
    sr = t * (abs(w1) + abs(wx)) / 2
    smw = t * t * (2 * abs(w1) + abs(wx)) / 6 + abs(x - a - t) * sr
    return r, mw, sr, smw


def oracle(terms: Callable, args: list[Mpf], entry: int) -> tuple[Mpf, Mpf]:
    """Return the value and its scale of the entry (route O)."""
    r, mw, sr, smw = terms(args)
    x = args[-1]
    q = args[:6]
    values = [-q[0], q[1] + r, x * q[1] - q[2] + mw]
    scales = [abs(q[0]), abs(q[1]) + sr, abs(x * q[1]) + abs(q[2]) + smw]
    return values[entry], scales[entry]


def route_s_linear(args: list[Mpf], entry: int) -> Mpf:
    """Return the entry from the integrals of the load, with mpmath.quad (route S)."""
    w1, w2, a, b, x = args[6], args[7], args[8], args[9], args[11]
    q = args[:6]
    end = min(x, b)

    def load(s: Mpf) -> Mpf:
        return w1 + (w2 - w1) * (s - a) / (b - a)

    r = mpmath.quad(load, [a, end]) if x > a else Mpf(0)
    mw = mpmath.quad(lambda s: load(s) * (x - s), [a, end]) if x > a else Mpf(0)
    return [-q[0], q[1] + r, x * q[1] - q[2] + mw][entry]


def mirror_point(f: type, v: list[float]) -> list[float]:
    """Evaluate the method of section_forces_point in the type f."""
    q = [f(c) for c in v[:6]]
    p, a, x = f(v[6]), f(v[7]), f(v[9])
    r, mw = (p, p * (x - a)) if x > a else (f(0), f(0))
    return [-q[0], q[1] + r, x * q[1] - q[2] + mw]


def mirror_linear(f: type, v: list[float]) -> list[float]:
    """Evaluate the method of section_forces_linear in the type f."""
    q = [f(c) for c in v[:6]]
    w1, w2, a, b, x = (f(c) for c in (v[6], v[7], v[8], v[9], v[11]))
    t = f(0) if x <= a else (x - a if x < b else b - a)
    wx = w1 + (w2 - w1) * t / (b - a)
    r = t * (w1 + wx) / f(2)
    mw = t * t * (f(2) * w1 + wx) / f(6) + (x - a - t) * r
    return [-q[0], q[1] + r, x * q[1] - q[2] + mw]


def x_point(v: list[float], entry: int) -> float:
    """Return route X of a point load: a plain float64 evaluation."""
    p, a, x = v[6], v[7], v[9]
    r, mw = (p, p * (x - a)) if x > a else (0.0, 0.0)
    return [-v[0], v[1] + r, x * v[1] - v[2] + mw][entry]


def x_linear(v: list[float], entry: int) -> float:
    """Return route X of a linear load: scipy quad of the load."""
    w1, w2, a, b, x = v[6], v[7], v[8], v[9], v[11]
    end = min(x, b)

    def load(s: float) -> float:
        return w1 + (w2 - w1) * (s - a) / (b - a)

    r = integrate.quad(load, a, end)[0] if x > a else 0.0
    mw = integrate.quad(lambda s: load(s) * (x - s), a, end)[0] if x > a else 0.0
    return [-v[0], v[1] + r, x * v[1] - v[2] + mw][entry]


def cases(f: type) -> tuple[list[list[float]], list[list[float]]]:
    """Return the value cases of both functions, each as q then the arguments, in the type f."""
    point, linear = [], []
    for a in (0.3, 2.0):
        af = float(f(a))
        stations = [0.0, af, float(f(af) + f(2.0**-20)), 3.0, 4.0]
        point += [[*Q, 3.0, af, LENGTH, x] for x in stations]
    for w1, w2 in ((1.0, 1.0), (-2.0, 5.0)):
        linear += [[*Q, w1, w2, 0.5, 3.0, LENGTH, x] for x in (0.2, 1.0, 3.0, 4.0)]
    return point, linear


def error_cases() -> list[tuple[str, list[float], str]]:
    """Return the error rows: function, q then arguments, error."""
    nan, inf = math.nan, math.inf
    good = [3.0, 0.3, LENGTH, 1.0]
    lin = [1.0, 2.0, 0.5, 3.0, LENGTH, 1.0]
    bad_q = [nan, *Q[1:]]
    return [
        ("section_forces_point", [*bad_q, *good], "InvalidInput:q"),
        ("section_forces_point", [*Q, inf, 0.3, LENGTH, 1.0], "InvalidInput:p"),
        ("section_forces_point", [*Q, 3.0, -1.0, LENGTH, 1.0], "InvalidInput:a"),
        ("section_forces_point", [*Q, 3.0, 0.0, 0.0, 0.0], "InvalidInput:l"),
        ("section_forces_point", [*Q, 3.0, 0.3, LENGTH, 5.0], "InvalidInput:x"),
        ("section_forces_linear", [*Q, nan, *lin[1:]], "InvalidInput:w1"),
        ("section_forces_linear", [*Q, 1.0, 2.0, 0.5, 0.5, LENGTH, 1.0], "InvalidInput:b"),
        ("section_forces_linear", [*Q, 1.0, 2.0, 0.5, 3.0, LENGTH, -1.0], "InvalidInput:x"),
    ]


def check_agree(o: Mpf, s: Mpf, scale: Mpf, what: str) -> None:
    """Stop when routes O and S differ by more than 1e-45 of the scale."""
    if abs(o - s) > Mpf(10) ** -45 * scale + Mpf(10) ** -90:
        msg = f"routes O and S differ: {what}: {o} {s}"
        raise SystemExit(msg)


def build(suffix: str, date: str) -> str:
    """Return the text of one data file."""
    f, eps = TYPES[suffix]
    tiny = float(np.finfo(f).tiny)
    tname = "float64" if suffix == "" else "float32"
    head = [
        (
            f"# generator: {NAME}; date {date}; python {sys.version.split()[0]}; "
            f"mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            f"# type: {tname}; args: the entry (0 N, 1 V, 2 M), then q[0..6] and the arguments of "
            "the function in signature order, as exact values of the type"
        ),
        (
            "# route O: mpmath at 60 digits of the closed form, rounded to f64; route S: "
            "mpmath.quad at 100 digits of the load integrals agrees within 1e-45 * scale (the "
            "point load: the closed form at 100 digits); route X: scipy quad in float64 (the "
            "point load: a plain float64 evaluation), kept where it is within 1e-9 * scale of o"
        ),
        (
            "# bound: |y - o| <= k * (eps * scale + tiny); scale = the sum of |terms| of the "
            "defining form; k = the least power of 2 at least 4 times the largest error of a "
            "float mirror of the method over the rows of one function, at least 16"
        ),
        "# error: InvalidInput:<argument name>",
        "function\targs\terror\to\tscale\tk\tx",
    ]
    rows = []
    point, linear = cases(f)
    for function, group, terms, mirror, xroute in (
        ("section_forces_point", point, point_terms, mirror_point, x_point),
        ("section_forces_linear", linear, linear_terms, mirror_linear, x_linear),
    ):
        rows += function_rows(f, (function, group, terms, mirror, xroute), eps, tiny)
    for function, args, error in error_cases():
        exact = [float(f(a)) for a in args]
        text = ",".join(repr(a) for a in [0.0, *exact])
        rows.append(f"{function}\t{text}\t{error}\t-\t-\t-\t-")
    return "\n".join([*head, *rows]) + "\n"


def function_rows(f: type, spec: tuple, eps: float, tiny: float) -> list[str]:
    """Return the value rows of one function."""
    function, group, terms, mirror, xroute = spec
    pending = []
    worst = 0.0
    for raw in group:
        v = [float(f(c)) for c in raw]
        for entry in range(3):
            mpmath.mp.dps = 60
            o, scale = oracle(terms, [Mpf(c) for c in v], entry)
            mpmath.mp.dps = 100
            if function == "section_forces_linear":
                s = route_s_linear([Mpf(c) for c in v], entry)
            else:
                s, _ = oracle(terms, [Mpf(c) for c in v], entry)
            check_agree(o, s, scale, f"{function} {v} {entry}")
            of, sf = float(o), float(scale)
            got = float(mirror(f, v)[entry])
            worst = max(worst, abs(got - of) / (eps * sf + tiny))
            xv = xroute(v, entry)
            keep = abs(xv - of) <= 1e-9 * sf
            pending.append((entry, v, of, sf, xv if keep else None))
    k = pow2_k(worst)
    lines = []
    for entry, v, of, sf, xv in pending:
        text = ",".join(repr(a) for a in [float(entry), *v])
        xs = repr(xv) if xv is not None else "-"
        lines.append(f"{function}\t{text}\t-\t{of!r}\t{sf!r}\t{k}\t{xs}")
    return lines


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    for suffix in TYPES:
        (out / f"diagram_loads{suffix}.tsv").write_text(build(suffix, date), encoding="utf-8")


if __name__ == "__main__":
    main()
