"""Generate second-order frame fixtures independently of the Rust implementation."""

import argparse
import datetime as dt
import itertools
import pathlib
import platform
import sys
from importlib.metadata import version

import numpy as np
from scipy.linalg import eigvals

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mirror
from formulas import Model, assemble, restraints
from formulas import mpmath as mp
from formulas import solve as elastic_solve
from gen_geometric import closed, transform

ROOT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def geometric(model: Model, axial: list, scalar: type) -> list:
    """Assemble consistent geometric stiffness from four bending coordinates."""
    n = 3 * len(model.nodes)
    out = [[scalar(0) for _ in range(n)] for _ in range(n)]
    for el, force in zip(model.elems, axial, strict=True):
        start, end = int(el[0]), int(el[1])
        dx, dy = (scalar(model.nodes[end][j]) - scalar(model.nodes[start][j]) for j in (0, 1))
        length = mp.hypot(dx, dy) if scalar == mp.mpf else np.hypot(dx, dy)
        t, local = transform(dx / length, dy / length), closed(force, length)
        ds = [3 * start + j for j in range(3)] + [3 * end + j for j in range(3)]
        for a, b in itertools.product(range(6), repeat=2):
            out[ds[a]][ds[b]] += sum((t[i][a] * local[i][j] * t[j][b]
                                     for i, j in itertools.product(range(4), repeat=2)), scalar(0))
    return out


def matrices(model: Model, scalar: type) -> tuple:
    """Build the elastic system and local axial recovery independently of Rust."""
    elastic, load, data = assemble(model, 60, atan=False)
    if scalar == mp.mpf:
        return elastic, load, data
    n = elastic.rows
    matrix, rhs, elements = np.zeros((n, n), dtype=scalar), np.zeros(n, dtype=scalar), []
    for idx in range(len(model.elems)):
        ds, kg, (c, s), kl, fef = mirror.element(scalar, model, idx)
        fg = mirror.rotate(c, s, fef, back=True)
        for a, da in enumerate(ds):
            rhs[da] -= fg[a]
            for b, db in enumerate(ds):
                matrix[da, db] += kg[a][b]
        elements.append((ds, c, s, kl, fef))
    for ld in model.loads:
        for j in range(3):
            rhs[3 * int(ld[0]) + j] += scalar(ld[1 + j])
    return matrix, rhs, elements


def recover(data: list, disp: object, scalar: type) -> list:
    """Recover tension as the mean of opposite local elastic end forces."""
    result = []
    for item in data:
        if scalar == mp.mpf:
            ds, _, _, t, kl, fef = item
            q = kl * t * mp.matrix([disp[d] for d in ds]) + fef
        else:
            ds, c, s, kl, fef = item
            ul = mirror.rotate(c, s, [disp[d] for d in ds], back=False)
            q = [sum((x * y for x, y in zip(row, ul, strict=True)), scalar(0)) + f
                 for row, f in zip(kl, fef, strict=True)]
        result.append(q[3] * scalar(0.5) - q[0] * scalar(0.5))
    return result


def solution(reduced: list, load: list, scalar: type, *, route_x: bool = False) -> object:
    """Use high precision LU, independent numpy, or the typed LDL mirror."""
    if scalar == mp.mpf:
        return mp.lu_solve(mp.matrix(reduced), mp.matrix(load))
    if route_x:
        return np.linalg.solve(np.array(reduced), np.array(load))
    return mirror.ldlt_solve(scalar, reduced, load)


def solve(model: Model, axial: list, scalar: type, *, iterate: bool,
          route_x: bool = False) -> tuple:
    """Solve at prescribed axial forces or iterate to the precision tolerance."""
    elastic, rhs, data = matrices(model, scalar)
    fixed, spring = restraints(model)
    free = [d for d, flag in enumerate(fixed) if not flag]
    n = len(fixed)
    disp = [scalar(0)] * n
    axial = [scalar(0)] * len(axial) if iterate else list(map(scalar, axial))
    tol = mp.mpf("1e-40") if scalar == mp.mpf else scalar(1e-5 if scalar == np.float32 else 1e-12)
    for _ in range(200):
        geo = geometric(model, axial, scalar)
        matrix = elastic + (mp.matrix(geo) if scalar == mp.mpf else np.array(geo, dtype=scalar))
        reduced = [[matrix[a, b] + (scalar(spring[a]) if a == b else 0) for b in free]
                   for a in free]
        new = [scalar(0)] * n
        solved = solution(reduced, [rhs[d] for d in free], scalar, route_x=route_x)
        for d, value in zip(free, solved, strict=True):
            new[d] = value
        change = max(abs(a - b) for a, b in zip(new, disp, strict=True))
        disp = new
        if not iterate or change <= tol * max(map(abs, disp)):
            reaction = [sum((matrix[d, j] * disp[j] for j in range(n)), scalar(0)) - rhs[d]
                        if fixed[d] else -scalar(spring[d]) * disp[d] for d in range(n)]
            scale = [sum(abs(matrix[d, j] * disp[j]) for j in range(n)) for d in range(n)]
            return disp + reaction, scale * 2
        axial = recover(data, disp, scalar)
    message = "oracle iteration did not converge"
    raise ArithmeticError(message)


