"""Generate independent SVERIF points with 70-digit standard-library decimal arithmetic.

All inputs are exactly representable in f32 and f64. No crate or binding is called.
The original mpmath rows are reproduced by the original generator revision; this
revision generates a new complete table from the spec formulas and partitioned solves.
"""

import struct
from decimal import Decimal, getcontext
from itertools import chain
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
getcontext().prec = 70
ZERO = Decimal(0)
H = ((1, 0, -3, 2), (0, 1, -2, 1), (0, 0, 3, -2), (0, 0, -1, 1))


def matrix(n: int) -> list:
    """Return a square zero matrix."""
    return [[ZERO for _ in range(n)] for _ in range(n)]


def mv(k: list, v: list) -> list:
    """Multiply a matrix by a vector."""
    return [sum((a * b for a, b in zip(row, v, strict=True)), ZERO) for row in k]


def solve(k: list, rhs: list) -> list:
    """Solve by Gaussian elimination with partial pivoting, independently of LDLT."""
    n = len(rhs)
    a = [[*row, v] for row, v in zip(k, rhs, strict=True)]
    for j in range(n):
        pivot = max(range(j, n), key=lambda i: abs(a[i][j]))
        a[j], a[pivot] = a[pivot], a[j]
        for i in range(j + 1, n):
            ratio = a[i][j] / a[j][j]
            a[i] = [x - ratio * y for x, y in zip(a[i], a[j], strict=True)]
    x = [ZERO] * n
    for j in reversed(range(n)):
        x[j] = (a[j][n] - sum(a[j][i] * x[i] for i in range(j + 1, n))) / a[j][j]
    return x


def elastic(
    e: Decimal, area: Decimal, inertia: Decimal, length: Decimal, phi: Decimal = ZERO
) -> list:
    """Evaluate the elastic or shear-deformable matrix from the specs."""
    p = e * area / length
    c = e * inertia / (1 + phi) / length
    q, g, h, h2 = 12 * c / length**2, 6 * c / length, (4 + phi) * c, (2 - phi) * c
    return [
        [p, 0, 0, -p, 0, 0],
        [0, q, g, 0, -q, g],
        [0, g, h, 0, -g, h2],
        [-p, 0, 0, p, 0, 0],
        [0, -q, -g, 0, q, -g],
        [0, g, h2, 0, -g, h],
    ]


def geometric(n: Decimal, length: Decimal) -> list:
    """Evaluate the consistent geometric matrix."""
    k = matrix(6)
    b = [
        [36, 3 * length, -36, 3 * length],
        [3 * length, 4 * length**2, -3 * length, -(length**2)],
        [-36, -3 * length, 36, -3 * length],
        [3 * length, -(length**2), -3 * length, 4 * length**2],
    ]
    for i, row in enumerate((1, 2, 4, 5)):
        for j, col in enumerate((1, 2, 4, 5)):
            k[row][col] = n * b[i][j] / (30 * length)
    return k


def rotate(k: list, xy: list) -> list:
    """Compute T transpose K T at the given endpoints."""
    dx, dy = xy[2] - xy[0], xy[3] - xy[1]
    length = (dx * dx + dy * dy).sqrt()
    c, s = dx / length, dy / length
    t = [
        [c, s, 0, 0, 0, 0],
        [-s, c, 0, 0, 0, 0],
        [0, 0, 1, 0, 0, 0],
        [0, 0, 0, c, s, 0],
        [0, 0, 0, -s, c, 0],
        [0, 0, 0, 0, 0, 1],
    ]
    return [
        [sum(t[r][i] * k[r][v] * t[v][j] for r in range(6) for v in range(6)) for j in range(6)]
        for i in range(6)
    ]


