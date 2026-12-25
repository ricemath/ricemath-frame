"""Reference derivatives of the _u functions at 50 digits (mpmath).

Writes tests/data/uncertain_reference.tsv: one line for each function, test point, output and input:
function, the inputs (comma list), the output index (row-major for a matrix), the input index, and
the partial derivative of the output with respect to the input.

The functions are the closed forms of formulas.py (route O and route S, which share no code with the
crate) differentiated by mpmath.diff at 50 digits. No Rust derivative is read. The test of the crate
(tests/uncertain_reference.rs) compares each derivative with relative tolerance 1e-9.
"""

from __future__ import annotations

import importlib.util
import sys
from itertools import chain
from pathlib import Path
from typing import TYPE_CHECKING, Any

import mpmath
from mpmath import mp, mpf

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

Num = Any
DPS = 50
HERE = Path(__file__).resolve().parent


def load_formulas() -> ModuleType:
    """Load tools/oracle/formulas.py as a module."""
    spec = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
    if spec is None or spec.loader is None:
        message = "formulas.py"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules["formulas"] = module
    spec.loader.exec_module(module)
    return module


F = load_formulas()


def flat(m: list) -> list:
    """Flatten a matrix row by row."""
    return list(chain.from_iterable(m))


def uniform(w: Num, el: Num) -> list:
    """Fixed-end forces of a uniform load on the whole member."""
    return [
        mpf(0),
        -w * el / 2,
        -w * el * el / 12,
        mpf(0),
        -w * el / 2,
        w * el * el / 12,
    ]


def partial(w: Num, a: Num, b: Num, el: Num) -> list:
    """Fixed-end forces of a uniform load from a to b."""
    return F.fef_partial_uniform(w, a, b, el)[0]


def linear(*x: Num) -> list:
    """Fixed-end forces of a linear load."""
    return F.fef_linear(*x)[0]


def stiffness(*x: Num) -> list:
    """Return the local stiffness matrix as a flat list."""
    return flat(F.frame_local_stiffness_s(*x))


def frame_global(*x: Num) -> list:
    """Global stiffness of a plane frame member as a flat list (route S)."""
    return flat(F.frame_global_stiffness_s(x[0], x[1], x[2], (x[3], x[4]), (x[5], x[6])))


def truss_global(*x: Num) -> list:
    """Global stiffness of a truss bar as a flat list (route S)."""
    return flat(F.truss_global_stiffness_s(x[0], x[1], (x[2], x[3]), (x[4], x[5])))


def released_start(*x: Num) -> list:
    """Fixed-end forces condensed for the release code 1 (start hinge): length, then 6 forces."""
    return F.released_fixed_end_s(x[0], tuple(x[1:]), 1)


def section_forces(*x: Num) -> list:
    """Section forces: q (6), w, n, l, x."""
    return F.section_forces_s(tuple(x[:6]), x[6], x[7], x[8], x[9])


def section_deflection(*x: Num) -> list:
    """Section deflection: d (6), e, i, w, l, x."""
    return F.section_deflection_s(tuple(x[:6]), x[6], x[7], x[8], x[9], x[10])


# name -> (function of mpf inputs giving a flat list, test points)
CASES = {
    "fef_uniform": (uniform, [(-10.0, 4.0), (3.5, 7.25)]),
    "fef_partial_uniform": (partial, [(-10.0, 0.5, 2.0, 4.0), (6.0, 1.0, 3.5, 5.0)]),
    "fef_point": (F.fef_point_s, [(10.0, 1.5, 5.0), (-4.0, 3.0, 5.0)]),
    "fef_couple": (F.fef_couple_s, [(7.0, 1.5, 5.0), (-3.0, 4.0, 5.0)]),
    "fef_linear": (linear, [(2.0, 6.0, 1.0, 3.0, 5.0), (-1.0, 4.0, 0.5, 4.0, 6.0)]),
    "fef_axial_uniform": (F.fef_axial_uniform_s, [(-4.0, 5.0), (2.5, 3.0)]),
    "fef_axial_point": (F.fef_axial_point_s, [(10.0, 1.5, 5.0), (-2.0, 4.0, 5.0)]),
    "frame_local_stiffness": (
        stiffness,
        [(200.0, 0.01, 0.0002, 4.0), (70.0, 0.05, 0.001, 2.5)],
    ),
}

