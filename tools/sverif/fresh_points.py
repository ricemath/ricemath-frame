"""Fresh oracle points for SVERIF-2 (route O). Writes tests/sverif/generated/fresh_points.tsv.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

Inputs come from a fixed linear congruential sequence, are rounded to float32 first (so the
f32 and f64 tests use the same exact input), and are dropped when they equal a fixture row.
The oracle is tools/oracle/formulas.py (read only). No reference value is typed here.
"""

from __future__ import annotations

import importlib
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
f = importlib.import_module("formulas")
mpmath = importlib.import_module("mpmath")

DATE = "2026-12-06"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
EDGE = 2.0**-12


class Seq:
    """A fixed linear congruential sequence of uniform draws."""

    def __init__(self, seed: int) -> None:
        """Start the sequence at `seed`."""
        self.state = seed

    def uniform(self, lo: float, hi: float) -> float:
        """Return the next draw in [lo, hi)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return lo + (hi - lo) * (self.state >> 11) / 2**53


def r32(v: float) -> float:
    """Round to float32 (a value outside its range stays as it is)."""
    try:
        return struct.unpack("<f", struct.pack("<f", v))[0]
    except OverflowError:
        return v


def fixture_inputs() -> set:
    """Return the (function, inputs) pairs of tests/fixtures/, as f64 and as f32."""
    seen = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            args = [float(a) for a in c[1].split(",")]
            seen.add((c[0], tuple(r32(a) for a in args[1:])))
            seen.add((c[0], tuple(args[1:])))
    return seen


def draws(g: Seq) -> list:
    """Return (function, inputs) for each fresh point."""
    pts = []
    for _ in range(4):
        e, a, i = r32(g.uniform(1e3, 3e8)), r32(g.uniform(1e-3, 0.1)), r32(g.uniform(1e-6, 1e-3))
        pts.append(("frame_local_stiffness", (e, a, i, r32(g.uniform(0.5, 9.0)))))
        pts.append(("frame_local_stiffness", (e, a, i, r32(g.uniform(1e-3, 2e-3)))))
    for _ in range(4):
        ln = r32(g.uniform(1.0, 12.0))
        pts.append(("fef_uniform", (r32(g.uniform(-30, 30)), ln)))
        w = r32(g.uniform(-30, 30))
        lo, hi = r32(g.uniform(0.0, 0.4) * ln), r32(g.uniform(0.6, 1.0) * ln)
        pts.append(("fef_partial_uniform", (w, lo, hi, ln)))
        pts.append(("fef_partial_uniform", (w, 0.0, ln, ln)))
        pts.append(("fef_partial_uniform", (w, r32(ln * EDGE), r32(ln * (1 - EDGE)), ln)))
        p = r32(g.uniform(-50, 50))
        for a in (r32(ln * g.uniform(0.2, 0.8)), 0.0, ln, r32(ln * EDGE), r32(ln * (1 - EDGE))):
            pts.append(("fef_point", (p, a, ln)))
            pts.append(("fef_couple", (p, a, ln)))
        # a on each side of the sign change of the couple end moment (a = ln / 3)
        pts.extend(("fef_couple", (p, r32(ln * t), ln)) for t in (0.32, 0.34))
    for _ in range(4):
        ln = r32(g.uniform(1.0, 12.0))
        q = tuple(r32(g.uniform(-40, 40)) for _ in range(6))
        w, n = r32(g.uniform(-20, 20)), r32(g.uniform(-5, 5))
        xs = (r32(ln * g.uniform(0.1, 0.9)), 0.0, ln, r32(ln * 2.0**-14), r32(ln * (1 - 2.0**-14)))
        pts.extend(("section_forces", (*q, w, n, ln, x)) for x in xs)
    return pts


def flat(m: list) -> list:
    """Flatten a matrix."""
    return [v for row in m for v in row]


def oracle(fn: str, a: tuple) -> tuple:
    """Return the flat (values, scales) lists from the oracle."""
    if fn == "section_forces":
        return f.section_forces(a[:6], *a[6:])
    vals, sc = getattr(f, fn)(*a)
    if fn == "frame_local_stiffness":
        return flat(vals), flat(sc)
    return vals, sc


def main() -> None:
    """Write the points file."""
    args = sys.argv[1:]
    if "--upstream-src" in args:
        sys.stderr.write("SKIPPED: no upstream adapter; the upstream column stays '-'\n")
    fixtures = fixture_inputs()
    version = mpmath.__version__
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {version} upstream none"
    lines = [
        head,
        "# columns: function, output entry, inputs (exact float32 values), oracle, scale, upstream",
        "function\tindex\targs\to\tscale\tupstream",
    ]
    kept = set()
    for fn, a in draws(Seq(20261206)):
        if (fn, a) in fixtures or (fn, a) in kept:
            continue
        kept.add((fn, a))
        vals, sc = oracle(fn, a)
        text = ",".join(repr(x) for x in a)
        for idx, (v, s) in enumerate(zip(vals, sc, strict=True)):
            lines.append(f"{fn}\t{idx}\t{text}\t{mpmath.nstr(v, 17)}\t{mpmath.nstr(s, 17)}\t-")
    OUT.write_text("\n".join(lines) + "\n")
    sys.stdout.write(f"{len(lines) - 3} rows\n")


if __name__ == "__main__":
    main()