def condense(k: list, fef: list, indices: list, springs: list) -> tuple:
    """Condense the internal rotations by a partitioned linear solve."""
    block = [
        [k[i][j] + (springs[r] if r == c else 0) for c, j in enumerate(indices)]
        for r, i in enumerate(indices)
    ]
    columns = [solve(block, [k[i][j] for i in indices]) for j in range(6)]
    force = solve(block, [fef[i] for i in indices])
    kk = [
        [
            k[i][j] - sum(k[i][r] * v for r, v in zip(indices, columns[j], strict=True))
            for j in range(6)
        ]
        for i in range(6)
    ]
    ff = [fef[i] - sum(k[i][r] * v for r, v in zip(indices, force, strict=True)) for i in range(6)]
    return kk, ff


def poly_value(coef: tuple, x: Decimal) -> Decimal:
    """Evaluate a polynomial in ascending coefficient order."""
    return sum((Decimal(c) * (x**i if i else 1) for i, c in enumerate(coef)), ZERO)


def loads(kind: str, a: list) -> list:
    """Integrate loads against the Hermite interpolation polynomials."""
    length = a[-1]
    if kind in ("fef_point", "fef_couple"):
        p, at, _ = a
        x = at / length
        if kind == "fef_point":
            values = [p * poly_value(h, x) for h in H]
        else:
            values = [
                p
                * sum(
                    Decimal(i) * Decimal(h[i]) * (x ** (i - 1) if i > 1 else 1) for i in range(1, 4)
                )
                / length
                for h in H
            ]
    else:
        w1, w2, lo, hi, _ = a
        slope = (w2 - w1) / (hi - lo)
        const = w1 - slope * lo
        values = [
            sum(
                Decimal(c)
                / length**i
                * (
                    const * (hi ** (i + 1) - lo ** (i + 1)) / (i + 1)
                    + slope * (hi ** (i + 2) - lo ** (i + 2)) / (i + 2)
                )
                for i, c in enumerate(h)
            )
            for h in H
        ]
    return [ZERO, -values[0], -length * values[1], ZERO, -values[2], -length * values[3]]


def section(name: str, a: list) -> list:
    """Evaluate section resultants and integrated fixed-end bending moments."""
    q = a[:6]
    length, x = a[-2:]
    if name.startswith("section_forces"):
        if name == "section_forces":
            w, axial = a[6:8]
            return [-q[0] - axial * x, q[1] + w * x, x * q[1] - q[2] + w * x * x / 2]
        p, at = a[6:8]
        r, m = ZERO, ZERO
        if name.endswith("linear"):
            w1, w2, lo, hi = a[6:10]
            t = max(ZERO, min(x, hi) - lo)
            wx = w1 + (w2 - w1) * t / (hi - lo)
            r = t * (w1 + wx) / 2
            m = t * t * (2 * w1 + wx) / 6 + (x - lo - t) * r
        elif x > at:
            r, m = (p, p * (x - at)) if name.endswith("point") else (ZERO, -p)
        return [-q[0], q[1] + r, x * q[1] - q[2] + m]
    e, inertia = a[6:8]
    xi = x / length
    weights = [poly_value(h, xi) * (length if j in (1, 3) else 1) for j, h in enumerate(H)]
    v = sum(w * q[j] for w, j in zip(weights, (1, 2, 4, 5), strict=True))
    if name == "section_deflection":
        v += a[8] * (x * (length - x)) ** 2 / (24 * e * inertia)
    else:
        load = a[8:-2]
        kind = name.removeprefix("section_deflection_")
        fef = loads("fef_" + kind, [*load, length])
        z = max(ZERO, x - load[-1])
        if kind == "point":
            part = load[0] * z**3 / 6
        elif kind == "couple":
            part = -load[0] * z * z / 2
        else:
            w1, w2, lo, hi = load
            za, zb = max(ZERO, x - lo), max(ZERO, x - hi)
            slope = (w2 - w1) / (hi - lo)
            part = w1 * za**4 / 24 + slope * za**5 / 120 - w2 * zb**4 / 24 - slope * zb**5 / 120
        v += (-fef[2] * x * x / 2 + fef[1] * x**3 / 6 + part) / e / inertia
    return [q[0] * (1 - xi) + q[3] * xi, v]


