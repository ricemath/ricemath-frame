"""Writes docs/uncertainty-scope.md: every public function, in scope or not for uncertain numbers.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
Needs mpmath. The seam numbers are calculated at 50 digits with formulas written here from the
doc comments of src/diagram.rs (no call into the crate). The limits are the input rules read
from the doc comments of src/.
"""

import re
from pathlib import Path

from mpmath import mp, mpf, diff, quad

mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
RULE_TOL = mpf("1e-4")  # corner when step <= 1 % of std_dev; std_dev = 1 % of the result


def public_functions():
    out = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text().splitlines()
        for n, line in enumerate(lines):
            t = line.strip()
            if not (t.startswith("pub fn ") or t.startswith("pub const fn ")):
                continue
            sig = t
            k = n
            while "{" not in sig and not sig.endswith(";") and k + 1 < len(lines):
                k += 1
                sig += " " + lines[k].strip()
            sig = " ".join(sig.split("{")[0].split())
            doc = []
            j = n - 1
            while j >= 0 and (
                lines[j].strip().startswith("///") or lines[j].strip().startswith("#[")
            ):
                if lines[j].strip().startswith("///"):
                    doc.insert(0, lines[j].strip()[3:].strip())
                j -= 1
            out.append((rel, re.search(r"fn (\w+)", sig).group(1), sig, " ".join(doc)))
    return out


def classify(rel, name, sig, doc):
    args = sig[sig.index("(") + 1 : sig.rindex(")") if ")" in sig else None]
    if "/batch" in rel or rel.endswith("batch.rs"):
        return False, "batch function (arrays of lanes)"
    if "/simd" in rel:
        return False, "SIMD kernel"
    if "&self" in sig:
        return False, "helper: method of a model type (integer or check result)"
    if "&[" in sig or "&mut" in sig or "&Frame" in sig or "&Truss" in sig or "&Frame3" in sig:
        return False, "takes arrays or a model by reference (and writes arrays)"
    if "fn(" in sig or "impl Fn" in sig:
        return False, "takes a callback"
    if "<T" not in sig.split("(")[0]:
        return False, "exact and integer function (no real argument)"
    ret = sig.split("->")[-1]
    if "Result<()" in ret:
        return False, "helper: returns no number"
    return True, ""


def limits(doc):
    m = re.search(r"Input rules[^.]*?:(.*?)(?:\s#|$)", doc)
    text = m.group(1).strip() if m else ""
    if not text:
        m = re.search(r"(Use [^.]*\.)", doc)
        text = m.group(1) if m else "see the doc comment of the function"
    return text.replace("|", "/")[:400]


# ---------------- seams, mpmath at 50 digits ----------------
def shape(l, x):
    xi = x / l
    return [
        1 - 3 * xi**2 + 2 * xi**3,
        l * (xi - 2 * xi**2 + xi**3),
        3 * xi**2 - 2 * xi**3,
        l * (-(xi**2) + xi**3),
    ]


def fef_from(load, l, a, b):
    """Fixed-end forces as minus the work-equivalent end loads (Hermite shapes)."""
    return [
        0,
        -quad(lambda x: load(x) * shape(l, x)[0], [a, b]),
        -quad(lambda x: load(x) * shape(l, x)[1], [a, b]),
        0,
        -quad(lambda x: load(x) * shape(l, x)[2], [a, b]),
        -quad(lambda x: load(x) * shape(l, x)[3], [a, b]),
    ]


def moment_integral(q, x):
    return x * x * (-q[2] / 2 + q[1] * x / 6)


def verdict(step, scale):
    return "corner" if abs(step) <= RULE_TOL * scale else "jump"


def fmt(v):
    return mp.nstr(v, 12)