def models() -> list[Model]:
    """Columns, a portal, and a two-bay frame with a released beam end."""
    cases = [Model(3, [(0, j) for j in range(count + 1)],
                   [(j, j + 1, 1000, 1, 1, 0) for j in range(count)],
                   [(0, 1, 1, 1, 0, 0, 0)], [(count, 0.01, -1, 0)]) for count in (4, 8)]
    for bays in (1, 2):
        nodes = [(4 * j, y) for y in (0, 4) for j in range(bays + 1)]
        elems = [(j, j + bays + 1, 1000, 1, 1, 0) for j in range(bays + 1)]
        elems += [(j + bays + 1, j + bays + 2, 1000, 1, 1, int(bays == 2 and j == 0))
                  for j in range(bays)]
        cases.append(Model(3, nodes, elems, [(j, 1, 1, 1, 0, 0, 0) for j in range(bays + 1)],
                           [(j + bays + 1, 0.01, -1, 0) for j in range(bays + 1)]))
    return cases


def buckling(model: Model) -> float:
    """Find the first positive buckling multiplier of the linear axial pattern."""
    elastic, rhs, data = matrices(model, mp.mpf)
    fixed, _ = restraints(model)
    free = [d for d, flag in enumerate(fixed) if not flag]
    d = solution([[elastic[a, b] for b in free] for a in free], [rhs[a] for a in free], mp.mpf)
    disp = [mp.mpf(0)] * len(fixed)
    for index, value in zip(free, d, strict=True):
        disp[index] = value
    geo = geometric(model, recover(data, disp, mp.mpf), mp.mpf)
    roots = eigvals(np.array([[float(elastic[a, b]) for b in free] for a in free]),
                    -np.array([[float(geo[a][b]) for b in free] for a in free]))
    return min(float(v.real) for v in roots if abs(v.imag) < 1e-9 and v.real > 0)


def row(model: Model, dtype: type, *, iterate: bool, error: str = "-") -> str:
    """Encode a model and a measured power-of-two error bound for both routes."""
    ends = elastic_solve(model, route="O")["end"]
    axial = [float(dtype((q[3] - q[0]) / 2)) for q in ends]
    oracle, scale, independent, k = [0], [0], [0], 64
    if error == "-":
        oracle, scale = solve(model, axial, mp.mpf, iterate=iterate)
        mirror_values, _ = solve(model, axial, dtype, iterate=iterate)
        independent, _ = solve(model, axial, np.float64, iterate=iterate, route_x=True)
        for o, y, s in zip(oracle, mirror_values, scale, strict=True):
            measured = abs(o - float(y)) / (float(np.finfo(dtype).eps) * s) if s else 0
            while k < 4 * measured:
                k *= 2
    counts = [0, 0, len(model.nodes), len(model.elems), len(model.supports), len(model.loads), 0]
    args = [*counts, *itertools.chain.from_iterable(model.nodes),
            *itertools.chain.from_iterable(model.elems),
            *itertools.chain.from_iterable(model.supports),
            *itertools.chain.from_iterable(model.loads), *axial]
    function = "frame_solve_p_delta" if iterate else "frame_solve_with_axial"
    vectors = [oracle, scale, [k], independent]
    return "\t".join([function, ",".join(map(str, args)), error,
                      *(",".join(mp.nstr(v, 62) for v in vector) for vector in vectors)])


def generate(dtype: type, date: dt.date) -> None:
    """Write models at 0.1 through 0.8 of their first buckling load."""
    lines = [(f"# gen_p_delta.py v1; {date}; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {version('scipy')}"),
             ("# function args error o scale k x; O=60 digits, iteration tol=1e-40; "
             "X=numpy.linalg.solve; scale=sum|K_ij*d_j|; k=power of 2 >=4*mirror error, >=64")]
    for base in models():
        critical = buckling(base)
        for ratio in (0.1, 0.4, 0.8):
            loads = [(ld[0], *(float(dtype(v * critical * ratio)) for v in ld[1:]))
                     for ld in base.loads]
            model = Model(3, base.nodes, base.elems, base.supports, loads)
            lines.extend(row(model, dtype, iterate=mode) for mode in (False, True))
    base = models()[0]
    factor = 2 * buckling(base)
    base.loads = [(ld[0], *(float(dtype(v * factor)) for v in ld[1:])) for ld in base.loads]
    lines.extend(row(base, dtype, iterate=mode, error="Unstable") for mode in (False, True))
    suffix = "_f32" if dtype == np.float32 else ""
    (ROOT / f"p_delta{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    options = parser.parse_args()
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(precision, options.date)
