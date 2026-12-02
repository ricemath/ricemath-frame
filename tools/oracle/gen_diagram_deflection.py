"""Generate additional section results, independently of Rust, with 60 digit mpmath and numpy."""

from __future__ import annotations

import argparse
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAMES = (
    "section_forces_couple",
    "section_deflection_point",
    "section_deflection_couple",
    "section_deflection_linear",
)


def shapes(x: object, length: object) -> list:
    """Return displacement interpolation weights."""
    r, s = x / length, (length - x) / length
    return [s * s * (1 + 2 * r), length * r * s * s, r * r * (3 - 2 * r), -length * r * r * s]


def particular(kind: int, load: list, x: object) -> tuple:
    """Return load-only displacement and slope integrals before applying end restraints."""
    zero = x * 0
    if kind in (1, 2):
        p, a = load
        z = max(zero, x - a)
        return (p * z**3 / 6, p * z**2 / 2) if kind == 1 else (-p * z**2 / 2, -p * z)
    w1, w2, a, b = load
    slope = (w2 - w1) / (b - a)
    za, zb = max(zero, x - a), max(zero, x - b)
    return (
        w1 * za**4 / 24 + slope * za**5 / 120 - w2 * zb**4 / 24 - slope * zb**5 / 120,
        w1 * za**3 / 6 + slope * za**4 / 24 - w2 * zb**3 / 6 - slope * zb**4 / 24,
    )


def end_forces(kind: int, load: list, length: object) -> tuple:
    """Route O: reactions from work of the load against Hermite shapes."""
    if kind == 1:
        p, a = load
        n = shapes(a, length)
        return -p * n[0], -p * n[1]
    if kind == 2:
        m, a = load
        r = a / length
        return m * 6 * r * (1 - r) / length, -m * (1 - r) * (1 - 3 * r)
    w1, w2, a, b = load
    vals = [
        mp.quad(lambda s, j=j: (w1 + (w2 - w1) * (s - a) / (b - a)) * shapes(s, length)[j], [a, b])
        for j in (0, 1)
    ]
    return -vals[0], -vals[1]


def oracle(kind: int, v: list) -> tuple[list, list]:
    """Route O: integrate the fixed-end moment and return sums of absolute terms."""
    if kind == 0:
        q, m, a, _, x = v[:6], *v[6:]
        terms = [-q[2], q[1] * x, -m if x > a else mp.mpf(0)]
        return [-q[0], q[1], sum(terms)], [abs(q[0]), abs(q[1]), sum(map(abs, terms))]
    d, e, inertia = v[:6], v[6], v[7]
    load, length, x = v[8:-2], v[-2], v[-1]
    shear, moment = end_forces(kind, load, length)
    uterms = [d[0] * (length - x) / length, d[3] * x / length]
    terms = [c * n for c, n in zip((d[1], d[2], d[4], d[5]), shapes(x, length), strict=True)]
    parts = [-moment * x**2 / 2, shear * x**3 / 6, particular(kind, load, x)[0]]
    terms += [p / e / inertia for p in parts]
    value = sum(terms) if 0 < x < length else d[1 if x == 0 else 4]
    return [sum(uterms), value], [sum(map(abs, uterms)), sum(map(abs, terms))]


def mirror(kind: int, raw: list, f: type) -> list:
    """Typed numpy mirror of the specified moment integration method."""
    v = [f(t) for t in raw]
    if kind == 0:
        q, m, a, _, x = v[:6], *v[6:]
        return [-q[0], q[1], x * q[1] - q[2] - (m if x > a else f(0))]
    d, e, inertia = v[:6], v[6], v[7]
    load, length, x = v[8:-2], v[-2], v[-1]
    if kind == 3:
        w1, w2, a, b = load
        half = (b - a) / f(2)
        mid, r = a + half, f(0.6) ** f(0.5)
        acc = [f(0), f(0)]
        for t, wt in ((-r, f(5) / f(9)), (f(0), f(8) / f(9)), (r, f(5) / f(9))):
            s = mid + half * t
            w = (w1 + w2) / f(2) + (w2 - w1) / f(2) * t
            n = shapes(s, length)
            acc = [acc[j] + wt * (w * n[j]) for j in range(2)]
        shear, moment = (-half * t for t in acc)
    else:
        shear, moment = end_forces(kind, load, length)
    n = shapes(x, length)
    u = d[0] * ((length - x) / length) + d[3] * (x / length)
    y = sum((n[j] * d[k] for j, k in enumerate((1, 2, 4, 5))), start=f(0))
    if 0 < x < length:
        part = x * x * (-moment / f(2) + shear * x / f(6))
        y += (part + particular(kind, load, x)[0]) / e / inertia
    return [u, y]