def seam_rows():
    rows = []
    q = [mpf(1), mpf(2), mpf(-3), mpf(-1), mpf(4), mpf(5)]
    l, a, b, p, m = mpf(5), mpf(3) / 2, mpf(3), mpf(10), mpf(7)
    # section_forces_point at x = a.
    vl = lambda x: q[1]
    vr = lambda x: q[1] + p
    ml = lambda x: x * q[1] - q[2]
    mr = lambda x: x * q[1] - q[2] + p * (x - a)
    for nm, fl, fr in (("V", vl, vr), ("M", ml, mr)):
        rows.append(
            (
                "section_forces_point",
                f"x = a, {nm}",
                fr(a) - fl(a),
                diff(fl, a),
                diff(fr, a),
                max(abs(fl(a)), abs(fr(a))),
            )
        )
    # section_forces_couple at x = a: M drops by m.
    cl = lambda x: x * q[1] - q[2]
    cr = lambda x: x * q[1] - q[2] - m
    rows.append(
        (
            "section_forces_couple",
            "x = a, M",
            cr(a) - cl(a),
            diff(cl, a),
            diff(cr, a),
            max(abs(cl(a)), abs(cr(a))),
        )
    )
    # section_forces_linear at x = a and x = b, w1 = 2, w2 = 6, a = 1, b = 3.
    w1, w2, la, lb = mpf(2), mpf(6), mpf(1), mpf(3)

    def lin(t_of, x):
        t = t_of(x)
        wx = w1 + (w2 - w1) * t / (lb - la)
        r = t * (w1 + wx) / 2
        mw = t * t * (2 * w1 + wx) / 6 + (x - la - t) * r
        return q[1] + r, x * q[1] - q[2] + mw

    pieces = [lambda x: mpf(0), lambda x: x - la, lambda x: lb - la]
    for at, (i0, i1) in ((la, (0, 1)), (lb, (1, 2))):
        for k, nm in ((0, "V"), (1, "M")):
            f0 = lambda x, i0=i0, k=k: lin(pieces[i0], x)[k]
            f1 = lambda x, i1=i1, k=k: lin(pieces[i1], x)[k]
            where = "x = a" if at == la else "x = b"
            rows.append(
                (
                    "section_forces_linear",
                    f"{where}, {nm}",
                    f1(at) - f0(at),
                    diff(f0, at),
                    diff(f1, at),
                    max(abs(f0(at)), abs(f1(at)), mpf(1)),
                )
            )
    # section_deflection_*: the load term is added for 0 < x < l only; the end value x = l has no term.
    ei = mpf(100)
    la_, lb_ = mpf(1), mpf(3)
    qp = [0, 0, 0, 0, 0, 0]
    # point load p at a
    shp = shape(l, a)
    qp = [0, -p * shp[0], -p * shp[1], 0, -p * shp[2], -p * shp[3]]
    cp = lambda x: (moment_integral(qp, x) + p * (x - a) ** 3 / 6 * (1 if x > a else 0)) / ei
    cpr = lambda x: (moment_integral(qp, x) + p * (x - a) ** 3 / 6) / ei
    # couple m at a (derivative shapes)
    dsh = lambda x: [diff(lambda y: shape(l, y)[k], x) for k in range(4)]
    d = dsh(a)
    qc = [0, -m * d[0], -m * d[1], 0, -m * d[2], -m * d[3]]
    ccr = lambda x: (moment_integral(qc, x) - m * (x - a) ** 2 / 2 * (1 if x > a else 0)) / ei
    # linear load
    ql = fef_from(lambda x: w1 + (w2 - w1) * (x - la_) / (lb_ - la_), l, la_, lb_)
    sl = (w2 - w1) / (lb_ - la_)

    def clr(x):
        za = x - la_ if x > la_ else mpf(0)
        zb = x - lb_ if x > lb_ else mpf(0)
        ld = za**4 * (w1 / 24 + sl * za / 120) - zb**4 * (w2 / 24 + sl * zb / 120)
        return (moment_integral(ql, x) + ld) / ei

    for nm, f in (
        ("section_deflection_point", cp),
        ("section_deflection_couple", ccr),
        ("section_deflection_linear", clr),
    ):
        scale = abs(f(l / 2))
        rows.append((nm, "x = l, v (load term dropped at the end)", -f(l), None, diff(f, l), scale))
        rows.append(
            (
                nm,
                "x = 0, v (load term dropped at the start)",
                -f(mpf(0)),
                None,
                diff(f, mpf(0)),
                scale,
            )
        )
    # past(x, a) in the point deflection: value, slope and second derivative continuous.
    f0 = lambda x: moment_integral(qp, x) / ei
    f1 = lambda x: (moment_integral(qp, x) + p * (x - a) ** 3 / 6) / ei
    rows.append(
        (
            "section_deflection_point",
            "x = a, v (cubic term starts)",
            f1(a) - f0(a),
            diff(f0, a),
            diff(f1, a),
            abs(f1(l / 2)),
        )
    )
    return rows


