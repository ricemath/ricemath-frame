"""Generate geometric stiffness data with independent quadrature and numpy routes."""

import argparse
import datetime as dt
import itertools
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
LOCAL = "frame_local_geometric_stiffness"
GLOBAL = "frame_global_geometric_stiffness"
Scalar = mp.mpf | np.float32 | np.float64


def closed(n: Scalar, length: Scalar) -> list[list[Scalar]]:
    """Evaluate the closed form, also the sequential-division float mirror."""
    base = n / 30
    q, g, h2 = 36 * (base / length), 3 * base, -(length * base)
    h = -4 * h2
    return [[q, g, -q, g], [g, h, -g, h2], [-q, -g, q, -g], [g, h2, -g, h]]


def transform(c: Scalar, s: Scalar) -> list[list[Scalar]]:
    """Map global coordinates to the four local bending coordinates."""
    return [[-s, c, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0],
            [0, 0, 0, -s, c, 0], [0, 0, 0, 0, 0, 1]]


def quadrature(n: mp.mpf, length: mp.mpf) -> mp.matrix:
    """Integrate derivatives of cubic Hermite functions at 100 digits."""
    def derivative(x: mp.mpf) -> list[mp.mpf]:
        return [6 * x * (x - 1) / length, 1 - 4 * x + 3 * x * x,
                6 * x * (1 - x) / length, 3 * x * x - 2 * x]

    return mp.matrix([
        [mp.quad(lambda x, i=i, j=j: n * length * derivative(x)[i] * derivative(x)[j], [0, 1])
         for j in range(4)] for i in range(4)])


def numpy_route(n: float, length: float) -> np.ndarray:
    """Multiply derivative polynomials and integrate their coefficients."""
    polynomials = [[0, -6 / length, 6 / length], [1, -4, 3],
                   [0, 6 / length, -6 / length], [0, -2, 3]]
    return np.array([[n * length * np.sum(
        np.polynomial.polynomial.polymul(a, b) / np.arange(1, 6)
    ) for b in polynomials] for a in polynomials])


def values(args: list[float], dtype: type) -> tuple:
    """Return O, S, X, scale, and the typed mirror for one call."""
    a = [dtype(v) for v in args]
    n = mp.mpf(float(a[0]))
    global_axes = len(a) > 2
    if global_axes:
        dx, dy = mp.mpf(float(a[3])) - float(a[1]), mp.mpf(float(a[4])) - float(a[2])
        length = mp.sqrt(dx * dx + dy * dy)
        t = mp.matrix(transform(dx / length, dy / length))
        fl = np.hypot(a[3] - a[1], a[4] - a[2])
        ft = np.array(transform((a[3] - a[1]) / fl, (a[4] - a[2]) / fl), dtype=dtype)
    else:
        length, fl = mp.mpf(float(a[1])), a[1]
        t = mp.matrix(transform(mp.mpf(1), mp.mpf(0)))
        ft = np.array(transform(dtype(1), dtype(0)), dtype=dtype)
    oracle = t.T * mp.matrix(closed(n, length)) * t
    with mp.workdps(100):
        exact_length = mp.sqrt(dx * dx + dy * dy) if global_axes else length
        st = mp.matrix(transform(dx / exact_length, dy / exact_length)) if global_axes else t
        second = st.T * quadrature(n, exact_length) * st
    scale = t.T.apply(abs) * mp.matrix(closed(n, length)).apply(abs) * t.apply(abs)
    xt = np.array(t.tolist(), dtype=float)
    x = xt.T @ numpy_route(float(n), float(length)) @ xt
    mirror = ft.T @ np.array(closed(a[0], fl), dtype=dtype) @ ft
    return oracle, second, x, scale, mirror


def generate(dtype: type, date: dt.date) -> None:
    """Write one precision, with upper triangles and four invalid-input rows."""
    lines = [f"# generator: tools/oracle/gen_geometric.py v1; date: {date}",
             (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}"),
             "# O: 60 digits; S: 100-digit quad(n N'^T N'); X: numpy polynomial integration",
             "# scale=sum(abs(terms)); k=least power of two >=4*mirror error/(eps*scale), >=16",
             "# function\targs\terror\to\tscale\tk\tx"]
    for function, args in [(LOCAL, [-1e3, 0.1]), (LOCAL, [2.5e4, 1e3]),
                           (GLOBAL, [2.5e4, 0, 0, float(mp.sqrt(3)), 1])]:
        oracle, second, x, scale, mirror = values(args, dtype)
        indices = range(6) if function == GLOBAL else [1, 2, 4, 5]
        for i, j in itertools.combinations_with_replacement(indices, 2):
            o, bound = oracle[i, j], scale[i, j]
            assert abs(o - second[i, j]) <= mp.mpf("1e-45") * bound
            assert abs(o - float(x[i, j])) <= mp.mpf("1e-9") * bound
            error = abs(mp.mpf(float(mirror[i, j])) - o) / (float(np.finfo(dtype).eps) * bound)
            k = 16
            while k < 4 * error:
                k *= 2
            encoded = ",".join([str(i * 6 + j), *(repr(float(dtype(v))) for v in args)])
            lines.append(f"{function}\t{encoded}\t-\t{mp.nstr(o, 62)}\t"
                         f"{mp.nstr(bound, 62)}\t{k}\t{float(x[i, j])!r}")
    for function, args, error in [(LOCAL, "0,nan,1", "n"), (LOCAL, "0,1,0", "l"),
                                  (GLOBAL, "0,1,nan,0,1,0", "start"),
                                  (GLOBAL, "0,1,0,0,0,0", "end")]:
        lines.append(f"{function}\t{args}\t{error}\t0\t0\t16\t0")
    ROOT.mkdir(exist_ok=True)
    suffix = "_f32" if dtype == np.float32 else ""
    (ROOT / f"geometric{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    options = parser.parse_args()
    mp.mp.dps = 60
    for precision in (np.float64, np.float32):
        generate(precision, options.date)