def route_x(kind: int, v: list) -> list:
    """Route X: numpy solves the zero-end boundary equations for integration constants."""
    if kind == 0:
        return list(np.array([-v[0], v[1], -v[2] + v[1] * v[-1] - (v[6] if v[-1] > v[7] else 0)]))
    d, e, inertia = np.array(v[:6]), v[6], v[7]
    load, length, x = v[8:-2], v[-2], v[-1]
    pl, slope = particular(kind, load, length)
    c2, c3 = np.linalg.solve([[length**2, length**3], [2 * length, 3 * length**2]], [-pl, -slope])
    n = np.array(shapes(x, length))
    y = n @ d[[1, 2, 4, 5]] + (c2 * x**2 + c3 * x**3 + particular(kind, load, x)[0]) / e / inertia
    return [d[0] * (1 - x / length) + d[3] * x / length, y]


def cases(kind: int) -> list[list]:
    """Cover three lengths, four load locations, all tenth-span stations, and nonzero end motion."""
    rows = []
    for length in (0.1, 4.0, 1e3):
        for j in range(11):
            a = length * (0, 0.25, 0.5, 1)[j % 4]
            load = [-2.0, 5.0, min(a, length * 0.75), length] if kind == 3 else [3.0, a]
            prefix = (
                [2.0, 4.0, 3.0, 1.0, -2.0, 0.5]
                if kind == 0
                else [0.1, -0.2, 0.3, -0.4, 0.5, -0.6, 8.0, 2.0]
            )
            rows.append([*prefix, *load, length, length * j / 10])
        for a in (0.0, length / 4, length / 2, length):
            if kind != 3:
                rows.extend(
                    [[*prefix, 3.0, a, length, x] for x in (a, float(np.nextafter(a, length)))]
                )
    return rows


def rows_for(kind: int, f: type) -> list[str]:
    """Measure the mirror error before assigning a power-of-two bound to every output row."""
    pending, worst = [], 0.0
    eps, tiny = float(np.finfo(f).eps), float(np.finfo(f).tiny)
    for raw in cases(kind):
        v = [float(f(t)) for t in raw]
        o, scales = oracle(kind, [mp.mpf(t) for t in v])
        got, xv = mirror(kind, v, f), route_x(kind, v)
        for j, (value, scale) in enumerate(zip(o, scales, strict=True)):
            of, sf = float(value), float(scale)
            worst = max(worst, abs(float(got[j]) - of) / (eps * sf + tiny))
            assert abs(xv[j] - of) <= 1e-9 * sf + tiny
            pending.append((j, v, of, sf, float(xv[j])))
    k = 16
    while k < 4 * worst:
        k *= 2
    rows = [
        f"{NAMES[kind]}\t{','.join(map(repr, [j, *v]))}\t-\t{o!r}\t{s!r}\t{k}\t{x!r}"
        for j, v, o, s, x in pending
    ]
    rows.extend(error_rows(kind, f))
    return rows


def error_rows(kind: int, f: type) -> list[str]:
    """Generate nonfinite, range, precedence and result overflow cases."""
    base = cases(kind)[0]
    names = (
        ["q"] * 6 + ["m", "a", "l", "x"]
        if kind == 0
        else ["d"] * 6
        + ["e", "i"]
        + (["w1", "w2", "a", "b"] if kind == 3 else ["p" if kind == 1 else "m", "a"])
        + ["l", "x"]
    )
    errors = []
    for j, name in enumerate(names):
        for value in (math.nan, math.inf):
            bad = base.copy()
            bad[j] = value
            errors.append((bad, f"InvalidInput:{name}"))
    ranges = {"e": (0, -1), "i": (0, -1), "l": (0, -1), "a": (-1, 2), "b": (0, 2), "x": (-1, 2)}
    for name, values in ranges.items():
        if name in names:
            for value in values:
                bad = base.copy()
                bad[names.index(name)] = value
                error = "b" if kind == 3 and name == "a" and value > 0 else name
                errors.append((bad, f"InvalidInput:{error}"))
    bad = base.copy()
    bad[names.index("l")] = 0
    bad[names.index("a")] = -1
    errors.append((bad, "InvalidInput:l"))
    bad = base.copy()
    bad[-2:] = [4.0, 3.0]
    if kind == 0:
        bad[1] = float(np.finfo(f).max)
    else:
        bad[6] = float(np.finfo(f).tiny)
        bad[7] = float(np.finfo(f).tiny)
        bad[names.index("a")] = 1.0
        if kind == 3:
            bad[names.index("b")] = 2.0
    errors.append((bad, "NoValue"))
    return [
        f"{NAMES[kind]}\t{','.join(map(repr, [0, *v]))}\t{error}\t-\t-\t-\t-" for v, error in errors
    ]


def main() -> None:
    """Write reproducible data files with exact typed inputs and provenance headers."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    header = (
        f"# gen_diagram_deflection.py 1.0; Python {sys.version.split()[0]}; "
        f"mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}\n"
        "# O: mpmath 60 digits; X: numpy boundary solve; P: Rust properties\n"
        "# bound k*(eps*scale+tiny); scale=sum|terms|; k=power of two >=4*mirror error, >=16\n"
        "function\targs\terror\to\tscale\tk\tx\n"
    )
    for suffix, f in (("", np.float64), ("_f32", np.float32)):
        rows = [row for kind in range(4) for row in rows_for(kind, f)]
        (ROOT / "tests" / "data" / f"diagram_deflection{suffix}.tsv").write_text(
            header + "\n".join(rows) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()
