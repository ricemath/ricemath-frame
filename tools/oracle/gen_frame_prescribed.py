"""Generate frame settlements using full-system partitioning, independent of Rust."""

import argparse
import datetime as dt
import itertools
import pathlib
import platform
import sys
from functools import partial
from importlib.metadata import version

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from formulas import Model, assemble, restraints
from formulas import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def solve(model: Model, prescribed: list, scalar: type) -> tuple:
    """Partition full elastic equations; recover reactions and local member forces."""
    matrix_of = mp.matrix if scalar == mp.mpf else partial(np.array, dtype=scalar)
    elastic, rhs, data = assemble(model, 60, atan=False)
    elastic, rhs = matrix_of(elastic.tolist()), matrix_of(list(rhs))
    fixed, spring = restraints(model)
    free = [d for d, flag in enumerate(fixed) if not flag]
    disp = list(map(scalar, prescribed))
    if free:
        reduced = matrix_of([[elastic[a, b] + (scalar(spring[a]) if a == b else 0)
                              for b in free] for a in free])
        load = matrix_of([rhs[a] - sum((elastic[a, b] * disp[b]
                                       for b, flag in enumerate(fixed) if flag), scalar(0))
                          for a in free])
        solved = (mp.lu_solve if scalar == mp.mpf else np.linalg.solve)(reduced, load)
        for d, value in zip(free, solved, strict=True):
            disp[d] = value
    reaction = [sum((elastic[d, j] * disp[j] for j in range(len(fixed))), scalar(0)) - rhs[d]
                if flag else -scalar(spring[d]) * disp[d] for d, flag in enumerate(fixed)]
    scale = [max(map(abs, disp))] * len(disp)
    scale += [sum(abs(elastic[d, j] * disp[j]) for j in range(len(fixed))) + abs(rhs[d])
              + abs(scalar(spring[d]) * disp[d]) for d in range(len(fixed))]
    ends, end_scale = [], []
    for ds, _, _, transform, local, fef in data:
        recovery = matrix_of(local.tolist()) @ matrix_of(transform.tolist())
        terms = [[recovery[a, b] * disp[d] for b, d in enumerate(ds)] for a in range(6)]
        ends.extend(sum(row, scalar(0)) + scalar(fef[a]) for a, row in enumerate(terms))
        end_scale.extend(sum(map(abs, row), scalar(0)) + abs(scalar(fef[a]))
                         for a, row in enumerate(terms))
    return disp + reaction + ends, scale + end_scale


def cases() -> list:
    """Include settlements, rotations, continuity, member loads, releases and springs."""
    beam = Model(3, [(0, 0), (4, 0)], [(0, 1, 1024, 2, 1, 0)],
                 [(0, 1, 1, 1, 0, 0, 0), (1, 1, 1, 1, 0, 0, 0)], [])
    models = [(beam, [0, 0, 0, 0, 0.125, 0]), (beam, [0, 0, 0, 0, 0, 0.0625])]
    two = Model(3, [(0, 0), (4, 0), (8, 0)],
                [(0, 1, 1024, 2, 1, 0), (1, 2, 1024, 2, 1, 0)],
                [(j, 1, 1, 0, 0, 0, 0) for j in range(3)], [])
    models.append((two, [0, 0, 0, 0, -0.125, 0, 0, 0, 0]))
    for release in (0, 1):
        portal = Model(3, [(0, 0), (4, 0), (0, 4), (4, 4)],
                       [(0, 2, 1024, 2, 1, 0), (1, 3, 1024, 2, 1, 0),
                        (2, 3, 1024, 2, 1, release)],
                       [(j, 1, 1, 1, 0, 0, 0) for j in (0, 1)]
                       + [(2, 0, 0, 0, 8, 0, 0)], [(3, 2, -4, 1)],
                       [(2, 0, 4, 2, 0, 4, -2)])
        models.append((portal, [0, 0, 0.0625, 0, -0.125, 0, 0, 0, 0, 0, 0, 0]))
    return models


def generate(date: dt.date, dtype: type) -> None:
    """Write exact typed inputs, O and X vectors and measured power-of-two bounds."""
    mp.mp.dps = 60
    lines = [(f"# gen_frame_prescribed.py v1; {date}; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {version('scipy')}"),
             ("# function args;prescribed error o scale k x; args=PLAN frame layout; "
             "o/x=disp,react,ends; O=60 digits; X=numpy.linalg.solve; "
             "scale=max|disp| or sum|Kij*dj|+|rhs|; k>=64, power of two>=4*mirror error/eps/scale")]
    for model, prescribed in cases():
        oracle, scale = solve(model, prescribed, mp.mpf)
        mirrored, _ = solve(model, prescribed, dtype)
        independent, _ = solve(model, prescribed, np.float64)
        k = 64
        for o, y, s in zip(oracle, mirrored, scale, strict=True):
            measured = abs(o - float(y)) / (float(np.finfo(dtype).eps) * s) if s else 0
            while k < 4 * measured:
                k *= 2
        groups = [model.nodes, model.elems, model.supports, model.loads, model.mloads]
        entries = itertools.chain.from_iterable(itertools.chain.from_iterable(groups))
        args = ",".join(map(str, [0, 0, *map(len, groups), *entries]))
        vectors = [oracle, scale, [k], independent]
        output = [",".join(mp.nstr(v, 62) for v in vector) for vector in vectors]
        inputs = args + ";" + ",".join(map(str, prescribed))
        lines.append("\t".join(["frame_solve_prescribed", inputs, "-", *output]))
    args = lines[2].split("\t")[1].split(";")[0]
    lines.extend("\t".join(["frame_solve_prescribed", args + ";" + ",".join(map(str, values)),
                            "prescribed", "0", "0", "64", "0"])
                 for values in ([0], [0, 0, float("nan"), 0, 0, 0],
                                [0, 0, float("inf"), 0, 0, 0]))
    args = lines[4].split("\t")[1].split(";")[0]
    lines.append("\t".join(["frame_solve_prescribed", args + ";0,0,0.125,0,0,0,0,0,0",
                            "prescribed", "0", "0", "64", "0"]))
    suffix = "_f32" if dtype == np.float32 else ""
    (ROOT / f"frame_prescribed{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    options = parser.parse_args()
    for kind in (np.float64, np.float32):
        generate(options.date, kind)
