"""Writes docs/uncertainty-scope.md: every public function, in scope or not for uncertain numbers.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
Needs mpmath. The seam numbers are calculated at 50 digits with formulas written here from the
doc comments of src/diagram.rs (no call into the crate). The limits are the input rules read
from the doc comments of src/.
"""

import re
from collections.abc import Callable
from pathlib import Path
from typing import Any

from mpmath import diff, mp, quad
from mpmath import mpf as num

mp.dps = 50
mpf = Any  # type name for the annotations; `num` builds the numbers
ROOT = Path(__file__).resolve().parents[2]
RULE_TOL = num("1e-4")  # corner when step <= 1 % of std_dev; std_dev = 1 % of the result

Fn = Callable[[mpf], mpf]
Row = tuple[str, str, mpf, mpf | None, mpf, mpf]
Func = tuple[str, str, str, str]

Q = [num(1), num(2), num(-3), num(-1), num(4), num(5)]
LEN, POS, LOAD, COUPLE = num(5), num(3) / 2, num(10), num(7)
EI = num(100)
W1, W2, LA, LB = num(2), num(6), num(1), num(3)


def doc_above(lines: list[str], n: int) -> str:
    """Join the doc comment lines that sit above line n."""
    doc: list[str] = []
    j = n - 1
    while j >= 0 and lines[j].strip().startswith(("///", "#[")):
        if lines[j].strip().startswith("///"):
            doc.insert(0, lines[j].strip()[3:].strip())
        j -= 1
    return " ".join(doc)


def signature_at(lines: list[str], n: int) -> str:
    """Read the signature that starts at line n, up to its brace or semicolon."""
    sig = lines[n].strip()
    k = n
    while "{" not in sig and not sig.endswith(";") and k + 1 < len(lines):
        k += 1
        sig += " " + lines[k].strip()
    return " ".join(sig.split("{")[0].split())


def public_functions() -> list[Func]:
    """List (file, name, signature, doc) of each public function in src/."""
    out: list[Func] = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        for n, line in enumerate(lines):
            if not line.strip().startswith(("pub fn ", "pub const fn ")):
                continue
            sig = signature_at(lines, n)
            found = re.search(r"fn (\w+)", sig)
            if found:
                out.append((rel, found.group(1), sig, doc_above(lines, n)))
    return out


def classify(rel: str, sig: str) -> tuple[bool, str]:
    """Return (in scope, reason when not in scope)."""
    head = sig.partition("(")[0]
    ret = sig.rpartition("->")[2]
    checks = [
        ("/batch" in rel or rel.endswith("batch.rs"), "batch function (arrays of lanes)"),
        ("/simd" in rel, "SIMD kernel"),
        (
            "&self" in sig,
            "helper: method of a model type (integer or check result)",
        ),
        (
            any(key in sig for key in ("&[", "&mut", "&Frame", "&Truss", "&Frame3")),
            "takes arrays or a model by reference (and writes arrays)",
        ),
        ("fn(" in sig or "impl Fn" in sig, "takes a callback"),
        ("<T" not in head, "exact and integer function (no real argument)"),
        ("Result<()" in ret, "helper: returns no number"),
    ]
    for hit, reason in checks:
        if hit:
            return False, reason
    return True, ""


def limits(doc: str) -> str:
    """Read the input rules from a doc comment."""
    found = re.search(r"Input rules[^.]*?:(.*?)(?:\s#|$)", doc)
    text = found.group(1).strip() if found else ""
    if not text:
        found = re.search(r"(Use [^.]*\.)", doc)
        text = found.group(1) if found else "see the doc comment of the function"
    return text.replace("|", "/")[:400]


# ---------------- seams, mpmath at 50 digits ----------------
def shape(length: mpf, x: mpf) -> list[mpf]:
    """Hermite shape functions at x."""
    xi = x / length
    return [
        1 - 3 * xi**2 + 2 * xi**3,
        length * (xi - 2 * xi**2 + xi**3),
        3 * xi**2 - 2 * xi**3,
        length * (-(xi**2) + xi**3),
    ]


def fef_from(load: Fn, length: mpf, a: mpf, b: mpf) -> list[mpf]:
    """Fixed-end forces as minus the work-equivalent end loads (Hermite shapes)."""

    def part(k: int) -> mpf:
        return -quad(lambda x: load(x) * shape(length, x)[k], [a, b])

    return [0, part(0), part(1), 0, part(2), part(3)]


def moment_integral(q: list[mpf], x: mpf) -> mpf:
    """Double integral of the end-force term."""
    return x * x * (-q[2] / 2 + q[1] * x / 6)


def verdict(step: mpf, scale: mpf) -> str:
    """Apply the corner or jump rule."""
    return "corner" if abs(step) <= RULE_TOL * scale else "jump"


def fmt(v: mpf) -> str:
    """Format a number with 12 digits."""
    return str(mp.nstr(v, 12))