def structure(name: str, a: list) -> list:
    """Solve fresh one-member structures, including nonzero initial data and axial stiffness."""
    e, area, inertia, length, px, py, moment, initial, move = a
    if name.startswith(("truss", "bar_")):
        imposed = name.endswith("imposed")
        strain, base = (initial, move) if imposed else (ZERO, ZERO)
        u = [base, ZERO, base + length * (px / e / area + strain), ZERO]
        return [px] if name.startswith("bar_") else [*u, -px, ZERO, ZERO, ZERO]
    k = elastic(e, area, inertia, length)
    total = k
    if name in ("frame_solve_with_axial", "frame_solve_p_delta"):
        axial = initial if name.endswith("axial") else px
        kg = geometric(axial, length)
        total = [[k[i][j] + kg[i][j] for j in range(6)] for i in range(6)]
    base = [move, ZERO, ZERO] if name.endswith("prescribed") else [ZERO] * 3
    rhs = [
        p - sum(total[i + 3][j] * base[j] for j in range(3)) for i, p in enumerate((px, py, moment))
    ]
    u = base + solve([row[3:] for row in total[3:]], rhs)
    forces = mv(k, u)
    return forces if name == "member_end_forces" else u + mv(total, u)[:3] + [ZERO] * 3


def reference(name: str, raw: tuple) -> list:
    """Dispatch every spec function to an independent decimal formula."""
    a = list(map(Decimal, raw))
    if name.startswith(("section_",)):
        return section(name, a)
    if name.startswith(("truss_solve", "bar_forces", "frame_solve", "member_end")):
        return structure(name, a)
    if name.startswith("fef_"):
        return load_reference(name, a)
    return stiffness_reference(name, a)


def load_reference(name: str, a: list) -> list:
    """Evaluate fixed-end load vectors."""
    if name in ("fef_point", "fef_couple", "fef_linear"):
        return loads(name, a)
    if name in ("fef_uniform", "fef_partial_uniform"):
        w, length = a[0], a[-1]
        lo, hi = (ZERO, length) if name.endswith("fef_uniform") else a[1:3]
        return loads("fef_linear", [w, w, lo, hi, length])
    if name == "fef_thermal":
        e, area, inertia, alpha, dt, grad, depth = a
        n, m = e * area * alpha * dt, e * inertia * alpha * grad / depth
        return [n, ZERO, -m, -n, ZERO, m]
    p, length = a[0], a[-1]
    n1, n2 = (
        (-p * length / 2, -p * length / 2)
        if name.endswith("uniform")
        else (-p * (1 - a[1] / length), -p * a[1] / length)
    )
    return [n1, ZERO, ZERO, n2, ZERO, ZERO]


def projection_reference(name: str, a: list) -> list:
    """Rotate a vector or an axial bar stiffness."""
    offset = 2 if name != "projected_load" else 1
    dx, dy = a[offset + 2] - a[offset], a[offset + 3] - a[offset + 1]
    length = (dx * dx + dy * dy).sqrt()
    c, s = dx / length, dy / length
    if name == "truss_global_stiffness":
        axis = [-c, -s, c, s]
        return [a[0] * a[1] / length * x * y for x in axis for y in axis]
    qx, qy = (a[0], a[1]) if name == "local_load" else (ZERO, a[0] * abs(c))
    return [c * qx + s * qy, -s * qx + c * qy]


