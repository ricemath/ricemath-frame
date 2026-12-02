"""Generate second-order frame fixtures independently of the Rust implementation."""

import argparse
import datetime as dt
import itertools
import pathlib
import platform
import sys
from importlib.metadata import version

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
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


def solve(model: Model, axial: list, scalar: type, *, iterate: bool) -> tuple:
    """Solve at prescribed axial forces or iterate to the precision tolerance."""
    elastic, rhs, data = assemble(model, 60, atan=False)
    if scalar != mp.mpf:
        # Axis-aligned members and binary lengths give exact elastic entries here.
        elastic = np.array(elastic.tolist(), dtype=scalar)
        rhs = np.array(list(rhs), dtype=scalar)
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
        load = [rhs[d] for d in free]
        solved = (mp.lu_solve(mp.matrix(reduced), mp.matrix(load)) if scalar == mp.mpf
                  else np.linalg.solve(np.array(reduced, dtype=scalar),
                                       np.array(load, dtype=scalar)))
        for d, value in zip(free, solved, strict=True):
            new[d] = value
        change = max(abs(a - b) for a, b in zip(new, disp, strict=True))
        disp = new
        if not iterate or change <= tol * max(map(abs, disp)):
            reaction = [sum((matrix[d, j] * disp[j] for j in range(n)), scalar(0)) - rhs[d]
                        if fixed[d] else -scalar(spring[d]) * disp[d] for d in range(n)]
            scale = [sum(abs(matrix[d, j] * disp[j]) for j in range(n)) for d in range(n)]
            return disp + reaction, scale * 2
        axial = []
        for ds, _, _, t, kl, fef in data:
            if scalar == mp.mpf:
                q = kl * t * mp.matrix([disp[d] for d in ds]) + fef
            else:
                local = np.array(kl.tolist(), dtype=scalar)
                rotation = np.array(t.tolist(), dtype=scalar)
                q = local @ rotation @ np.array([disp[d] for d in ds], dtype=scalar)
                q += np.array(list(fef), dtype=scalar)
            axial.append(q[3] * scalar(0.5) - q[0] * scalar(0.5))
    message = "oracle iteration did not converge"
    raise ArithmeticError(message)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    options = parser.parse_args()
    for dtype in (np.float64, np.float32):
        mp.mp.dps = 60
        lines = [(f"# gen_p_delta.py v1; {options.date}; Python {platform.python_version()}; "
                 f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {version('scipy')}"),
                 ("# function args error o scale k x; args=PLAN frame layout then axial; "
                  "o/x=disp then react; O=60 digits, iteration tol=1e-40; "
                 "X=numpy.linalg.solve; scale=sum|K_ij*d_j|; "
                  "k=power of 2 >=4*max|mirror-O|/(eps*scale), >=64; bound=k*eps*scale")]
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
        models = []
        unstable = cases[0]
        for base in cases:
            elastic, _, _ = assemble(base, 60, atan=False)
            fixed, _ = restraints(base)
            free = [d for d, flag in enumerate(fixed) if not flag]
            ends = elastic_solve(base, route="O")["end"]
            geo = geometric(base, [(q[3] - q[0]) / 2 for q in ends], mp.mpf)
            # K v = -lambda Kg v; solve with nonsingular K, including singular Kg.
            roots = np.linalg.eigvals(np.linalg.solve(
                np.array([[float(elastic[a, b]) for b in free] for a in free]),
                -np.array([[float(geo[a][b]) for b in free] for a in free])))
            critical = 1 / max(float(v.real) for v in roots if abs(v.imag) < 1e-9 and v.real > 0)
            for ratio in (0.1, 0.4, 0.8):
                loads = [(ld[0], *(float(dtype(v * critical * ratio)) for v in ld[1:]))
                         for ld in base.loads]
                model = Model(3, base.nodes, base.elems, base.supports, loads)
                models.append((model, "-"))
            if base is cases[0]:
                loads = [(ld[0], *(float(dtype(v * 2 * critical)) for v in ld[1:]))
                         for ld in base.loads]
                unstable = Model(3, base.nodes, base.elems, base.supports, loads)
        models.append((unstable, "Unstable"))
        for model, error in models:
            for iterate in (False, True):
                ends = elastic_solve(model, route="O")["end"]
                axial = [float(dtype((q[3] - q[0]) / 2)) for q in ends]
                oracle, scale, independent, k = [0], [0], [0], 64
                if error == "-":
                    oracle, scale = solve(model, axial, mp.mpf, iterate=iterate)
                    mirror_values, _ = solve(model, axial, dtype, iterate=iterate)
                    independent, _ = solve(model, axial, np.float64, iterate=iterate)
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
                lines.append("\t".join([function, ",".join(map(str, args)), error,
                          *(",".join(mp.nstr(v, 62) for v in vector) for vector in vectors)]))
        suffix = "_f32" if dtype == np.float32 else ""
        (ROOT / f"p_delta{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
