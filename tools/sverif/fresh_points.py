"""Fresh oracle points for SVERIF-2 (route O). Writes tests/sverif/generated/fresh_points.tsv.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

Inputs are drawn with a fixed seed, rounded to float32 first (so the f32 and f64 tests
use the same exact input), and dropped when they equal a row of tests/fixtures/.
The oracle is tools/oracle/formulas.py (read only). No reference value is typed here.
"""

from __future__ import annotations

import importlib
import random
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
f = importlib.import_module("formulas")
mpmath = importlib.import_module("mpmath")

DATE = "2026-12-06"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"


def r32(v: float) -> float:
    try:
        return struct.unpack("<f", struct.pack("<f", v))[0]
    except OverflowError:
        return v


def fixture_inputs() -> set:
    seen = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith("#") or line.startswith("function"):
                continue
            c = line.split("\t")
            args = [float(a) for a in c[1].split(",")]
            seen.add((c[0], tuple(r32(a) for a in args[1:])))
            seen.add((c[0], tuple(args[1:])))
    return seen


def draws(rng: random.Random) -> list:
    """(function, inputs, oracle call) for each fresh point."""
    pts = []
    for _ in range(4):
        e, a, i = (
            r32(rng.uniform(1e3, 3e8)),
            r32(rng.uniform(1e-3, 0.1)),
            r32(rng.uniform(1e-6, 1e-3)),
        )
        for ln in (r32(rng.uniform(0.5, 9.0)), r32(rng.uniform(1e-3, 2e-3))):
            pts.append(("frame_local_stiffness", (e, a, i, ln)))
    for _ in range(4):
        ln = r32(rng.uniform(1.0, 12.0))
        pts.append(("fef_uniform", (r32(rng.uniform(-30, 30)), ln)))
        w = r32(rng.uniform(-30, 30))
        lo = r32(rng.uniform(0.0, 0.4) * ln)
        hi = r32(rng.uniform(0.6, 1.0) * ln)
        pts.append(("fef_partial_uniform", (w, lo, hi, ln)))
        pts.append(("fef_partial_uniform", (w, 0.0, ln, ln)))
        pts.append(("fef_partial_uniform", (w, r32(ln * 2.0**-12), r32(ln * (1 - 2.0**-12)), ln)))
        p = r32(rng.uniform(-50, 50))
        for a in (
            r32(ln * rng.uniform(0.2, 0.8)),
            0.0,
            ln,
            r32(ln * 2.0**-12),
            r32(ln * (1 - 2.0**-12)),
        ):
            pts.append(("fef_point", (p, a, ln)))
            pts.append(("fef_couple", (p, a, ln)))
    for _ in range(4):
        ln = r32(rng.uniform(1.0, 12.0))
        q = tuple(r32(rng.uniform(-40, 40)) for _ in range(6))
        w, n = r32(rng.uniform(-20, 20)), r32(rng.uniform(-5, 5))
        for x in (
            r32(ln * rng.uniform(0.1, 0.9)),
            0.0,
            ln,
            r32(ln * 2.0**-14),
            r32(ln * (1 - 2.0**-14)),
        ):
            pts.append(("section_forces", q + (w, n, ln, x)))
    return pts


def oracle(fn: str, a: tuple):
    """Returns (values, scales) flat lists from the oracle."""
    if fn == "section_forces":
        return f.section_forces(a[:6], *a[6:])
    vals, sc = getattr(f, fn)(*a)
    if fn == "frame_local_stiffness":
        flat = lambda m: [v for row in m for v in row]
        return flat(vals), flat(sc)
    return vals, sc


def main() -> None:
    args = sys.argv[1:]
    upstream = "none"
    if "--upstream-src" in args:
        path = args[args.index("--upstream-src") + 1]
        if (Path(path) / "PKG-INFO").exists() or Path(path).is_dir():
            sys.stderr.write("SKIPPED: no upstream adapter; upstream column stays '-'\n")
    fixtures = fixture_inputs()
    rng = random.Random(20261206)
    lines = [
        f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mpmath.__version__} upstream {upstream}",
        "# columns: function, index of the output entry, inputs (exact float32 values), oracle (17 digits), scale, upstream (- = none)",
        "function\tindex\targs\to\tscale\tupstream",
    ]
    kept = set()
    for fn, a in draws(rng):
        if (fn, a) in fixtures or (fn, a) in kept:
            continue
        kept.add((fn, a))
        vals, sc = oracle(fn, a)
        for idx, (v, s) in enumerate(zip(vals, sc)):
            lines.append(
                f"{fn}\t{idx}\t{','.join(repr(x) for x in a)}\t{mpmath.nstr(v, 17)}\t{mpmath.nstr(s, 17)}\t-"
            )
    OUT.write_text("\n".join(lines) + "\n")
    print(len(lines) - 3, "rows")


if __name__ == "__main__":
    main()