def rows_point() -> list[Row]:
    """Seams of section_forces_point at x = a."""
    pairs = (
        ("V", lambda _x: Q[1], lambda _x: Q[1] + LOAD),
        (
            "M",
            lambda x: x * Q[1] - Q[2],
            lambda x: x * Q[1] - Q[2] + LOAD * (x - POS),
        ),
    )
    return [
        (
            "section_forces_point",
            f"x = a, {nm}",
            fr(POS) - fl(POS),
            diff(fl, POS),
            diff(fr, POS),
            max(abs(fl(POS)), abs(fr(POS))),
        )
        for nm, fl, fr in pairs
    ]


def rows_couple() -> list[Row]:
    """Seam of section_forces_couple at x = a: M drops by the couple."""

    def cl(x: mpf) -> mpf:
        return x * Q[1] - Q[2]

    def cr(x: mpf) -> mpf:
        return x * Q[1] - Q[2] - COUPLE

    return [
        (
            "section_forces_couple",
            "x = a, M",
            cr(POS) - cl(POS),
            diff(cl, POS),
            diff(cr, POS),
            max(abs(cl(POS)), abs(cr(POS))),
        )
    ]


def lin(t_of: Fn, x: mpf) -> tuple[mpf, mpf]:
    """Shear and moment of the linear load for a loaded length t_of(x)."""
    t = t_of(x)
    wx = W1 + (W2 - W1) * t / (LB - LA)
    r = t * (W1 + wx) / 2
    mw = t * t * (2 * W1 + wx) / 6 + (x - LA - t) * r
    return Q[1] + r, x * Q[1] - Q[2] + mw


def rows_linear() -> list[Row]:
    """Seams of section_forces_linear at x = a and x = b."""
    pieces: list[Fn] = [lambda _x: num(0), lambda x: x - LA, lambda _x: LB - LA]
    rows: list[Row] = []
    for at, (i0, i1) in ((LA, (0, 1)), (LB, (1, 2))):
        for k, nm in ((0, "V"), (1, "M")):

            def f0(x: mpf, i0: int = i0, k: int = k) -> mpf:
                return lin(pieces[i0], x)[k]

            def f1(x: mpf, i1: int = i1, k: int = k) -> mpf:
                return lin(pieces[i1], x)[k]

            where = "x = a" if at == LA else "x = b"
            rows.append(
                (
                    "section_forces_linear",
                    f"{where}, {nm}",
                    f1(at) - f0(at),
                    diff(f0, at),
                    diff(f1, at),
                    max(abs(f0(at)), abs(f1(at)), num(1)),
                )
            )
    return rows


def point_end_forces() -> list[mpf]:
    """End forces of the point load."""
    shp = shape(LEN, POS)
    return [0, -LOAD * shp[0], -LOAD * shp[1], 0, -LOAD * shp[2], -LOAD * shp[3]]


def deflection_curves() -> list[tuple[str, Fn]]:
    """Build the deflection curves of the point, couple and linear loads, with the load term."""
    qp = point_end_forces()

    def cp(x: mpf) -> mpf:
        step = 1 if x > POS else 0
        return (moment_integral(qp, x) + LOAD * (x - POS) ** 3 / 6 * step) / EI

    d = [diff(lambda y, k=k: shape(LEN, y)[k], POS) for k in range(4)]
    qc = [0, -COUPLE * d[0], -COUPLE * d[1], 0, -COUPLE * d[2], -COUPLE * d[3]]

    def ccr(x: mpf) -> mpf:
        step = 1 if x > POS else 0
        return (moment_integral(qc, x) - COUPLE * (x - POS) ** 2 / 2 * step) / EI

    ql = fef_from(lambda x: W1 + (W2 - W1) * (x - LA) / (LB - LA), LEN, LA, LB)
    sl = (W2 - W1) / (LB - LA)

    def clr(x: mpf) -> mpf:
        za = x - LA if x > LA else num(0)
        zb = x - LB if x > LB else num(0)
        ld = za**4 * (W1 / 24 + sl * za / 120) - zb**4 * (W2 / 24 + sl * zb / 120)
        return (moment_integral(ql, x) + ld) / EI

    return [
        ("section_deflection_point", cp),
        ("section_deflection_couple", ccr),
        ("section_deflection_linear", clr),
    ]


def rows_deflection() -> list[Row]:
    """Seams of the section_deflection functions at both ends and at the point load."""
    rows: list[Row] = []
    zero = num(0)
    for nm, f in deflection_curves():
        scale = abs(f(LEN / 2))
        end = "x = l, v (load term dropped at the end)"
        start = "x = 0, v (load term dropped at the start)"
        rows.extend(
            (
                (nm, end, -f(LEN), None, diff(f, LEN), scale),
                (nm, start, -f(zero), None, diff(f, zero), scale),
            )
        )
    qp = point_end_forces()

    def f0(x: mpf) -> mpf:
        return moment_integral(qp, x) / EI

    def f1(x: mpf) -> mpf:
        return (moment_integral(qp, x) + LOAD * (x - POS) ** 3 / 6) / EI

    rows.append(
        (
            "section_deflection_point",
            "x = a, v (cubic term starts)",
            f1(POS) - f0(POS),
            diff(f0, POS),
            diff(f1, POS),
            abs(f1(LEN / 2)),
        )
    )
    return rows


