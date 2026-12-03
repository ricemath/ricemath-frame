"""A float64 and float32 mirror (numpy scalars) of the methods of the crate and its stub docs.

The mirror follows the order of operations that the module docs state. The generator compares
it with the oracle to set the tolerance factor k of each fixture row. It also holds the plain
forms that the fixtures must reject. It is not code under test.
"""

from __future__ import annotations

import numpy as np

# The relative pivot limit of the LDL^T factorisation, in units of eps (crate::linalg).
PIVOT_ULPS = 1024


class UnstableMirrorError(Exception):
    """A pivot of the mirror LDL^T failed the test of crate::linalg."""


def parts(f: type, e: float, a: float, i: float, length: float) -> tuple:
    """EA/L, 12EI/L^3, 6EI/L^2, 4EI/L, 2EI/L in the order of the module doc of element."""
    e, a, i, length = f(e), f(a), f(i), f(length)
    ea_l = e * (a / length)
    ei_l = e * (i / length)
    ei_l2 = ei_l / length
    ei_l3 = ei_l2 / length
    return ea_l, f(12) * ei_l3, f(6) * ei_l2, f(4) * ei_l, f(2) * ei_l


def local(f: type, e: float, a: float, i: float, length: float) -> list:
    """Return the local 6x6 stiffness."""
    p, q, g, h, h2 = parts(f, e, a, i, length)
    z = f(0)
    return [
        [p, z, z, -p, z, z],
        [z, q, g, z, -q, g],
        [z, g, h, z, -g, h2],
        [-p, z, z, p, z, z],
        [z, -q, -g, z, q, -g],
        [z, g, h2, z, -g, h],
    ]


def direction(f: type, start: tuple, end: tuple) -> tuple:
    """(c, s, l): l = hypot(dx, dy), c = dx / l, s = dy / l."""
    dx = f(end[0]) - f(start[0])
    dy = f(end[1]) - f(start[1])
    length = np.hypot(dx, dy)
    return dx / length, dy / length, length


def frame_global(f: type, props: tuple, start: tuple, end: tuple) -> list:
    """Return the closed form entries of the element module doc; props is (e, a, i)."""
    e, a, i = props
    c, s, length = direction(f, start, end)
    p, q, g, h, h2 = parts(f, e, a, i, length)
    cc, ss, cs = c * c, s * s, c * s
    xx, xy, yy = cc * p + ss * q, cs * (p - q), ss * p + cc * q
    sg, cg = s * g, c * g
    return [
        [xx, xy, -sg, -xx, -xy, -sg],
        [xy, yy, cg, -xy, -yy, cg],
        [-sg, cg, h, sg, -cg, h2],
        [-xx, -xy, sg, xx, xy, sg],
        [-xy, -yy, -cg, xy, yy, -cg],
        [-sg, cg, h2, sg, -cg, h],
    ]


def truss_global(f: type, e: float, a: float, start: tuple, end: tuple) -> list:
    """Return the bar stiffness: p = e * (a / l), entries p * (c * c), p * (c * s), p * (s * s)."""
    c, s, length = direction(f, start, end)
    p = f(e) * (f(a) / length)
    xx, xy, yy = p * (c * c), p * (c * s), p * (s * s)
    return [[xx, xy, -xx, -xy], [xy, yy, -xy, -yy], [-xx, -xy, xx, xy], [-xy, -yy, xy, yy]]


def plain_length(f: type, start: tuple, end: tuple) -> object:
    """Return the plain length sqrt(dx * dx + dy * dy) that the hard cases reject."""
    dx = f(end[0]) - f(start[0])
    dy = f(end[1]) - f(start[1])
    return np.sqrt(dx * dx + dy * dy)


def plain_local(f: type, e: float, a: float, i: float, length: float) -> list:
    """Return the plain forms e * a / l and 12 * e * i / (l * l * l) that the hard cases reject."""
    e, a, i, length = f(e), f(a), f(i), f(length)
    p = e * a / length
    q = f(12) * e * i / (length * length * length)
    g = f(6) * e * i / (length * length)
    h = f(4) * e * i / length
    h2 = f(2) * e * i / length
    z = f(0)
    return [
        [p, z, z, -p, z, z],
        [z, q, g, z, -q, g],
        [z, g, h, z, -g, h2],
        [-p, z, z, p, z, z],
        [z, -q, -g, z, q, -g],
        [z, g, h2, z, -g, h],
    ]


RELEASE_INDEX = {0: (), 1: (2,), 2: (5,), 3: (2, 5)}


