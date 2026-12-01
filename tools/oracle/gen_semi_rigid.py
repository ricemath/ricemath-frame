"""Generate independent rotational spring references; never call the Rust crate."""
import argparse
import math
import platform
from importlib import import_module
from importlib.metadata import version
from pathlib import Path
from typing import Any

import numpy as np

mp = import_module("mpmath")
# Both arbitrary-precision mpmath values and NumPy scalars use this arithmetic.
Scalar = Any


def matrix(e: Scalar, a: Scalar, i: Scalar, length: Scalar) -> list[list[Scalar]]:
    """Build the uncondensed member matrix from mechanics."""
    p, c = e * (a / length), e * (i / length)
    q, g, h, j = 12 * c / length / length, 6 * c / length, 4 * c, 2 * c
    return [[p, 0, 0, -p, 0, 0], [0, q, g, 0, -q, g], [0, g, h, 0, -g, j],
            [-p, 0, 0, p, 0, 0], [0, -q, -g, 0, q, -g], [0, g, j, 0, -g, h]]
def reference(args: list[str]) -> tuple[list[Scalar], list[Scalar], list[np.float64]]:
    """Return route O, route S, route X, and the defining-term scales."""
    e, a, i, length, k1, k2 = map(mp.mpf, args)
    k = mp.matrix(matrix(e, a, i, length))
    b = mp.matrix([[k[r, 2], k[r, 5]] for r in range(6)])
    c = e * i / length
    d, h, v = 4 * c + k1, 2 * c, 4 * c + k2
    inv = mp.matrix([[v, -h], [-h, d]]) / (d * v - h * h)
    f = mp.matrix([0, -6, -1, 0, -6, 1])
    fr = mp.matrix([f[2], f[5]])
    o = list(k - b * inv * b.T) + list(f - b * inv * fr)
    scale = list(k.apply(abs) + b.apply(abs) * (inv * b.T).apply(abs))
    scale += list(f.apply(abs) + b.apply(abs) * (inv * fr).apply(abs))
    rotation = mp.matrix([[d, h], [h, v]])
    with mp.workdps(100):
        s = list(k - b * rotation**-1 * b.T) + list(f - b * mp.lu_solve(rotation, fr))
    bk, bb, rr, ff = (np.array(t.tolist(), dtype=np.float64) for t in (k, b, rotation, f))
    x = list((bk - bb @ np.linalg.solve(rr, bb.T)).flat)
    x += list((ff - bb @ np.linalg.solve(rr, ff[[2, 5]])).flat)
    assert all(abs(t-u) <= mp.mpf("1e-45")*max(z, 1)
               for t, u, z in zip(o, s, scale, strict=True))
    return o, scale, x
def mirror(args: list[str], dtype: type[np.float64] | type[np.float32]) -> list[np.floating]:
    """Evaluate the documented two by two inverse in the target precision."""
    e, a, i, length, k1, k2 = map(dtype, args)
    k = np.array(matrix(e, a, i, length), dtype=dtype)
    c = e * (i / length)
    h, d, v = dtype(2) * c, dtype(4) * c + k1, dtype(4) * c + k2
    t = dtype(1) - (h / d) * (h / v)
    p, q, r = (dtype(1) / d) / t, -((h / d) / v) / t, (dtype(1) / v) / t
    result = [k[x, y] - (k[x, 2] * (p * k[y, 2] + q * k[y, 5])
              + k[x, 5] * (q * k[y, 2] + r * k[y, 5])) for x in range(6) for y in range(6)]
    f = np.array([0, -6, -1, 0, -6, 1], dtype=dtype)
    u, w = p * f[2] + q * f[5], q * f[2] + r * f[5]
    return result + [f[j] - (k[j, 2] * u + k[j, 5] * w) for j in range(6)]
def generate(date: str, dtype: type[np.float64] | type[np.float32]) -> None:
    """Write one precision, with bounds measured only from the float mirror."""
    header = (f"# gen_semi_rigid.py/1 Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {version('scipy')}; {date}; "
              "# scale=sum |terms|; k=least power of 2 >=4*mirror error/(eps*scale), >=16; "
              "# function\\targs (entry then signature arguments)\\terror\\to\\tscale\\tk\\tx\n")
    rows = []
    for springs in (("8", "8000"), ("0.008", "8e12")):
        args = ["8", "2", "1", "1", *springs]
        o, scales, x = reference(args)
        m = mirror(args, dtype)
        for j in [r * 6 + s for r in range(6) for s in range(r, 6)] + list(range(36, 42)):
            function = "spring_local_stiffness" if j < 36 else "spring_fixed_end"
            inputs = args if j < 36 else [args[0], *args[2:], "0", "-6", "-1", "0", "-6", "1"]
            entry = j if j < 36 else j - 36
            scale = max(scales[j], mp.mpf("1e-300"))
            error = float(abs(mp.mpf(float(m[j])) - o[j]) / (np.finfo(dtype).eps * scale))
            bound = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            assert abs(mp.mpf(float(x[j])) - o[j]) <= mp.mpf("1e-9") * scale
            text = " ".join(inputs)
            rows.append(f"{function}\t{entry} {text}\t-\t{mp.nstr(o[j], 25)}\t"
                        f"{mp.nstr(scale, 25)}\t{bound}\t{x[j]:.17g}")
    for index, value, name in ((0, "0", "e"), (1, "nan", "a"), (2, "-1", "i"),
                               (3, "0", "l"), (4, "-1", "k1"), (5, "inf", "k2")):
        args = ["8", "2", "1", "1", "8", "8000"]
        args[index] = value
        rows.append(f"spring_local_stiffness\t0 {' '.join(args)}\t{name}\t0\t1\t16\t0")
    suffix = "_f32" if dtype == np.float32 else ""
    path = Path(__file__).resolve().parents[2] / "tests" / "data"
    path.mkdir(exist_ok=True)
    (path / f"semi_rigid{suffix}.tsv").write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(parser.parse_args().date, precision)