# Rust-only rows (the C forms of these functions come later), written to a second file.
SCOPE_CASES = {
    "frame_global_stiffness": (
        frame_global,
        [(200.0, 0.01, 0.0002, 0.0, 0.0, 3.0, 4.0), (70.0, 0.05, 0.001, 1.0, 2.0, 4.5, 3.5)],
    ),
    "truss_global_stiffness": (
        truss_global,
        [(200.0, 0.01, 0.0, 0.0, 3.0, 4.0), (70.0, 0.05, 1.0, 2.0, 4.5, 3.5)],
    ),
    "local_load": (
        lambda *x: F.local_load_s(x[0], x[1], (x[2], x[3]), (x[4], x[5])),
        [(1.0, -2.0, 0.0, 0.0, 3.0, 4.0), (3.0, 5.0, 1.0, 2.0, 4.5, 3.5)],
    ),
    "projected_load": (
        lambda *x: F.projected_load_s(x[0], (x[1], x[2]), (x[3], x[4])),
        [(-2.0, 0.0, 0.0, 3.0, 4.0), (5.0, 1.0, 2.0, 4.5, 3.5)],
    ),
    "released_fixed_end": (
        released_start,
        [(4.0, 0.0, -10.0, -13.3, 0.0, -10.0, 13.3), (6.0, 1.0, -4.0, -7.5, 2.0, -3.0, 5.5)],
    ),
    "section_forces": (
        section_forces,
        [
            (1.0, 2.0, -3.0, -1.0, 4.0, 5.0, 2.0, 1.0, 5.0, 1.5),
            (-2.0, 3.5, 1.0, 2.0, -1.5, 0.5, -1.0, 2.0, 6.0, 4.0),
        ],
    ),
    "section_deflection": (
        section_deflection,
        [
            (0.0, 0.001, 0.002, 0.0, 0.003, -0.002, 200.0, 0.0002, 2.0, 5.0, 1.5),
            (0.001, 0.0, 0.001, 0.002, 0.001, 0.0, 70.0, 0.001, -1.0, 6.0, 4.0),
        ],
    ),
}


def main() -> None:
    """Compute at 50 digits and write the file."""
    with mpmath.workdps(DPS):
        write()


def write() -> None:
    """Write the reference file and the Rust-only file."""
    target = sys.argv[1] if len(sys.argv) > 1 else "tests/data/uncertain_reference.tsv"
    write_cases(CASES, target)
    scope = target.replace("uncertain_reference", "uncertain_reference_scope")
    write_cases(SCOPE_CASES, scope)


def write_cases(cases: dict, target: str) -> None:
    """Write the rows of the cases to the target file."""
    out = ["# function\tinputs\toutput\tinput\tderivative (50 digits, mpmath)"]
    for name, (fn, points) in cases.items():
        for point in points:
            cache: dict = {}

            def vec(*x: Num, fn: Callable[..., list] = fn, cache: dict = cache) -> list:
                key = x
                if key not in cache:
                    cache[key] = fn(*x)
                return cache[key]

            base = [mpf(v) for v in point]
            n_out = len(vec(*base))
            for o in range(n_out):
                for i in range(len(point)):
                    orders = [1 if k == i else 0 for k in range(len(point))]
                    d = mpmath.diff(lambda *x, o=o: vec(*x)[o], base, orders, h=mpf(10) ** -15)
                    text = "0" if abs(d) < mpf(10) ** -30 else mp.nstr(d, 40)
                    out.append(f"{name}\t{','.join(repr(v) for v in point)}\t{o}\t{i}\t{text}")
    Path(target).write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