def released(f: type, props: tuple, length: float, code: int) -> list:
    """Condensation k[i][j] - k[i][r] * (k[r][j] / k[r][r]); row and column r set to 0.

    props is (e, a, i).
    """
    e, a, i = props
    k = local(f, e, a, i, length)
    for r in RELEASE_INDEX[code]:
        krr = k[r][r]
        k = [[k[x][y] - k[x][r] * (k[r][y] / krr) for y in range(6)] for x in range(6)]
        for j in range(6):
            k[r][j] = k[j][r] = f(0)
    return k


def released_fef(f: type, length: float, fef: tuple, code: int) -> list:
    """Return the ratio vectors of the release module doc."""
    el = f(length)
    v = [f(x) for x in fef]
    three_half = f(3) / (f(2) * el)
    start = [f(0), three_half, f(1), f(0), -three_half, f(0.5)]
    end = [f(0), three_half, f(0.5), f(0), -three_half, f(1)]
    inv = f(1) / el
    both = [f(0), inv, f(0), f(0), -inv, f(1)]
    steps = {0: [], 1: [(start, 2)], 2: [(end, 5)], 3: [(start, 2), (both, 5)]}[code]
    for vec, r in steps:
        fr = v[r]
        v = [v[j] - vec[j] * fr for j in range(6)]
        v[r] = f(0)
    return v


GAUSS = (np.sqrt(0.6), 5.0 / 9.0, 8.0 / 9.0)


def shape(f: type, xi: object, eta: object, el: object) -> tuple:
    """Return the factored Hermite shape functions at xi (eta = 1 - xi)."""
    return (
        eta * eta * (f(1) + f(2) * xi),
        el * (xi * (eta * eta)),
        xi * xi * (f(3) - f(2) * xi),
        -(el * (xi * xi * eta)),
    )


def fef_linear(f: type, w: tuple, span: tuple, length: float) -> list:
    """Three-point Gauss-Legendre on [a, b] of the load times the factored shape functions.

    w is (w1, w2) and span is (a, b).
    """
    (w1, w2), (a, b) = w, span
    el, a, b, w1, w2 = f(length), f(a), f(b), f(w1), f(w2)
    half = (b - a) / f(2)
    mid = a + half
    r = f(GAUSS[0]) * half
    acc = [f(0)] * 4
    for x, wt, wx in ((mid - r, f(GAUSS[1]), -f(GAUSS[0])), (mid, f(GAUSS[2]), f(0)),
                      (mid + r, f(GAUSS[1]), f(GAUSS[0]))):
        load = (w1 + w2) / f(2) + (w2 - w1) / f(2) * wx
        n = shape(f, x / el, (el - x) / el, el)
        acc = [acc[k] + wt * (load * n[k]) for k in range(4)]
    acc = [half * v for v in acc]
    return [f(0), -acc[0], -acc[1], f(0), -acc[2], -acc[3]]


def fef_uniform(f: type, w: float, length: float) -> list:
    """[0, -(w l) / 2, -((w l) l) / 12, 0, -(w l) / 2, ((w l) l) / 12]."""
    wl = f(w) * f(length)
    v = -wl / f(2)
    m = wl * f(length) / f(12)
    return [f(0), v, -m, f(0), v, m]


def fef_point(f: type, p: float, a: float, length: float) -> list:
    """-p times the factored shape functions at xi = a / l, eta = (l - a) / l."""
    el, p, a = f(length), f(p), f(a)
    n = shape(f, a / el, (el - a) / el, el)
    return [f(0), -(p * n[0]), -(p * n[1]), f(0), -(p * n[2]), -(p * n[3])]


def plain_point(f: type, p: float, a: float, length: float) -> list:
    """Return the expanded shape functions 1 - 3 xi^2 + 2 xi^3 that the hard cases reject."""
    el, p, a = f(length), f(p), f(a)
    xi = a / el
    n = (f(1) - f(3) * xi * xi + f(2) * xi * xi * xi, el * (xi - f(2) * xi * xi + xi * xi * xi),
         f(3) * xi * xi - f(2) * xi * xi * xi, el * (xi * xi * xi - xi * xi))
    return [f(0), -(p * n[0]), -(p * n[1]), f(0), -(p * n[2]), -(p * n[3])]


def fef_couple(f: type, m: float, a: float, length: float) -> list:
    """-m times the factored shape derivatives."""
    el, m, a = f(length), f(m), f(a)
    xi, eta = a / el, (el - a) / el
    d = (-(f(6) * (xi * eta)) / el, eta * (f(1) - f(3) * xi), f(6) * (xi * eta) / el,
         xi * (f(3) * xi - f(2)))
    return [f(0), -(m * d[0]), -(m * d[1]), f(0), -(m * d[2]), -(m * d[3])]


def fef_axial_uniform(f: type, n: float, length: float) -> list:
    """-(n * l) / 2 at both ends."""
    v = -(f(n) * f(length)) / f(2)
    return [v, f(0), f(0), v, f(0), f(0)]


