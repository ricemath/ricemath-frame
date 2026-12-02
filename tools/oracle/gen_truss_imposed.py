"""Generate imposed-truss data using mpmath (60 digits) and independent numpy solves."""

import argparse
import math
import platform
from collections.abc import Iterable
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy


def models() -> list:
    """Return bar, triangle, six-bar panel and Pratt geometries."""
    return [
        ([(0, 0), (4, 0)], [(0, 1)]),
        ([(0, 0), (4, 0), (2, 3)], [(0, 1), (0, 2), (1, 2)]),
        ([(0, 0), (4, 0), (4, 3), (0, 3)], [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)]),
        (
            [(0, 0), (2, 0), (4, 0), (6, 0), (8, 0), (2, 2), (4, 2), (6, 2)],
            [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 4),
                (5, 6),
                (6, 7),
                (1, 5),
                (2, 6),
                (3, 7),
                (0, 5),
                (7, 4),
                (1, 6),
                (3, 6),
            ],
        ),
    ]


def ldlt(a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Mirror scalar LDL transpose arithmetic in the numpy scalar type."""
    a, b = a.copy(), b.copy()
    n = len(b)
    for j in range(n):
        d = a[j, j]
        for k in range(j):
            a[k, j] = a[j, k] * a[k, k]
            d = d - a[j, k] * a[k, j]
        a[j, j] = d
        for i in range(j + 1, n):
            s = a[i, j]
            for k in range(j):
                s = s - a[i, k] * a[k, j]
            a[i, j] = s / d
    for i in range(n):
        for k in range(i):
            b[i] = b[i] - a[i, k] * b[k]
    for i in reversed(range(n)):
        b[i] = b[i] / a[i, i]
        for k in range(i + 1, n):
            b[i] = b[i] - a[k, i] * b[k]
    return b


def evaluate(case: list, scalar: "Callable", *, mirror: bool = False) -> tuple[list, list]:
    """Assemble full equations and return outputs and sums of absolute defining terms."""
    nodes, bars, fixed, springs, loads, strain, prescribed = case
    n = len(prescribed)
    k = [[scalar(0) for _ in range(n)] for _ in range(n)]
    rhs = list(map(scalar, loads))
    elements = []
    for (start, end, e, area), initial in zip(bars, strain, strict=True):
        dx, dy = (scalar(nodes[end][j]) - scalar(nodes[start][j]) for j in range(2))
        length = (dx * dx + dy * dy) ** scalar(0.5)
        c, s = dx / length, dy / length
        axis = [-c, -s, c, s]
        dofs = [2 * start, 2 * start + 1, 2 * end, 2 * end + 1]
        ea = scalar(e) * scalar(area)
        elements.append((dofs, axis, ea, length, scalar(initial)))
        for i, d in enumerate(dofs):
            rhs[d] += ea * scalar(initial) * axis[i]
            for j, other in enumerate(dofs):
                k[d][other] += scalar(e) * (scalar(area) / length) * axis[i] * axis[j]
    free = [i for i in range(n) if not fixed[i]]
    u = list(map(scalar, prescribed))
    a = [[k[i][j] + (scalar(springs[i]) if i == j else scalar(0)) for j in free] for i in free]
    b = [rhs[i] - sum(k[i][j] * u[j] for j in range(n) if fixed[j]) for i in free]
    if free:
        if scalar is mp.mpf:
            solution = mp.lu_solve(a, b)
        else:
            solve = ldlt if mirror else np.linalg.solve
            solution = solve(np.array(a, dtype=scalar), np.array(b, dtype=scalar))
        for i, value in zip(free, solution, strict=True):
            u[i] = value
    forces, force_scale = [], []
    for dofs, axis, ea, length, initial in elements:
        terms = [ea / length * axis[i] * u[d] for i, d in enumerate(dofs)]
        forces.append(sum(terms) - ea * initial)
        force_scale.append(sum(map(abs, terms)) + abs(ea * initial))
    reaction_terms = [[k[i][j] * u[j] for j in range(n)] + [-rhs[i]] for i in range(n)]
    r = [sum(reaction_terms[i]) if fixed[i] else -scalar(springs[i]) * u[i] for i in range(n)]
    # Sum absolute flexibility terms; fixed translations are single prescribed terms.
    scale_u = list(map(abs, u))
    if free and scalar is mp.mpf:
        flexibility = mp.inverse(mp.matrix(a))
        for row, i in enumerate(free):
            scale_u[i] = sum(abs(flexibility[row, j] * b[j]) for j in range(len(free)))
    scales = scale_u + [sum(map(abs, terms)) for terms in reaction_terms] + force_scale
    return u + r + forces, scales


def write_data(date: str, dtype: type) -> None:
    """Round inputs first, then write oracle, scale, measured bound and route X vectors."""
    rows = [
        (
            f"# gen_truss_imposed.py 1.0; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; {date}"
        ),
        "# O: 60 digits; X: numpy.linalg.solve; mirror: scalar LDL transpose.",
        "# Bound |y-o| <= k eps scale; k power of two >=64 and >=4 mirror error units.",
        "# function\tcase\tnodes;bars;fixed;spring;loads;strain;prescribed\terror\to\tscale\tk\tx",
    ]
    for number, (nodes, edges) in enumerate(models()):
        n = 2 * len(nodes)
        fixed = [
            i in (0, 1, 3 if number == 0 else 2 * (1 if number < 3 else 4) + 1)
            or (number == 0 and i == 2)
            for i in range(n)
        ]
        for initial in (1e-4, -2e-3):
            bars = [(a, b, 2000.0 + j * 100, 2.0) for j, (a, b) in enumerate(edges)]
            springs = [0.0] * n
            if number == 2:
                springs[4] = 50.0
            loads = [0.0] * n
            loads[-1] = -3.0
            prescribed = [0.001 * (i + 1) if fixed[i] else 0.0 for i in range(n)]
            case = [nodes, bars, fixed, springs, loads, [initial] * len(bars), prescribed]
            rounded = [
                [[float(dtype(v)) for v in item] for item in part]
                if index < 2
                else [float(dtype(v)) for v in part]
                for index, part in enumerate(case)
            ]
            rounded[1] = [(int(a), int(b), e, area) for a, b, e, area in rounded[1]]
            oracle, scale = evaluate(rounded, mp.mpf)
            x, _ = evaluate(rounded, np.float64)
            mirror, _ = evaluate(rounded, dtype, mirror=True)
            units = max(
                float(abs(mp.mpf(float(y)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * s))
                for y, o, s in zip(mirror, oracle, scale, strict=True)
                if s
            )
            bound = 2 ** max(6, math.ceil(math.log2(max(1, 4 * units))))
            args = ";".join(
                encode([v for item in part for v in item]) if i < 2 else encode(part)
                for i, part in enumerate(rounded)
            )
            rows.extend(
                "\t".join(
                    [
                        function,
                        str(number),
                        args,
                        "-",
                        encode(oracle),
                        encode(scale),
                        str(bound),
                        encode(x),
                    ]
                )
                for function in ("truss_solve_imposed", "bar_forces_imposed")
            )
    rows.extend(
        f"truss_solve_imposed\t{fault}\t-\t{fault}\t-\t-\t-\t-"
        for fault in ("strain", "prescribed", "nonfixed", "Unstable")
    )
    suffix = "_f32" if dtype is np.float32 else ""
    (
        Path(__file__).resolve().parents[2] / "tests" / "data" / f"truss_imposed{suffix}.tsv"
    ).write_text("\n".join(rows) + "\n", encoding="utf-8")


def encode(values: Iterable) -> str:
    """Encode a vector with round-trip float formatting."""
    return ",".join(str(float(v)) for v in values)


def main() -> None:
    """Generate both precision files for an explicitly supplied reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    mp.mp.dps = 60
    date = parser.parse_args().date
    for dtype in (np.float64, np.float32):
        write_data(date, dtype)


if __name__ == "__main__":
    main()
