"""Write tests/fixtures/values.tsv, values_f32.tsv and MANIFEST of ricemath-frame.

Run from the repository root: nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date D.
Route O and route S come from formulas.py; the generator stops when they differ by more than
1e-45 of the scale. The tolerance factor k of each row comes from the float mirror (mirror.py).
Route X is a plain float64 evaluation with numpy and scipy (independent packages), kept where it
is within 1e-9 of the scale of the oracle.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import sys
from typing import TYPE_CHECKING

import mpmath
import numpy as np
import scipy
from scipy import integrate

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo
import mirror as mi

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
TYPES = {"f64": (np.float64, 2.0**-52), "f32": (np.float32, 2.0**-23)}
K_MIN = 16
K_MAX_F32 = 2**20


class Fixture:
    """The rows of one fixture file."""

    def __init__(self, tname: str) -> None:
        """Start an empty file of the type tname."""
        self.tname = tname
        self.f, self.eps = TYPES[tname]
        self.rows: list[str] = []
        self.k_by_function: dict[str, int] = {}
        self.plain_rejects: dict[str, int] = {}
        self.dropped: list[str] = []

    def exact(self, v: float) -> float:
        """Return the value nearest to v in the type (as a Python float)."""
        return float(self.f(v))

    def args(self, values: Iterable[float]) -> list[float]:
        """Round every argument to the type."""
        return [self.exact(v) for v in values]

    def add(self, function: str, args: list[float], **kw: object) -> None:
        """Append one row: error, or value with o, scale, k, x, mono, group."""
        text = ",".join(repr(a) for a in args) if args else "-"
        if kw.get("error"):
            self.rows.append(f"{function}\t{text}\t{kw['error']}\t-\t-\t-\t-\t-\t-")
            return
        o, scale, k = kw["o"], kw["scale"], kw["k"]
        x = kw.get("x")
        xs = repr(x) if x is not None else "-"
        mono, group = kw.get("mono", "-"), kw.get("group", "-")
        self.rows.append(f"{function}\t{text}\t-\t{o!r}\t{scale!r}\t{k}\t{xs}\t{mono}\t{group}")
        self.k_by_function[function] = max(self.k_by_function.get(function, 0), int(k))


def pow2_k(err_units: float) -> int:
    """Return the smallest power of two at least 4 times the error (in eps * scale), at least 16."""
    k = K_MIN
    while k < 4 * err_units:
        k *= 2
    return k


def to_float(v: mpmath.mpf) -> float:
    """Round an mpf to the nearest float64."""
    return float(v)


def finite_in(fx: Fixture, v: mpmath.mpf) -> bool:
    """Return true when |v| is not larger than the largest finite value of the type."""
    return abs(v) <= mpmath.mpf(float(np.finfo(fx.f).max))


def agree(o: list, s: list, scale: list, what: str) -> None:
    """Stop when routes O and S differ by more than 1e-45 of the scale (and a floor at 0)."""
    big = max([abs(c) for c in scale] + [mpmath.mpf(10) ** -300])
    for a, b, c in zip(o, s, scale, strict=True):
        if abs(a - b) > mpmath.mpf(10) ** -45 * c + mpmath.mpf(10) ** -80 * big + 1e-90:
            msg = f"routes O and S differ: {what}: {a} {b}"
            raise SystemExit(msg)


def error_units(fx: Fixture, got: object, o: float, scale: float) -> float:
    """|got - o| in units of eps * scale (+ the smallest normal value)."""
    tiny = float(np.finfo(fx.f).tiny)
    g = float(got)
    if not math.isfinite(g):
        return math.inf
    return abs(g - o) / (fx.eps * scale + tiny)


# ---------------------------------------------------------------- vector functions


def vector_case(
    fx: Fixture,
    function: str,
    raw: list[float],
    calls: tuple[Callable, Callable, Callable, Callable | None],
    **kw: object,
) -> None:
    """Rows of one call of a function with a vector or matrix result (one row per entry).

    calls = (oracle, route S, mirror, route X); each takes the rounded arguments. The oracle
    returns (values, scales) as flat lists. kw: plain (a mirror of a plain form that the row
    counts as rejected when it misses the bound), mono and group (route P), only (entries).
    """
    oracle, route_s, mirror_fn, route_x = calls
    a = fx.args(raw)
    try:
        o, sc = oracle(*a)
    except fo.InvalidError as err:
        fx.add(function, [0.0, *a], error=f"InvalidInput:{err.name}")
        return
    o, sc = flat(o), flat(sc)
    if not all(finite_in(fx, v) for v in o):
        mv = flat(mirror_fn(fx.f, *a))
        if all(math.isfinite(float(v)) for v in mv):
            msg = f"{function} {a}: the oracle overflows the type, the mirror does not"
            raise SystemExit(msg)
        fx.add(function, [0.0, *a], error="NoValue")
        return
    agree(o, flat(route_s(*a)), sc, f"{function} {a}")
    with np.errstate(all="ignore"):
        mv = flat(mirror_fn(fx.f, *a))
        pv = flat(kw["plain"](fx.f, *a)) if kw.get("plain") else None
    xv = flat(route_x(*a)) if route_x else None
    of = [to_float(v) for v in o]
    sf = [to_float(v) for v in sc]
    for idx in range(len(of)):
        if not math.isfinite(float(mv[idx])):
            msg = f"{function} {a}: the mirror is not finite at entry {idx}"
            raise SystemExit(msg)
    errs = [error_units(fx, mv[i], of[i], sf[i]) for i in range(len(of))]
    k = pow2_k(max(errs))
    only = kw.get("only") or range(len(of))
    for idx in only:
        x = None
        if xv is not None and abs(xv[idx] - of[idx]) <= 1e-9 * sf[idx]:
            x = float(xv[idx])
        if pv is not None and error_units(fx, pv[idx], of[idx], sf[idx]) > k:
            fx.plain_rejects[function] = fx.plain_rejects.get(function, 0) + 1
        mono = kw.get("mono", {}).get(idx, "-") if isinstance(kw.get("mono"), dict) else "-"
        group = f"{kw.get('group', '-')}.{idx}" if mono != "-" else "-"
        fx.add(function, [float(idx), *a], o=of[idx], scale=sf[idx], k=k, x=x, mono=mono,
               group=group)


def flat(m: object) -> list:
    """Flatten a list of lists (or an mpmath matrix row list) to a list."""
    out = []
    for v in m:
        if isinstance(v, list | tuple):
            out.extend(v)
        else:
            out.append(v)
    return out


# ---------------------------------------------------------------- route X (numpy, scipy)


def x_rotation(start: tuple, end: tuple) -> tuple:
    """(c, s, l) by numpy arctan2."""
    dx, dy = end[0] - start[0], end[1] - start[1]
    ang = np.arctan2(dy, dx)
    return np.cos(ang), np.sin(ang), float(np.hypot(dx, dy))


def x_local(e: float, a: float, i: float, length: float) -> np.ndarray:
    """Return the local stiffness in float64."""
    return np.array(mi.local(np.float64, e, a, i, length), dtype=float)


def x_frame_global(e: float, a: float, i: float, start: tuple, end: tuple) -> np.ndarray:
    """T^T k T by numpy."""
    c, s, length = x_rotation(start, end)
    t = np.zeros((6, 6))
    for b in (0, 3):
        t[b : b + 3, b : b + 3] = [[c, s, 0], [-s, c, 0], [0, 0, 1]]
    return (t.T @ x_local(e, a, i, length) @ t).tolist()


def x_truss_global(e: float, a: float, start: tuple, end: tuple) -> list:
    """T^T k T of the bar by numpy."""
    c, s, length = x_rotation(start, end)
    t = np.array([[c, s, 0, 0], [0, 0, c, s]])
    p = e * a / length
    return (t.T @ np.array([[p, -p], [-p, p]]) @ t).tolist()


HERM = [np.polynomial.Polynomial(c) for c in fo.HERMITE]


def x_fef_linear(w1: float, w2: float, a: float, b: float, length: float) -> list:
    """scipy.integrate.quad of load times the shape functions."""
    out = []
    for idx, nh in enumerate(HERM):
        scale = length if idx in (1, 3) else 1.0

        def g(x: float, nh: np.polynomial.Polynomial = nh) -> float:
            load = w1 + (w2 - w1) * (x - a) / (b - a)
            return load * nh(x / length)

        out.append(scale * integrate.quad(g, a, b, epsabs=0, epsrel=1e-13)[0])
    return [0.0, -out[0], -out[1], 0.0, -out[2], -out[3]]


def x_fef_point(p: float, a: float, length: float) -> list:
    """Numpy expanded polynomials."""
    xi = a / length
    n = [HERM[0](xi), length * HERM[1](xi), HERM[2](xi), length * HERM[3](xi)]
    return [0.0, -p * n[0], -p * n[1], 0.0, -p * n[2], -p * n[3]]


def x_fef_couple(m: float, a: float, length: float) -> list:
    """Numpy derivatives of the expanded polynomials."""
    xi = a / length
    d = [HERM[0].deriv()(xi) / length, HERM[1].deriv()(xi), HERM[2].deriv()(xi) / length,
         HERM[3].deriv()(xi)]
    return [0.0, -m * d[0], -m * d[1], 0.0, -m * d[2], -m * d[3]]


def x_thermal(*args: float) -> list:
    """-k d_free in numpy; args are e, a, i, alpha, dt, grad, depth."""
    e, a, i, alpha, dt, grad, depth = args
    k = x_local(e, a, i, 1.0)
    kappa = -alpha * grad / depth
    d = np.array([0, 0, 0, alpha * dt, kappa / 2, kappa])
    return (-(k @ d)).tolist()


def x_local_load(qx: float, qy: float, start: tuple, end: tuple) -> list:
    """Rotation by numpy."""
    c, s, _ = x_rotation(start, end)
    return [c * qx + s * qy, -s * qx + c * qy]


def x_projected(qy: float, start: tuple, end: tuple) -> list:
    """Total load over the member length."""
    c, s, length = x_rotation(start, end)
    per = qy * abs(end[0] - start[0]) / length
    return [s * per, c * per]


def x_section(*args: float) -> list:
    """Scipy quad of the differential equations."""
    q, w, n, _, x = args[:6], args[6], args[7], args[8], args[9]
    mm = -q[2] + integrate.quad(lambda s: q[1] + w * s, 0, x, epsabs=0, epsrel=1e-13)[0]
    return [-(q[0] + n * x), q[1] + w * x, mm]


def x_deflection(*args: float) -> list:
    """Numpy expanded polynomials."""
    d, e, i, w, length, x = args[:6], args[6], args[7], args[8], args[9], args[10]
    xi = x / length
    v = (HERM[0](xi) * d[1] + length * HERM[1](xi) * d[2] + HERM[2](xi) * d[4]
         + length * HERM[3](xi) * d[5] + w * x * x * (length - x) ** 2 / (24 * e * i))
    return [d[0] + (d[3] - d[0]) * xi, v]


def x_released(e: float, a: float, i: float, length: float, code: float) -> list:
    """Numpy condensation by a matrix solve."""
    k = x_local(e, a, i, length)
    rel = list(fo.RELEASE_INDEX[int(code)])
    if not rel:
        return k.tolist()
    keep = [j for j in range(6) if j not in rel]
    out = np.zeros((6, 6))
    kc = k[np.ix_(keep, keep)] - k[np.ix_(keep, rel)] @ np.linalg.solve(
        k[np.ix_(rel, rel)], k[np.ix_(rel, keep)])
    out[np.ix_(keep, keep)] = kc
    return out.tolist()


def x_released_fef(length: float, *rest: float) -> list:
    """Numpy condensation of the fixed-end forces."""
    fef, code = np.array(rest[1:]), int(rest[0])
    k = x_local(1.0, 1.0, 1.0, length)
    rel = list(fo.RELEASE_INDEX[code])
    if not rel:
        return fef.tolist()
    keep = [j for j in range(6) if j not in rel]
    out = np.zeros(6)
    out[keep] = fef[keep] - k[np.ix_(keep, rel)] @ np.linalg.solve(k[np.ix_(rel, rel)], fef[rel])
    return out.tolist()


# ---------------------------------------------------------------- grids of the scalar parts

E, A, IZ = 2.0e8, 0.004, 8.0e-5  # test numbers in kN and m (a steel section)


def element_rows(fx: Fixture) -> None:
    """frame_local_stiffness, frame_global_stiffness, truss_global_stiffness."""
    local_cases = [
        (E, A, IZ, 4.0), (E, A, IZ, 0.5), (210e9, 5e-3, 2e-5, 7.25), (1.0, 1.0, 1.0, 1.0),
        (3.0e4, 0.09, 6.75e-4, 3.0), (E, A, IZ, 1e-3), (2e11, 1.0, 1.0, 1e13),
        (2e11, 1.0, 1.0, 3e12), (1e30, 1e10, 1e10, 1e-10), (1e-20, 1e-10, 1e-12, 1e10),
        (0.0, A, IZ, 4.0), (E, -A, IZ, 4.0), (E, A, math.nan, 4.0), (E, A, IZ, 0.0),
        (E, A, IZ, math.inf), (1e300, 1.0, 1.0, 1e-10),
    ]
    for c in local_cases:
        vector_case(fx, "frame_local_stiffness", list(c),
                    (wrap_matrix(fo.frame_local_stiffness), fo.frame_local_stiffness_s,
                     mi.local, x_local_list), plain=mi.plain_local)
    global_cases = [
        (E, A, IZ, (0, 0), (4, 0)), (E, A, IZ, (0, 0), (0, 3)), (E, A, IZ, (0, 0), (3, 4)),
        (E, A, IZ, (1, 2), (-2, 6)), (E, A, IZ, (6, 4), (0, 0)), (E, A, IZ, (0, 0), (5, 1e-7)),
        (E, A, IZ, (1e6, 2e6), (1e6 + 3, 2e6 + 4)), (E, 1e-2, 1e-2 / 12 * 1e-2 ** 2 * 1e4, (0, 0),
                                                       (1.0, 1.0)),
        (E, 0.1, 0.1 / 12 * 1.5 ** 2, (0, 0), (2.0, 1.5)), (2e11, 1.0, 1.0, (0, 0), (8e12, 6e12)),
        (E, A, IZ, (0, 0), (3e20, 4e20)), (E, A, IZ, (0, 0), (3e-25, 4e-25)),
        (E, A, IZ, (2, 2), (2, 2)), (E, A, IZ, (0, math.inf), (1, 1)), (-E, A, IZ, (0, 0), (1, 1)),
        (1e300, 1e10, 1.0, (0, 0), (1e-10, 0)),
    ]
    for e, a, i, st, en in global_cases:
        vector_case(fx, "frame_global_stiffness", [e, a, i, *st, *en],
                    (wrap_matrix(lambda e, a, i, x1, y1, x2, y2: fo.frame_global_stiffness(
                        e, a, i, (x1, y1), (x2, y2))),
                     lambda e, a, i, x1, y1, x2, y2: fo.frame_global_stiffness_s(
                         e, a, i, (x1, y1), (x2, y2)),
                     lambda f, e, a, i, x1, y1, x2, y2: mi.frame_global(
                         f, (e, a, i), (x1, y1), (x2, y2)),
                     lambda e, a, i, x1, y1, x2, y2: x_frame_global(e, a, i, (x1, y1), (x2, y2))),
                    plain=lambda f, e, a, i, x1, y1, x2, y2: plain_global(
                        f, (e, a, i), (x1, y1), (x2, y2)))
    truss_cases = [
        (E, A, (0, 0), (4, 0)), (E, A, (0, 0), (0, -3)), (E, A, (0, 0), (3, 4)),
        (E, A, (-1, 7), (2.5, 0.5)), (E, A, (1e6, 2e6), (1e6 + 3, 2e6 + 4)),
        (E, A, (0, 0), (3e20, 4e20)), (E, A, (0, 0), (3e-25, 4e-25)), (70e9, 1.5e-3, (0, 0),
                                                                     (1.0, 1e-8)),
        (E, A, (1, 1), (1, 1)), (E, 0.0, (0, 0), (1, 0)), (E, A, (math.nan, 0), (1, 0)),
        (1e300, 1e10, (0, 0), (1e-10, 0)),
    ]
    for e, a, st, en in truss_cases:
        vector_case(fx, "truss_global_stiffness", [e, a, *st, *en],
                    (wrap_matrix(lambda e, a, x1, y1, x2, y2: fo.truss_global_stiffness(
                        e, a, (x1, y1), (x2, y2))),
                     lambda e, a, x1, y1, x2, y2: fo.truss_global_stiffness_s(
                         e, a, (x1, y1), (x2, y2)),
                     lambda f, e, a, x1, y1, x2, y2: mi.truss_global(f, e, a, (x1, y1), (x2, y2)),
                     lambda e, a, x1, y1, x2, y2: x_truss_global(e, a, (x1, y1), (x2, y2))),
                    plain=lambda f, e, a, x1, y1, x2, y2: plain_truss(f, e, a, (x1, y1), (x2, y2)))


def wrap_matrix(fn: Callable) -> Callable:
    """Pass an oracle through (the vector_case flattens the matrices)."""
    return fn


def x_local_list(e: float, a: float, i: float, length: float) -> list:
    """Route X of the local stiffness: the cantilever flexibility inverted by numpy."""
    f = np.array([[length / (e * a), 0, 0], [0, length**3 / (3 * e * i), length**2 / (2 * e * i)],
                  [0, length**2 / (2 * e * i), length / (e * i)]])
    kee = np.linalg.inv(f)
    h = np.array([[-1, 0, 0], [0, -1, 0], [0, -length, -1]])
    out = np.zeros((6, 6))
    out[:3, :3] = h @ kee @ h.T
    out[:3, 3:] = h @ kee
    out[3:, :3] = (h @ kee).T
    out[3:, 3:] = kee
    return out.tolist()


def plain_global(f: type, props: tuple, start: tuple, end: tuple) -> list:
    """Return the global stiffness with the plain length sqrt(dx^2 + dy^2); props is (e, a, i)."""
    e, a, i = props
    length = mi.plain_length(f, start, end)
    dx, dy = f(end[0]) - f(start[0]), f(end[1]) - f(start[1])
    c, s = dx / length, dy / length
    p, q, g, h, h2 = mi.parts(f, e, a, i, length)
    xx, xy, yy = c * c * p + s * s * q, c * s * (p - q), s * s * p + c * c * q
    return [[xx, xy, -s * g, -xx, -xy, -s * g], [xy, yy, c * g, -xy, -yy, c * g],
            [-s * g, c * g, h, s * g, -c * g, h2], [-xx, -xy, s * g, xx, xy, s * g],
            [-xy, -yy, -c * g, xy, yy, -c * g], [-s * g, c * g, h2, s * g, -c * g, h]]


def plain_truss(f: type, e: float, a: float, start: tuple, end: tuple) -> list:
    """Return the bar stiffness with the plain length."""
    length = mi.plain_length(f, start, end)
    dx, dy = f(end[0]) - f(start[0]), f(end[1]) - f(start[1])
    c, s = dx / length, dy / length
    p = f(e) * (f(a) / length)
    xx, xy, yy = p * (c * c), p * (c * s), p * (s * s)
    return [[xx, xy, -xx, -xy], [xy, yy, -xy, -yy], [-xx, -xy, xx, xy], [-xy, -yy, xy, yy]]


def release_rows(fx: Fixture) -> None:
    """released_local_stiffness and released_fixed_end."""
    for code in (0, 1, 2, 3):
        for e, a, i, length in ((E, A, IZ, 4.0), (3.0e4, 0.09, 6.75e-4, 6.5),
                                (1.0, 1.0, 1.0, 1.0), (2e11, 1.0, 1.0, 1e13)):
            vector_case(fx, "released_local_stiffness", [e, a, i, length, float(code)],
                        (fo.released_local_stiffness, fo.released_local_stiffness_s,
                         lambda f, e, a, i, length, c: mi.released(f, (e, a, i), length, int(c)),
                         x_released))
    for e, a, i, length in ((E, -A, IZ, 4.0), (E, A, IZ, math.nan)):
        vector_case(fx, "released_local_stiffness", [e, a, i, length, 1.0],
                    (fo.released_local_stiffness, fo.released_local_stiffness_s,
                     lambda f, e, a, i, length, c: mi.released(f, (e, a, i), length, int(c)),
                     x_released))
    fefs = [
        (0, -30.0, -20.0, 0, -30.0, 20.0), (5.0, -12.5, -9.375, -5.0, -7.5, 5.625),
        (0, 1.0, 1.0, 0, 1.0, -1.0), (0, -1e-3, -3e-4, 0, 2e-3, 7e-4),
        (1e5, -3e5, 2e5, -1e5, 3e5, 9e5),
    ]
    for code in (0, 1, 2, 3):
        for length, fef in ((6.0, fefs[0]), (5.0, fefs[1]), (0.75, fefs[2]), (12.5, fefs[3]),
                            (3.0, fefs[4])):
            vector_case(fx, "released_fixed_end", [length, float(code), *fef],
                        (rel_fef_o, rel_fef_s, rel_fef_m, x_released_fef))
    for length, fef in ((0.0, fefs[0]), (2.0, (0, math.inf, 0, 0, 0, 0))):
        vector_case(fx, "released_fixed_end", [length, 3.0, *fef],
                    (rel_fef_o, rel_fef_s, rel_fef_m, x_released_fef))


def rel_fef_o(length: float, code: float, *fef: float) -> tuple:
    """Oracle in the fixture layout."""
    return fo.released_fixed_end(length, fef, code)


def rel_fef_s(length: float, code: float, *fef: float) -> list:
    """Route S in the fixture layout."""
    return fo.released_fixed_end_s(length, fef, code)


def rel_fef_m(f: type, length: float, code: float, *fef: float) -> list:
    """Mirror in the fixture layout."""
    return mi.released_fef(f, length, fef, int(code))


def fixed_end_rows(fx: Fixture) -> None:
    """Return the fixed-end forces of the member loads."""
    for w, length in ((-15.0, 6.0), (2.5, 0.8), (1e-3, 1e3), (-7.0, 4.0), (3e30, 1e10),
                      (math.nan, 2.0), (1.0, 0.0)):
        vector_case(fx, "fef_uniform", [w, length],
                    (fo.fef_uniform, lambda w, length: fo.fef_quad_s(w, w, 0.0, length, length),
                     mi.fef_uniform,
                     lambda w, length: x_fef_linear(w, w, 0.0, length, length)))
    for w, a, b, length in ((-10.0, 1.0, 3.0, 6.0), (-10.0, 0.0, 6.0, 6.0), (4.0, 2.5, 4.0, 4.0),
                            (-2.0, 0.0, 0.5, 5.0), (1.0, 3.0, 3.0 + 2**-20, 6.0),
                            (-8.0, 0.25, 0.375, 1.0), (1.0, -1.0, 2.0, 4.0),
                            (1.0, 2.0, 1.0, 4.0), (1.0, 1.0, 5.0, 4.0)):
        vector_case(fx, "fef_partial_uniform", [w, a, b, length],
                    (fo.fef_partial_uniform,
                     lambda w, a, b, length: fo.fef_quad_s(w, w, a, b, length),
                     lambda f, w, a, b, length: mi.fef_linear(f, (w, w), (a, b), length),
                     lambda w, a, b, length: x_fef_linear(w, w, a, b, length)))
    for p, a, length in ((-50.0, 2.0, 6.0), (-50.0, 0.0, 6.0), (-50.0, 6.0, 6.0), (20.0, 1.5, 4.0),
                         (1.0, 6.0 * (1 - 2**-12), 6.0), (1.0, 6.0 * 2**-12, 6.0),
                         (-3.0, 5.0 - 1e-6, 5.0), (1.0, 7.0, 6.0), (1.0, 1.0, -6.0)):
        vector_case(fx, "fef_point", [p, a, length],
                    (fo.fef_point, fo.fef_point_s, mi.fef_point, x_fef_point), plain=mi.plain_point)
    for m, a, length in ((10.0, 2.0, 6.0), (10.0, 3.0, 6.0), (-4.0, 0.0, 2.0), (-4.0, 2.0, 2.0),
                         (1.0, 1.0 - 2**-16, 1.0), (1.0, -0.5, 2.0)):
        vector_case(fx, "fef_couple", [m, a, length],
                    (fo.fef_couple, fo.fef_couple_s, mi.fef_couple, x_fef_couple))


def varying_rows(fx: Fixture) -> None:
    """Linearly varying, axial and thermal loads; the load direction helpers."""
    for w1, w2, a, b, length in ((0.0, -12.0, 0.0, 6.0, 6.0), (-12.0, 0.0, 0.0, 6.0, 6.0),
                                 (-5.0, -10.0, 1.0, 4.0, 5.0), (3.0, -3.0, 0.5, 2.5, 3.0),
                                 (2.0, 2.0, 1.0, 2.0, 4.0), (1.0, 2.0, 2.0, 2.0 + 2**-18, 4.0),
                                 (1.0, 1.0, 0.0, 0.0, 4.0), (math.inf, 1.0, 0.0, 1.0, 4.0)):
        vector_case(fx, "fef_linear", [w1, w2, a, b, length],
                    (fo.fef_linear, fo.fef_quad_s,
                     lambda f, w1, w2, a, b, length: mi.fef_linear(f, (w1, w2), (a, b), length),
                     x_fef_linear))
    for n, length in ((5.0, 4.0), (-2.5, 10.0), (1e-6, 3.0), (1.0, -1.0)):
        vector_case(fx, "fef_axial_uniform", [n, length],
                    (fo.fef_axial_uniform, fo.fef_axial_uniform_s, mi.fef_axial_uniform,
                     lambda n, length: [-n * length / 2, 0, 0, -n * length / 2, 0, 0]))
    for a in (0.0, 1.0, 2.5, 4.0, 5.5, 6.0):
        vector_case(fx, "fef_axial_point", [12.0, a, 6.0],
                    (fo.fef_axial_point, fo.fef_axial_point_s, mi.fef_axial_point,
                     lambda p, a, length: [-p * (length - a) / length, 0, 0, -p * a / length,
                                           0, 0]),
                    mono={3: "down"}, group="ap")
    for p, a, length in ((-7.0, 0.1, 0.2), (1.0, 3.0, 2.0)):
        vector_case(fx, "fef_axial_point", [p, a, length],
                    (fo.fef_axial_point, fo.fef_axial_point_s, mi.fef_axial_point, None))
    for args in ((E, A, IZ, 1.2e-5, 30.0, 0.0, 0.4), (E, A, IZ, 1.2e-5, 0.0, 20.0, 0.4),
                 (E, A, IZ, 1.2e-5, -15.0, -10.0, 0.3), (3e7, 0.2, 2e-3, 1e-5, 25.0, 5.0, 0.5),
                 (E, A, IZ, 1.2e-5, 30.0, 0.0, 0.0), (E, A, IZ, math.nan, 1.0, 1.0, 1.0)):
        vector_case(fx, "fef_thermal", list(args),
                    (fo.fef_thermal, fo.fef_thermal_s, mi.fef_thermal, x_thermal))
    for qx, qy, st, en in ((0.0, -10.0, (0, 0), (3, 4)), (5.0, 0.0, (0, 0), (0, 6)),
                           (2.0, -3.0, (1, 1), (-2, 5)), (0.0, -1.0, (0, 0), (4, 1e-9)),
                           (1.0, 1.0, (2, 2), (2, 2))):
        vector_case(fx, "local_load", [qx, qy, *st, *en],
                    (lambda qx, qy, a, b, c, d: fo.local_load(qx, qy, (a, b), (c, d)),
                     lambda qx, qy, a, b, c, d: fo.local_load_s(qx, qy, (a, b), (c, d)),
                     lambda f, qx, qy, a, b, c, d: mi.local_load(f, qx, qy, (a, b), (c, d)),
                     lambda qx, qy, a, b, c, d: x_local_load(qx, qy, (a, b), (c, d))))
    for qy, st, en in ((-10.0, (0, 0), (3, 4)), (-10.0, (6, 0), (3, 4)), (-2.0, (0, 0), (5, 0)),
                       (-2.0, (0, 0), (0, 5)), (4.0, (1, 2), (3, 2.5)), (1.0, (0, 0), (0, 0))):
        vector_case(fx, "projected_load", [qy, *st, *en],
                    (lambda qy, a, b, c, d: fo.projected_load(qy, (a, b), (c, d)),
                     lambda qy, a, b, c, d: fo.projected_load_s(qy, (a, b), (c, d)),
                     lambda f, qy, a, b, c, d: mi.projected_load(f, qy, (a, b), (c, d)),
                     lambda qy, a, b, c, d: x_projected(qy, (a, b), (c, d))))


def section_rows(fx: Fixture) -> None:
    """section_forces and section_deflection."""
    qs = [(0.0, 45.0, 0.0, 0.0, 45.0, 0.0), (-20.0, 30.0, 45.0, 20.0, 60.0, -95.0),
          (3.0, -1.0, 2.0, -3.0, 1.0, 1.0), (0.0, 1e3, 1.0, 0.0, -1e3, 1.0)]
    for q, w, n, length in ((qs[0], -15.0, 0.0, 6.0), (qs[1], -15.0, 2.0, 6.0),
                            (qs[2], 0.0, 0.0, 2.0), (qs[3], -1.0, 0.0, 3.0)):
        for x in (0.0, 0.25 * length, 0.5 * length, 0.875 * length, length):
            vector_case(fx, "section_forces", [*q, w, n, length, x],
                        (sec_o, sec_s, sec_m, x_section))
    for q, w, n, length, x in ((qs[0], -15.0, 0.0, 6.0, 7.0), (qs[0], -15.0, math.nan, 6.0, 1.0),
                               ((0.0, math.inf, 0, 0, 0, 0), 1.0, 0.0, 6.0, 1.0)):
        vector_case(fx, "section_forces", [*q, w, n, length, x], (sec_o, sec_s, sec_m, x_section))
    ds = [(0.0, 0.0, 0.0, 1e-4, -2e-3, -1e-3), (1e-3, 2e-3, -1e-3, 2e-3, -1e-3, 5e-4),
          (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)]
    for d, w, length in ((ds[0], 0.0, 4.0), (ds[1], -15.0, 6.0), (ds[2], -15.0, 6.0)):
        for x in (0.0, 0.125 * length, 0.5 * length, 0.75 * length, length * (1 - 2**-14),
                  length):
            vector_case(fx, "section_deflection", [*d, E, IZ, w, length, x],
                        (defl_o, defl_s, defl_m, x_deflection))
    for d, e, i, length, x in ((ds[0], 0.0, IZ, 4.0, 1.0), (ds[0], E, IZ, 4.0, -1.0)):
        vector_case(fx, "section_deflection", [*d, e, i, 1.0, length, x],
                    (defl_o, defl_s, defl_m, x_deflection))


def sec_o(*a: float) -> tuple:
    """Oracle in the fixture layout."""
    return fo.section_forces(a[:6], *a[6:])


def sec_s(*a: float) -> list:
    """Route S in the fixture layout."""
    return fo.section_forces_s(a[:6], *a[6:])


def sec_m(f: type, *a: float) -> list:
    """Mirror in the fixture layout."""
    return mi.section_forces(f, a[:6], a[6], a[7], a[9])


def defl_o(*a: float) -> tuple:
    """Oracle in the fixture layout."""
    return fo.section_deflection(a[:6], *a[6:])


def defl_s(*a: float) -> list:
    """Route S in the fixture layout."""
    return fo.section_deflection_s(a[:6], *a[6:])


def defl_m(f: type, *a: float) -> list:
    """Mirror in the fixture layout."""
    return mi.section_deflection(f, a[:6], a[6:8], a[8], a[9:11])


# ---------------------------------------------------------------- structures


def truss_models() -> list[tuple[str, fo.Model]]:
    """Return the truss grid: (name, model); test numbers in kN and m."""
    tri = fo.Model(2, [(0, 0), (4, 0), (2, 3)], [(0, 1, E, A), (1, 2, E, A), (0, 2, E, A)],
                   [(0, 1, 1, 0, 0), (1, 0, 1, 0, 0)], [(2, 10.0, -20.0)])
    top = [(3, 4), (6, 4), (9, 4)]
    bottom = [(0, 0), (3, 0), (6, 0), (9, 0), (12, 0)]
    bars = [(0, 1), (1, 2), (2, 3), (3, 4), (5, 6), (6, 7), (0, 5), (5, 1), (6, 2), (7, 3),
            (7, 4), (5, 2), (2, 7)]
    pratt = fo.Model(2, bottom + top, [(s, e, E, 2e-3 if s < 5 else 3e-3) for s, e in bars],
                     [(0, 1, 1, 0, 0), (4, 0, 1, 0, 0)],
                     [(1, 0.0, -40.0), (2, 0.0, -60.0), (3, 0.0, -40.0), (6, 15.0, 0.0)])
    spring = fo.Model(2, [(0, 0), (2, 1.5), (4, 0)], [(0, 1, E, A), (1, 2, E, 2 * A)],
                      [(0, 1, 1, 0, 0), (2, 0, 1, 2.5e4, 0)], [(1, 5.0, -12.0)])
    shifted = fo.Model(2, [(1e6 + x, 2e6 + y) for x, y in tri.nodes], tri.elems, tri.supports,
                       tri.loads)
    mixed = fo.Model(2, [(0, 0), (5, 0), (5, 0.25), (10, 0)],
                     [(0, 1, E, 1e-1), (1, 3, E, 1e-1), (0, 2, 7e7, 1e-4), (2, 3, 7e7, 1e-4),
                      (1, 2, E, 5e-4)],
                     [(0, 1, 1, 0, 0), (3, 0, 1, 0, 0)], [(2, 0.0, -1.0), (1, 2.0, 0.0)])
    square = fo.Model(2, [(0, 0), (3, 0), (3, 3), (0, 3)],
                      [(0, 1, E, A), (1, 2, E, A), (2, 3, E, A), (3, 0, E, A)],
                      [(0, 1, 1, 0, 0), (1, 0, 1, 0, 0)], [(2, 5.0, 0.0)])
    unloaded = fo.Model(2, tri.nodes, tri.elems, tri.supports, [])
    at_support = fo.Model(2, tri.nodes, tri.elems, tri.supports, [(0, 3.0, -4.0)])
    bad_node = fo.Model(2, tri.nodes, [(0, 3, E, A)], tri.supports, tri.loads)
    bad_area = fo.Model(2, tri.nodes, [(0, 1, E, -A), (1, 2, E, A)], tri.supports, tri.loads)
    bad_sup = fo.Model(2, tri.nodes, tri.elems, [(0, 1, 1, 0, 0), (1, 0, 1, 0, -1.0)], tri.loads)
    bad_load = fo.Model(2, tri.nodes, tri.elems, tri.supports, [(2, math.inf, 0.0)])
    same = fo.Model(2, [(0, 0), (0, 0), (1, 1)], [(0, 1, E, A)], tri.supports, [])
    return [("tri", tri), ("pratt", pratt), ("spring", spring), ("shifted", shifted),
            ("mixed", mixed), ("square", square), ("unloaded", unloaded),
            ("at_support", at_support), ("bad_node", bad_node), ("bad_area", bad_area),
            ("bad_sup", bad_sup), ("bad_load", bad_load), ("same", same)]


def frame_models() -> list[tuple[str, fo.Model]]:
    """Return the frame grid: (name, model); test numbers in kN and m."""
    fixed = (1, 1, 1, 0, 0, 0)
    pin = (1, 1, 0, 0, 0, 0)
    cant = fo.Model(3, [(0, 0), (4, 0)], [(0, 1, E, A, IZ, 0)], [(0, *fixed)],
                    [(1, 0.0, -10.0, 5.0)])
    beam_fef = fl(fo.fef_uniform(-15.0, 6.0)[0])
    portal = fo.Model(3, [(0, 0), (0, 4), (6, 4), (6, 0)],
                      [(0, 1, E, A, IZ, 0), (1, 2, E, A, 2 * IZ, 0), (3, 2, E, A, IZ, 0)],
                      [(0, *fixed), (3, *fixed)], [(1, 20.0, 0.0, 0.0)], [(1, *beam_fef)])
    hinged = fo.Model(3, portal.nodes,
                      [(0, 1, E, A, IZ, 0), (1, 2, E, A, 2 * IZ, 2), (3, 2, E, A, IZ, 0)],
                      [(0, *pin), (3, *fixed)], [(1, 20.0, 0.0, 0.0), (2, 0.0, -30.0, 0.0)],
                      [(1, *beam_fef)])
    pf = fl(fo.fef_point(-50.0, 2.0, 5.0)[0])
    cont = fo.Model(3, [(0, 0), (5, 0), (10, 0), (16, 0)],
                    [(0, 1, E, A, IZ, 0), (1, 2, E, A, IZ, 0), (2, 3, E, A, 1.5 * IZ, 0)],
                    [(0, *pin), (1, 0, 1, 0, 0, 0, 0), (2, 0, 1, 0, 0, 0, 0),
                     (3, 0, 1, 0, 0, 0, 0)], [],
                    [(0, *fl(fo.fef_uniform(-12.0, 5.0)[0])), (1, *pf),
                     (2, *fl(fo.fef_partial_uniform(-8.0, 1.0, 4.0, 6.0)[0]))])
    rafter = fl(fo.fef_uniform(-6.0, 5.0)[0])
    gable = fo.Model(3, [(0, 0), (0, 3), (4, 6), (8, 3), (8, 0)],
                     [(0, 1, E, A, IZ, 0), (1, 2, E, A, IZ, 0), (2, 3, E, A, IZ, 1),
                      (4, 3, E, A, IZ, 0)],
                     [(0, 1, 1, 0, 0, 0, 3e4), (4, 1, 0, 1, 0, 8e5, 0)],
                     [(1, 4.0, 0.0, 0.0)], [(1, *rafter), (2, *rafter)])
    thermal = fo.Model(3, [(0, 0), (6, 0), (6, -4)],
                       [(0, 1, E, A, IZ, 0), (2, 1, E, A, IZ, 0)],
                       [(0, *fixed), (2, *fixed)], [],
                       [(0, *fl(fo.fef_thermal(E, A, IZ, 1.2e-5, 25.0, 10.0, 0.4)[0])),
                        (1, *fl(fo.fef_axial_uniform(3.0, 4.0)[0]))])
    slender = fo.Model(3, [(0, 0), (20, 0), (40, 0)],
                       [(0, 1, E, 0.05, 1e-7, 0), (1, 2, E, 0.05, 1e-7, 0)],
                       [(0, *fixed), (2, 0, 1, 0, 0, 0, 0)], [(1, 1.0, -0.01, 0.0)])
    mech = fo.Model(3, [(0, 0), (4, 0)], [(0, 1, E, A, IZ, 3)], [(0, *pin), (1, 0, 1, 0, 0, 0, 0)],
                    [(1, 0.0, -1.0, 0.0)])
    sway = fo.Model(3, portal.nodes,
                    [(0, 1, E, A, IZ, 1), (1, 2, E, A, IZ, 0), (3, 2, E, A, IZ, 1)],
                    [(0, *pin), (3, *pin)], [(1, 1.0, 0.0, 0.0)])
    bad_mem = fo.Model(3, cant.nodes, [(0, 2, E, A, IZ, 0)], cant.supports, cant.loads)
    bad_inertia = fo.Model(3, cant.nodes, [(0, 1, E, A, 0.0, 0)], cant.supports, cant.loads)
    bad_ml = fo.Model(3, cant.nodes, cant.elems, cant.supports, cant.loads,
                      [(1, 0, 1, 0, 0, 1, 0)])
    bad_sup = fo.Model(3, cant.nodes, cant.elems, [(0, 1, 1, 1, 0, 0, 5.0)], cant.loads)
    return [("cant", cant), ("portal", portal), ("hinged", hinged), ("cont", cont),
            ("gable", gable), ("thermal", thermal), ("slender", slender), ("mech", mech),
            ("sway", sway), ("bad_mem", bad_mem), ("bad_inertia", bad_inertia),
            ("bad_ml", bad_ml), ("bad_sup", bad_sup)]


def fl(v: list) -> list[float]:
    """Mpf values to floats."""
    return [float(x) for x in v]


def encode(m: fo.Model) -> list[float]:
    """Return the fixture layout of a model, after kind and index (PLAN.md, Fixture layout)."""
    head = [len(m.nodes), len(m.elems), len(m.supports), len(m.loads)]
    if m.dofs == 3:
        head.append(len(m.mloads))
    out = [float(v) for v in head]
    for group in (m.nodes, m.elems, m.supports, m.loads, m.mloads):
        for item in group:
            out.extend(float(v) for v in item)
    return out


def decode(dofs: int, a: list[float]) -> fo.Model:
    """Return the inverse of encode (on rounded arguments)."""
    nh = 5 if dofs == 3 else 4
    counts = [int(v) for v in a[:nh]]
    widths = [2, 6 if dofs == 3 else 4, 1 + 2 * dofs, 1 + dofs, 7]
    pos = nh
    groups = []
    for cnt, wd in zip(counts + [0] * (5 - nh), widths, strict=True):
        groups.append([tuple(a[pos + j * wd : pos + (j + 1) * wd]) for j in range(cnt)])
        pos += cnt * wd
    return fo.Model(dofs, *groups)


def classes(dofs: int, n: int) -> list[int]:
    """Return the scale class of each output: 0 forces and translations, 1 moments and rotations."""
    if dofs == 2:
        return [0] * n
    return [1 if j % 3 == 2 else 0 for j in range(n)]


def structure_rows(fx: Fixture) -> None:
    """truss_solve, bar_forces, frame_solve, member_end_forces."""
    for dofs, models, names in ((2, truss_models(), ("truss_solve", "bar_forces")),
                                (3, frame_models(), ("frame_solve", "member_end_forces"))):
        for name, raw in models:
            structure_case(fx, dofs, name, encode(raw), names)


def structure_case(fx: Fixture, dofs: int, name: str, raw: list[float], names: tuple) -> None:
    """All rows of one structure."""
    a = fx.args(raw)
    m = decode(dofs, a)
    solve_fn, end_fn = names
    try:
        o = fo.solve(m, route="O")
    except fo.InvalidError as err:
        for fn, kind in ((solve_fn, 0.0), (end_fn, 2.0)):
            fx.add(fn, [kind, 0.0, *a], error=f"InvalidInput:{err.name}")
        return
    except fo.UnstableError:
        try:
            mi.solve(fx.f, m)
        except mi.UnstableMirrorError:
            for fn, kind in ((solve_fn, 0.0), (end_fn, 2.0)):
                fx.add(fn, [kind, 0.0, *a], error="Unstable")
            return
        msg = f"{name}: the oracle finds a mechanism, the mirror does not"
        raise SystemExit(msg) from None
    s = fo.solve(m, route="S")
    try:
        with np.errstate(all="ignore"):
            mv = mi.solve(fx.f, m)
    except mi.UnstableMirrorError:
        if fx.tname == "f32":
            fx.dropped.append(f"{name} (the f32 mirror finds a pivot below the limit)")
            return
        raise
    planned = plan_parts(fx, (dofs, name, names), (o, s, mv, x_solve(m)))
    emit_planned(fx, (name, names, a), planned)


def plan_parts(fx: Fixture, ident: tuple, results: tuple) -> list:
    """Compare the routes of one structure and return the planned rows with their errors."""
    dofs, name, names = ident
    o, s, mv, xv = results
    solve_fn, end_fn = names
    ends_o = [v for q in o["end"] for v in (q if isinstance(q, list) else [q])]
    ends_s = [v for q in s["end"] for v in (q if isinstance(q, list) else [q])]
    if dofs == 2:
        ends_o = [q[2] for q in o["end"]]
        ends_s = [q[2] for q in s["end"]]
    parts = [(solve_fn, 0.0, o["disp"], s["disp"], mv["disp"], xv["disp"]),
             (solve_fn, 1.0, o["react"], s["react"], mv["react"], xv["react"]),
             (end_fn, 2.0, ends_o, ends_s, flat(mv["end"]), xv["end"])]
    planned = []
    for fn, kind, ov, sv, mvv, xvv in parts:
        cls = classes(dofs, len(ov))
        top = [max((abs(v) for v, c in zip(ov, cls, strict=True) if c == j), default=0)
               for j in (0, 1)]
        sc = [top[c] for c in cls]
        agree(ov, sv, sc, f"{name} kind {kind}")
        of, sf = [float(v) for v in ov], [float(v) for v in sc]
        errs = [error_units(fx, mvv[i], of[i], sf[i]) for i in range(len(of))]
        planned.append((fn, kind, of, sf, errs, xvv))
    return planned


def emit_planned(fx: Fixture, ident: tuple, planned: list) -> None:
    """Add the rows of one structure, or record the dropped function in f32."""
    name, names, a = ident
    for fn in names:
        k = pow2_k(max(e for p in planned if p[0] == fn for e in p[4]))
        if k > K_MAX_F32:
            if fx.tname == "f32":
                fx.dropped.append(f"{name} {fn} (k {k} in f32)")
                continue
            msg = f"{name} {fn}: k {k} in f64"
            raise SystemExit(msg)
        for pfn, kind, of, sf, _, xvv in planned:
            if pfn != fn:
                continue
            for idx, (ov, sv) in enumerate(zip(of, sf, strict=True)):
                x = float(xvv[idx]) if abs(xvv[idx] - ov) <= 1e-9 * sv else None
                fx.add(fn, [kind, float(idx), *a], o=ov, scale=sv, k=k, x=x)


def x_solve(m: fo.Model) -> dict:
    """Route X: numpy assembly of the full matrix and numpy.linalg.solve in float64."""
    nd = m.dofs
    n = nd * len(m.nodes)
    big = np.zeros((n, n))
    load = np.zeros(n)
    data = []
    for idx, el in enumerate(m.elems):
        p0, p1 = m.nodes[int(el[0])], m.nodes[int(el[1])]
        c, s, length = x_rotation(p0, p1)
        dof = [nd * int(el[0]) + j for j in range(nd)] + [nd * int(el[1]) + j for j in range(nd)]
        if nd == 2:
            t = np.array([[c, s, 0, 0], [-s, c, 0, 0], [0, 0, c, s], [0, 0, -s, c]])
            p = el[2] * el[3] / length
            k = np.array([[p, 0, -p, 0], [0, 0, 0, 0], [-p, 0, p, 0], [0, 0, 0, 0]])
            f = np.zeros(4)
        else:
            k = np.array(x_released(el[2], el[3], el[4], length, el[5]))
            t = np.zeros((6, 6))
            for b in (0, 3):
                t[b : b + 3, b : b + 3] = [[c, s, 0], [-s, c, 0], [0, 0, 1]]
            f = np.zeros(6)
            for ml in m.mloads:
                if int(ml[0]) == idx:
                    f += np.array(ml[1:])
            f = np.array(x_released_fef(length, el[5], *f))
        big[np.ix_(dof, dof)] += t.T @ k @ t
        load[dof] -= t.T @ f
        data.append((dof, t, k, f))
    for ld in m.loads:
        load[nd * int(ld[0]) : nd * int(ld[0]) + nd] += ld[1:]
    fixed = np.zeros(n, dtype=bool)
    spring = np.zeros(n)
    for sup in m.supports:
        for j in range(nd):
            fixed[nd * int(sup[0]) + j] |= bool(sup[1 + j])
            spring[nd * int(sup[0]) + j] += sup[1 + nd + j]
    free = np.flatnonzero(~fixed)
    kff = big[np.ix_(free, free)] + np.diag(spring[free])
    u = np.zeros(n)
    u[free] = np.linalg.solve(kff, load[free])
    react = big @ u - load
    react[free] = -spring[free] * u[free]
    ends = []
    for dof, t, k, f in data:
        q = k @ (t @ u[dof]) + f
        ends.extend([q[2]] if nd == 2 else q.tolist())
    return {"disp": u.tolist(), "react": react.tolist(), "end": ends}


# ---------------------------------------------------------------- output

HEADER = [
    (
        "# type: {tname}; args: the arguments as exact values of the type, comma-separated, "
        "in the layout of PLAN.md section 'Fixture layout' (the first argument of a vector or "
        "matrix function is the entry; of a structure function the kind and the entry)"
    ),
    (
        "# route O: o = mpmath at 60 digits of the closed form, or mpmath LU at 60 digits of "
        "the stiffness equations (tools/oracle/formulas.py), rounded to f64; route S: an "
        "independent second calculation at 100 digits agrees within 1e-45 * scale"
    ),
    (
        "# bound: |y - o| <= k * (eps * scale + tiny); eps = 2^-52 (f64) or 2^-23 (f32); "
        "tiny = the smallest normal value of the type; scale = the sum of |terms| of the "
        "defining form for a closed form, the largest |o| of the same output class (forces "
        "and translations, moments and rotations) of the same structure for a structure "
        "function"
    ),
    (
        "# k: the smallest power of two at least 4 times the largest error of a float mirror "
        "of the stated method (tools/oracle/mirror.py) over the rows of one call, at least 16"
    ),
    (
        "# route X: x = numpy or scipy in float64 (matrix products, numpy.linalg.solve, "
        "scipy.integrate.quad) where it is within 1e-9 * scale of o; check |y - x| <= bound "
        "+ |x - o|"
    ),
    (
        "# route P: mono up/down over the rows of one group in file order: no step against "
        "the direction larger than 2 * bound"
    ),
    (
        "# error: NoValue (a result is not finite in the type), Unstable (a mechanism) or "
        "InvalidInput:<argument name>"
    ),
]


def build(fx: Fixture) -> None:
    """Make all rows of one type."""
    element_rows(fx)
    release_rows(fx)
    fixed_end_rows(fx)
    varying_rows(fx)
    section_rows(fx)
    structure_rows(fx)


def main() -> int:
    """Write the fixture files and the MANIFEST."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    files = {}
    for tname, fname in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        fx = Fixture(tname)
        build(fx)
        head = [
            (
                f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python "
                f"{sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy "
                f"{np.__version__}; scipy {scipy.__version__}"
            ),
            *(h.format(tname="float64" if tname == "f64" else "float32") for h in HEADER),
            "# k by function: " + ", ".join(f"{k} {v}" for k, v in fx.k_by_function.items()),
            ("# rows that reject the plain form: "
             + (", ".join(f"{k} {v}" for k, v in fx.plain_rejects.items()) or "none")),
            "# structures left out of this type: " + ("; ".join(fx.dropped) or "none"),
            "function\targs\terror\to\tscale\tk\tx\tmono\tgroup",
        ]
        text = "\n".join(head + fx.rows) + "\n"
        (FIX / fname).write_text(text, encoding="utf-8")
        files[f"tests/fixtures/{fname}"] = len(fx.rows)
        print(f"{fname}: {len(fx.rows)} rows; plain rejects {fx.plain_rejects}; "
              f"dropped {fx.dropped}")
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    sources = dict.fromkeys(("tools/oracle/formulas.py", "tools/oracle/mirror.py",
                             "tools/oracle/gen_fixtures.py"), 0)
    lines.extend(f"{hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()} {rows} {rel}"
                 for rel, rows in {**files, **sources}.items())
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