def fef_axial_point(f: type, p: float, a: float, length: float) -> list:
    """-p (l - a) / l and -p a / l."""
    el, p, a = f(length), f(p), f(a)
    return [-(p * ((el - a) / el)), f(0), f(0), -(p * (a / el)), f(0), f(0)]


def fef_thermal(f: type, *args: float) -> list:
    """N = e * a * (alpha * dt), M = e * i * (alpha * dt_grad / depth)."""
    e, a, i, alpha, dt, grad, depth = (f(v) for v in args)
    nn = e * a * (alpha * dt)
    mm = e * i * (alpha * grad / depth)
    return [nn, f(0), -mm, -nn, f(0), mm]


def local_load(f: type, qx: float, qy: float, start: tuple, end: tuple) -> list:
    """[c qx + s qy, c qy - s qx]."""
    c, s, _ = direction(f, start, end)
    qx, qy = f(qx), f(qy)
    return [c * qx + s * qy, c * qy - s * qx]


def projected_load(f: type, qy: float, start: tuple, end: tuple) -> list:
    """W = qy * |c|; [s w, c w]."""
    c, s, _ = direction(f, start, end)
    w = f(qy) * abs(c)
    return [s * w, c * w]


def section_forces(f: type, q: tuple, w: float, n: float, x: float) -> list:
    """[-(N1 + n x), V1 + w x, x (V1 + w x / 2) - M1]."""
    n1, v1, m1 = (f(v) for v in q[:3])
    w, n, x = f(w), f(n), f(x)
    return [-(n1 + n * x), v1 + w * x, x * (v1 + w * x / f(2)) - m1]


def section_deflection(f: type, d: tuple, ei: tuple, w: float, lx: tuple) -> list:
    """Linear u, Hermite v (factored shape functions) plus w (x (l - x))^2 / (24 e i).

    ei is (e, i) and lx is (length, x).
    """
    (e, i), (length, x) = ei, lx
    el, x = f(length), f(x)
    dd = [f(v) for v in d]
    xi, eta = x / el, (el - x) / el
    u = dd[0] * eta + dd[3] * xi
    n = shape(f, xi, eta, el)
    t = x * (el - x)
    part = f(w) / (f(24) * f(e)) / f(i) * (t * t)
    v = n[0] * dd[1] + n[1] * dd[2] + n[2] * dd[4] + n[3] * dd[5] + part
    return [u, v]


# ---------------------------------------------------------------- structures


def ldlt_solve(f: type, a: list, b: list) -> list:
    """Return the LDL^T solve of crate::linalg (lower triangle used, pivot test PIVOT_ULPS eps)."""
    n = len(b)
    eps = np.finfo(f).eps
    lo = [row[:] for row in a]
    d = [f(0)] * n
    for j in range(n):
        v = [lo[j][k] * d[k] for k in range(j)]
        dj = lo[j][j]
        for k in range(j):
            dj = dj - lo[j][k] * v[k]
        if not dj > f(PIVOT_ULPS) * f(eps) * a[j][j]:
            raise UnstableMirrorError(j)
        d[j] = dj
        for i in range(j + 1, n):
            s = lo[i][j]
            for k in range(j):
                s = s - lo[i][k] * v[k]
            lo[i][j] = s / dj
    y = [f(0)] * n
    for i in range(n):
        s = f(b[i])
        for k in range(i):
            s = s - lo[i][k] * y[k]
        y[i] = s
    x = [f(0)] * n
    for i in reversed(range(n)):
        s = y[i] / d[i]
        for k in range(i + 1, n):
            s = s - lo[k][i] * x[k]
        x[i] = s
    return x


def element(f: type, model: object, idx: int) -> tuple:
    """(dof list, global matrix, T as (c, s), local k, local fef) of an element."""
    el = model.elems[idx]
    p0, p1 = model.nodes[int(el[0])], model.nodes[int(el[1])]
    nd = model.dofs
    dof = [nd * int(el[0]) + j for j in range(nd)] + [nd * int(el[1]) + j for j in range(nd)]
    c, s, length = direction(f, p0, p1)
    if nd == 2:
        p = f(el[2]) * (f(el[3]) / length)
        return dof, truss_global(f, el[2], el[3], p0, p1), (c, s), p, None
    code = int(el[5])
    k = released(f, el[2:5], length, code)
    fef = [f(0)] * 6
    for ml in model.mloads:
        if int(ml[0]) == idx:
            fef = [fef[j] + f(ml[1 + j]) for j in range(6)]
    fef = released_fef(f, length, tuple(fef), code)
    kg = frame_global(f, el[2:5], p0, p1) if code == 0 else to_global(f, k, c, s)
    return dof, kg, (c, s), k, fef