def seam_rows() -> list[Row]:
    """All seam rows, in table order."""
    return rows_point() + rows_couple() + rows_linear() + rows_deflection()


NOTE_NONE = (
    "none found in src/: one formula inside the input limits "
    "(the limits are errors, not seams)."
)
NOTE_DISCRETE = {
    "released_local_stiffness": (
        "regime chosen by the `Release` value (4 cases), not by a real input: "
        "no step on a continuous input; the 4 matrices differ by design."
    ),
    "released_fixed_end": "regime chosen by the `Release` value (4 cases), not by a real input.",
    "timoshenko_local_stiffness": "none found in src/: one formula for every positive input.",
    "amplify_p_delta_af": (
        "domain limit `p < p_cr`: the factor 1/(1 - p/p_cr) grows without bound near the "
        "limit; an error above it. Not a seam."
    ),
    "rotation": (
        "domain limit: the up vector must not be parallel to the member axis "
        "(error, `height > 64 eps size`). Not a seam."
    ),
    "inclined_rotation": (
        "domain limit: `abs(cos^2 + sin^2 - 1) <= tolerance` (error). Not a seam."
    ),
}

INTRO = [
    "# Uncertain numbers: scope of the public functions",
    "",
    "This page is made by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.",
    "",
    ("In scope: a function that takes real numbers (f64 or f32) and returns a number or a small "
    "record of"),
    ("numbers. Not in scope: exact and integer functions, functions that take arrays or "
    "callbacks, batch and"),
    "SIMD functions, and helpers.",
    "",
    ("A seam is a place where the formula, a table row, a clamp or a regime changes. Rule: at a "
    "seam the"),
    ("result is a **corner** when the step of the value is at most 1 % of the std_dev that the "
    "caller can"),
    ("expect, and a **jump** otherwise. A typical std_dev here is 1 % of the result (a relative "
    "standard"),
    ("uncertainty of 1 %), so the step limit is 1e-4 of the result. The step and the slopes "
    "(derivative with"),
    ("respect to `x`, left and right of the seam) are calculated with mpmath at 50 digits, from "
    "formulas"),
    ("that do not call the crate. Test numbers: `q = [1, 2, -3, -1, 4, 5]`, `l = 5`, `a = 1.5`, "
    "`p = 10`,"),
    "`m = 7`, linear load `w1 = 2`, `w2 = 6` from 1 to 3, `e*i = 100`.",
    "",
    "## Public functions",
    "",
    "| File | Function | Scope | Limits (input rules) or reason | Seams |",
    "|---|---|---|---|---|",
]

OUTRO = [
    "",
    "A `corner` row with a step of 0 has a continuous value and a slope that changes (or a higher",
    ("derivative that changes). For the `section_deflection_*` rows the slope column is the "
    "slope of the load"),
    ("term at the seam (the dropped term), and the left slope is n/a. A `jump` row needs a rule "
    "in the uncertain-number layer: the result has"),
    "no valid linear propagation across that point.",
    "",
]


def function_rows(funcs: list[Func], seamed: set[str]) -> list[str]:
    """Table rows of the public functions."""
    out: list[str] = []
    for rel, name, sig, doc in funcs:
        ok, reason = classify(rel, sig)
        if not ok:
            out.append(f"| `{rel}` | `{name}` | not in scope | {reason} | none |")
            continue
        seam = "see the seam table" if name in seamed else NOTE_DISCRETE.get(name, NOTE_NONE)
        out.append(f"| `{rel}` | `{name}` | in scope | {limits(doc)} | {seam} |")
    return out


def seam_lines(seams: list[Row]) -> list[str]:
    """Table rows of the seams."""
    out = [
        "",
        "## Seam table",
        "",
        "| Function | Seam | Step of the value | Slope left | Slope right | Result |",
        "|---|---|---:|---:|---:|---|",
    ]
    for name, where, step, slope_l, slope_r, scale in seams:
        left = "n/a" if slope_l is None else fmt(slope_l)
        out.append(
            f"| `{name}` | {where} | {fmt(step)} | {left} | {fmt(slope_r)} "
            f"| {verdict(step, scale)} |"
        )
    return out


def main() -> None:
    """Write the page."""
    seams = seam_rows()
    out = INTRO + function_rows(public_functions(), {row[0] for row in seams})
    out += seam_lines(seams) + OUTRO
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(out), encoding="utf-8")


main()