def stiffness_reference(name: str, a: list) -> list:
    """Evaluate matrix, release, and projection references."""
    if name in ("local_load", "projected_load", "truss_global_stiffness"):
        return projection_reference(name, a)
    if "geometric" in name:
        n = a[0]
        length = a[1] if "local" in name else ((a[3] - a[1]) ** 2 + (a[4] - a[2]) ** 2).sqrt()
        k = geometric(n, length)
        return list(chain.from_iterable(rotate(k, a[1:]) if "global" in name else k))
    if name == "released_fixed_end":
        length, code, *fef = a
        indices = {0: [], 1: [2], 2: [5], 3: [2, 5]}[int(code)]
        return (
            condense(
                elastic(Decimal(1), Decimal(1), Decimal(1), length),
                fef,
                indices,
                [ZERO] * len(indices),
            )[1]
            if indices
            else fef
        )
    if name.startswith("spring"):
        if name == "spring_fixed_end":
            e, inertia, length, k1, k2, *fef = a
            area = Decimal(1)
        else:
            e, area, inertia, length, k1, k2 = a
            fef = [ZERO] * 6
        k, ff = condense(elastic(e, area, inertia, length), fef, [2, 5], [k1, k2])
        return ff if name.endswith("fixed_end") else list(chain.from_iterable(k))
    if name.startswith("timoshenko"):
        e, g, area, shear, inertia = a[:5]
        length = a[5] if "local" in name else ((a[7] - a[5]) ** 2 + (a[8] - a[6]) ** 2).sqrt()
        k = elastic(e, area, inertia, length, 12 * e * inertia / (g * shear * length**2))
        return list(chain.from_iterable(rotate(k, a[5:]) if "global" in name else k))
    e, area, inertia = a[:3]
    length = ((a[5] - a[3]) ** 2 + (a[6] - a[4]) ** 2).sqrt() if "global" in name else a[3]
    k = elastic(e, area, inertia, length)
    if name.startswith("released"):
        indices = {0: [], 1: [2], 2: [5], 3: [2, 5]}[int(a[4])]
        if indices:
            k = condense(k, [ZERO] * 6, indices, [ZERO] * len(indices))[0]
    return list(chain.from_iterable(rotate(k, a[3:]) if "global" in name else k))


def legacy_couple() -> tuple:
    """Reproduce the original seeded near-two-thirds input of finding F1."""
    state = 20261206
    values = []
    for _ in range(34):
        state = (1664525 * state + 1013904223) % 2**32
        values.append(state / 2**32)

    def rounded(v: float) -> float:
        return struct.unpack("<f", struct.pack("<f", v))[0]

    length = rounded(1 + 11 * values[27])
    return rounded(-50 + 100 * values[32]), rounded(length * (0.2 + 0.6 * values[33])), length