def to_global(f: type, k: list, c: object, s: object) -> list:
    """T^T k T for the 6x6 frame element."""
    t = [[f(0)] * 6 for _ in range(6)]
    for b in (0, 3):
        t[b][b], t[b][b + 1], t[b + 1][b], t[b + 1][b + 1], t[b + 2][b + 2] = c, s, -s, c, f(1)
    kt = [[sum((k[r][m] * t[m][cc] for m in range(6)), f(0)) for cc in range(6)]
          for r in range(6)]
    return [[sum((t[m][r] * kt[m][cc] for m in range(6)), f(0)) for cc in range(6)]
            for r in range(6)]


def rotate(c: object, s: object, v: list, *, back: bool) -> list:
    """T v (back False) or T^T v (back True) for a 6-vector of a frame element."""
    out = list(v)
    for b in (0, 3):
        x, y = v[b], v[b + 1]
        if back:
            out[b], out[b + 1] = c * x - s * y, s * x + c * y
        else:
            out[b], out[b + 1] = c * x + s * y, c * y - s * x
    return out


def supports_state(f: type, model: object) -> tuple:
    """Return the fixed flags and the spring sums of the supports."""
    nd = model.dofs
    n = nd * len(model.nodes)
    fixed = [False] * n
    spring = [f(0)] * n
    for sup in model.supports:
        for j in range(nd):
            d = nd * int(sup[0]) + j
            fixed[d] = fixed[d] or bool(sup[1 + j])
            spring[d] = spring[d] + f(sup[1 + nd + j])
    return fixed, spring


def element_ends(f: type, nd: int, elem: tuple, u: list) -> tuple:
    """Return the local end forces and the global end force vector of one element."""
    dof, _, (c, s), k, fef = elem
    ue = [u[d] for d in dof]
    if nd == 2:
        force = k * (c * (ue[2] - ue[0]) + s * (ue[3] - ue[1]))
        return force, [-c * force, -s * force, c * force, s * force]
    ul = rotate(c, s, ue, back=False)
    q = [sum((k[r][m] * ul[m] for m in range(6)), f(0)) + fef[r] for r in range(6)]
    return q, rotate(c, s, q, back=True)


def load_entries(f: type, model: object) -> list:
    """Return the (degree of freedom, value) pairs of the nodal loads, in the model order."""
    nd = model.dofs
    return [(nd * int(ld[0]) + j, f(ld[1 + j])) for ld in model.loads for j in range(nd)]


def assemble(f: type, model: object, free: list, elems: list) -> tuple:
    """Return the free stiffness matrix kff and the free load vector rhs."""
    nd = model.dofs
    where = {d: a for a, d in enumerate(free)}
    kff = [[f(0)] * len(free) for _ in free]
    rhs = [f(0)] * len(free)
    for dof, kg, (c, s), _, fef in elems:
        if fef is not None:
            fg = rotate(c, s, fef, back=True)
            for a, da in enumerate(dof):
                if da in where:
                    rhs[where[da]] = rhs[where[da]] - fg[a]
        for a, da in enumerate(dof):
            for b, db in enumerate(dof):
                if da in where and db in where:
                    kff[where[da]][where[db]] = kff[where[da]][where[db]] + kg[a][b]
    for d, value in load_entries(f, model):
        if d in where:
            rhs[where[d]] = rhs[where[d]] + value
    return kff, rhs


def solve(f: type, model: object) -> dict:
    """Return the method of the truss and frame module docs in the type f."""
    nd = model.dofs
    n = nd * len(model.nodes)
    fixed, spring = supports_state(f, model)
    free = [d for d in range(n) if not fixed[d]]
    elems = [element(f, model, idx) for idx in range(len(model.elems))]
    kff, rhs = assemble(f, model, free, elems)
    for a, d in enumerate(free):
        kff[a][a] = kff[a][a] + spring[d]
    try:
        uf = ldlt_solve(f, kff, rhs) if free else []
    except UnstableMirrorError as err:
        raise UnstableMirrorError(free[err.args[0]]) from err
    u = [f(0)] * n
    for a, d in enumerate(free):
        u[d] = uf[a]
    react = [f(0)] * n
    ends = []
    for elem in elems:
        end, qg = element_ends(f, nd, elem, u)
        ends.append(end)
        for a, da in enumerate(elem[0]):
            if fixed[da]:
                react[da] = react[da] + qg[a]
    for d, value in load_entries(f, model):
        if fixed[d]:
            react[d] = react[d] - value
    for d in free:
        react[d] = -(spring[d] * u[d])
    return {"disp": u, "react": react, "end": ends}