NOTE_DISCRETE = {
    "released_local_stiffness": "regime chosen by the `Release` value (4 cases), not by a real input: no step on a continuous input; the 4 matrices differ by design.",
    "released_fixed_end": "regime chosen by the `Release` value (4 cases), not by a real input.",
    "timoshenko_local_stiffness": "none found in src/: one formula for every positive input.",
    "amplify_p_delta_af": "domain limit `p < p_cr`: the factor 1/(1 - p/p_cr) grows without bound near the limit; an error above it. Not a seam.",
    "rotation": "domain limit: the up vector must not be parallel to the member axis (error, `height > 64 eps size`). Not a seam.",
    "inclined_rotation": "domain limit: `abs(cos^2 + sin^2 - 1) <= tolerance` (error). Not a seam.",
}


def main():
    funcs = public_functions()
    seams = seam_rows()
    by_name = {}
    for r in seams:
        by_name.setdefault(r[0], []).append(r)
    out = ["# Uncertain numbers: scope of the public functions", ""]
    out += [
        "This page is made by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.",
        "",
        "In scope: a function that takes real numbers (f64 or f32) and returns a number or a small record of",
        "numbers. Not in scope: exact and integer functions, functions that take arrays or callbacks, batch and",
        "SIMD functions, and helpers.",
        "",
        "A seam is a place where the formula, a table row, a clamp or a regime changes. Rule: at a seam the",
        "result is a **corner** when the step of the value is at most 1 % of the std_dev that the caller can",
        "expect, and a **jump** otherwise. A typical std_dev here is 1 % of the result (a relative standard",
        "uncertainty of 1 %), so the step limit is 1e-4 of the result. The step and the slopes (derivative with",
        "respect to `x`, left and right of the seam) are calculated with mpmath at 50 digits, from formulas",
        "that do not call the crate. Test numbers: `q = [1, 2, -3, -1, 4, 5]`, `l = 5`, `a = 1.5`, `p = 10`,",
        "`m = 7`, linear load `w1 = 2`, `w2 = 6` from 1 to 3, `e*i = 100`.",
        "",
        "## Public functions",
        "",
        "| File | Function | Scope | Limits (input rules) or reason | Seams |",
        "|---|---|---|---|---|",
    ]
    for rel, name, sig, doc in funcs:
        ok, reason = classify(rel, name, sig, doc)
        if ok:
            seam = NOTE_DISCRETE.get(name)
            if name in by_name:
                seam = "see the seam table"
            elif seam is None:
                seam = "none found in src/: one formula inside the input limits (the limits are errors, not seams)."
            out.append(f"| `{rel}` | `{name}` | in scope | {limits(doc)} | {seam} |")
        else:
            out.append(f"| `{rel}` | `{name}` | not in scope | {reason} | none |")
    out += [
        "",
        "## Seam table",
        "",
        "| Function | Seam | Step of the value | Slope left | Slope right | Result |",
        "|---|---|---:|---:|---:|---|",
    ]
    for name, where, step, sl_, sr_, scale in seams:
        out.append(
            f"| `{name}` | {where} | {fmt(step)} | {'n/a' if sl_ is None else fmt(sl_)} | {fmt(sr_)} | {verdict(step, scale)} |"
        )
    out += [
        "",
        "A `corner` row with a step of 0 has a continuous value and a slope that changes (or a higher",
        "derivative that changes). For the `section_deflection_*` rows the slope column is the slope of the load",
        "term at the seam (the dropped term), and the left slope is n/a. A `jump` row needs a rule in the uncertain-number layer: the result has",
        "no valid linear propagation across that point.",
        "",
    ]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(out))


main()