def inputs(name: str, j: int) -> tuple:
    """Draw exact binary inputs with edges, four releases and spring extremes."""
    if name == "fef_couple" and j == 19:
        return legacy_couple()
    e, area, inertia, length = 64 + j * 4, 2, 0.5, 2 + j / 4
    p, at, x = 3 + j / 8, length / 4, (0, length / 4, length / 2, length, length * 2**-14)[j % 5]
    q = (1, -2, 0.5, -1, 2, -0.5)
    xy = (
        (0, 0, length, 0),
        (0, 0, 0, length),
        (0, 0, length, length / 2),
        (0, 0, length, length * 2**-12),
    )[j % 4]
    if name.startswith(("truss_solve", "bar_forces", "frame_solve", "member_end")):
        return e, area, inertia, length, p, -p / 2, p / 4, p / 8, 0.125
    if name.startswith("section_forces"):
        tail = (p, p / 2, at, 3 * at) if name.endswith("linear") else (p, at)
        return (*q, *tail, length, x)
    if name.startswith("section_deflection"):
        tail = (p, p / 2, at, 3 * at) if name.endswith("linear") else (p, at)
        if name == "section_deflection":
            tail = (p,)
        return (*q, e, inertia, *tail, length, x)
    simple = {
        "frame_local_stiffness": (e, area, inertia, length),
        "frame_global_stiffness": (e, area, inertia, *xy),
        "truss_global_stiffness": (e, area, *xy),
        "released_local_stiffness": (e, area, inertia, length, j % 4),
        "released_fixed_end": (length, j % 4, *q),
        "fef_uniform": (p, length),
        "fef_partial_uniform": (p, at, 3 * at, length),
        "fef_point": (p, x, length),
        "fef_couple": (p, (x if j < 18 else length * (85 / 256 if j % 2 else 171 / 256)), length),
        "fef_linear": (p, -p / 2, at, 3 * at, length),
        "fef_axial_uniform": (p, length),
        "fef_axial_point": (p, x, length),
        "fef_thermal": (e, area, inertia, 2**-16, p, -p / 2, 0.25),
        "local_load": (p, -p / 2, *xy),
        "projected_load": (p, *xy),
        "frame_local_geometric_stiffness": (p, length),
        "frame_global_geometric_stiffness": (p, *xy),
        "timoshenko_local_stiffness": (e, e / 2, area, 1, inertia, length),
        "timoshenko_global_stiffness": (e, e / 2, area, 1, inertia, *xy),
    }
    c = e * inertia / length
    # Exact binary spring values straddle the characteristic EI/L scale.
    springs = (1e-3, 1e12) if j % 2 else (1, 1024)
    k1, k2 = (float(Decimal(c) * Decimal(v)) for v in springs)
    # Round to exact f32 inputs before the oracle sees them.
    k1, k2 = (struct.unpack("<f", struct.pack("<f", v))[0] for v in (k1, k2))
    simple["spring_local_stiffness"] = e, area, inertia, length, k1, k2
    simple["spring_fixed_end"] = e, inertia, length, k1, k2, *q
    return simple[name]


def spd_points() -> list:
    """Return rows of fresh SPD systems whose exact solution is a small integer vector."""
    rows = []
    state = 12345
    for j in range(20):
        n = 3 + j % 4
        draws = []
        for _ in range(n * n + n):
            state = (state * 1103515245 + 12345) % 2**31
            draws.append((state >> 16) % 7 - 3)
        m = [draws[i * n : (i + 1) * n] for i in range(n)]
        x = draws[n * n :]
        a = [
            [sum(m[r][i] * m[r][c] for r in range(n)) + (n if i == c else 0) for c in range(n)]
            for i in range(n)
        ]
        b = [sum(a[i][c] * x[c] for c in range(n)) for i in range(n)]
        text = ",".join(repr(float(v)) for v in chain(*a, b))
        rows.extend(f"ldlt_spd\t{i}\t{text}\t{float(x[i])!r}\t1.0\t-" for i in range(n))
    return rows


def main() -> None:
    """Write every spec function, with reproducible independent reference values."""
    functions = []
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        line = next(s for s in path.read_text().splitlines() if s.startswith("functions: ["))
        functions.extend(line.removeprefix("functions: [").removesuffix("]").split(", "))
    lines = [
        "# tools/sverif/fresh_points.py v2; 2026-12-06; decimal precision=70; upstream none",
        (
            "# inputs exact f32/f64; scale=call maximum, including imposed force terms; "
            "bound=16*(eps*scale+tiny)"
        ),
        "function\tindex\targs\to\tscale\tupstream",
    ]
    for name in functions:
        for j in range(20):
            args = inputs(name, j)
            values = reference(name, args)
            scale = max(map(abs, values))
            if name.endswith("imposed"):
                e, area, _, length, px, _, _, strain, move = map(Decimal, args)
                scale = max(
                    scale, abs(px) + 2 * abs(e * area * strain) + 2 * abs(e * area * move / length)
                )
            text = ",".join(repr(float(v)) for v in args)
            for index, value in enumerate(values):
                lines.append(f"{name}\t{index}\t{text}\t{float(value)!r}\t{float(scale)!r}\t-")
    lines.extend(spd_points())
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(lines) + "\n")
    print(f"{len(functions)} functions; {len(lines) - 3} rows")


if __name__ == "__main__":
    main()
