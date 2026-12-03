"""Oracle of ricemath-frame: the input rules, route O and route S of every function.

Route O evaluates the closed forms of the element matrices, the fixed-end forces and the section
results with mpmath at 60 digits, and solves the assembled stiffness equations by mpmath LU with
partial pivoting at 60 digits (reactions from the full stiffness matrix).

Route S is a second calculation at 100 digits that does not use the route O form: the matrix
product T^T k T with the direction from atan2, the closed forms of the released stiffness, the
generic condensation of the fixed-end forces, mpmath.quad of the strip integrals, the textbook
fixed-end forces of a point load, polynomial integration of the moment for the deflection, and
the stiffness equations with the node numbers reversed and the reactions from the member end
forces.

Inputs are Python floats (exact values of the type of the fixture file).
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

import mpmath
from mpmath import mp, mpf

O_DPS = 60
S_DPS = 100
PIVOT_TOL = mpf(10) ** -30

# The Hermite shape functions of the transverse displacement, as polynomials in xi = x / l
# (coefficients of 1, xi, xi^2, xi^3). N2 and N4 are multiplied by l.
HERMITE = (
    (1, 0, -3, 2),
    (0, 1, -2, 1),
    (0, 0, 3, -2),
    (0, 0, -1, 1),
)
# The positions of v1, theta1, v2, theta2 in the local end vector [N1, V1, M1, N2, V2, M2].
BENDING = (1, 2, 4, 5)


class InvalidError(Exception):
    """An input rule fails: `name` is the argument that the crate names."""

    def __init__(self, name: str) -> None:
        """Keep the argument name."""
        super().__init__(name)
        self.name = name


class UnstableError(Exception):
    """The stiffness matrix of the free degrees of freedom is singular (a mechanism)."""


def finite(name: str, *values: float) -> None:
    """Raise InvalidError(name) when a value is not finite."""
    if not all(math.isfinite(v) for v in values):
        raise InvalidError(name)


def positive(name: str, v: float) -> None:
    """Raise InvalidError(name) unless v is finite and greater than 0."""
    if not (math.isfinite(v) and v > 0):
        raise InvalidError(name)


def poly_eval(coef: tuple, x: mpf) -> mpf:
    """Evaluate a polynomial (coefficients from the constant term up)."""
    return mpmath.fsum(mpf(c) * x**k for k, c in enumerate(coef))


def poly_mul(p: tuple, q: tuple) -> tuple:
    """Multiply two polynomials."""
    out = [mpf(0)] * (len(p) + len(q) - 1)
    for i, a in enumerate(p):
        for j, b in enumerate(q):
            out[i + j] += mpf(a) * mpf(b)
    return tuple(out)


def poly_int(p: tuple) -> tuple:
    """Return the antiderivative that is 0 at 0."""
    return (mpf(0), *(mpf(c) / (k + 1) for k, c in enumerate(p)))


def poly_der(p: tuple) -> tuple:
    """Return the derivative."""
    return tuple(mpf(c) * k for k, c in enumerate(p))[1:] or (mpf(0),)


# ---------------------------------------------------------------- element stiffness


def check_section(e: float, a: float, i: float) -> None:
    """Return the input rules of the material and section values."""
    positive("e", e)
    positive("a", a)
    positive("i", i)


def geometry(start: tuple, end: tuple) -> tuple:
    """Check the end points; return (c, s, length) in mpf."""
    finite("start", *start)
    finite("end", *end)
    dx = mpf(end[0]) - mpf(start[0])
    dy = mpf(end[1]) - mpf(start[1])
    length = mpmath.sqrt(dx * dx + dy * dy)
    if length == 0:
        raise InvalidError(name="end")
    return dx / length, dy / length, length


def parts(e: float, a: float, i: float, length: mpf) -> tuple:
    """EA/L, 12EI/L^3, 6EI/L^2, 4EI/L, 2EI/L."""
    e, a, i = mpf(e), mpf(a), mpf(i)
    return (
        e * a / length,
        12 * e * i / length**3,
        6 * e * i / length**2,
        4 * e * i / length,
        2 * e * i / length,
    )


def local_matrix(p: mpf, q: mpf, g: mpf, h: mpf, h2: mpf) -> list:
    """Return the 6x6 local stiffness of the Euler-Bernoulli frame element."""
    z = mpf(0)
    return [
        [p, z, z, -p, z, z],
        [z, q, g, z, -q, g],
        [z, g, h, z, -g, h2],
        [-p, z, z, p, z, z],
        [z, -q, -g, z, q, -g],
        [z, g, h2, z, -g, h],
    ]


def frame_local_stiffness(e: float, a: float, i: float, length: float) -> tuple:
    """Route O: (matrix, scale matrix)."""
    check_section(e, a, i)
    positive("l", length)
    with mp.workdps(O_DPS):
        k = local_matrix(*parts(e, a, i, mpf(length)))
        return k, [[abs(v) for v in row] for row in k]


def frame_local_stiffness_s(e: float, a: float, i: float, length: float | mpf) -> list:
    """Route S: the stiffness as the inverse of the flexibility of a cantilever, at 100 digits."""
    with mp.workdps(S_DPS):
        e, a, i, el = mpf(e), mpf(a), mpf(i), mpf(length)
        # Flexibility of the end (u2, v2, theta2) of a cantilever fixed at the start.
        f = mpmath.matrix([[el / (e * a), 0, 0], [0, el**3 / (3 * e * i), el**2 / (2 * e * i)],
                           [0, el**2 / (2 * e * i), el / (e * i)]])
        kee = f**-1
        # Equilibrium: the start forces are -H^T times the end forces (rigid body transfer).
        h = mpmath.matrix([[-1, 0, 0], [0, -1, 0], [0, -el, -1]])
        kse = h * kee
        kss = h * kee * h.T
        out = [[mpf(0)] * 6 for _ in range(6)]
        for r in range(3):
            for c in range(3):
                out[r][c] = kss[r, c]
                out[r][c + 3] = kse[r, c]
                out[r + 3][c] = kse[c, r]
                out[r + 3][c + 3] = kee[r, c]
        return out


def rotation(c: mpf, s: mpf, n: int) -> mpmath.matrix:
    """Return the block rotation matrix T of n/3 (frame) or n/2 (truss) nodes."""
    if n != 6:
        return mpmath.matrix([[c, s, 0, 0], [0, 0, c, s]])
    t = mpmath.matrix(n, n)
    for b in (0, 3):
        t[b, b], t[b, b + 1], t[b + 1, b], t[b + 1, b + 1], t[b + 2, b + 2] = c, s, -s, c, 1
    return t


def frame_global_stiffness(e: float, a: float, i: float, start: tuple, end: tuple) -> tuple:
    """Route O: the closed form entries of T^T k T; (matrix, scale matrix)."""
    check_section(e, a, i)
    with mp.workdps(O_DPS):
        c, s, length = geometry(start, end)
        p, q, g, h, h2 = parts(e, a, i, length)
        cc, ss, cs = c * c, s * s, c * s
        xx, xy, yy = cc * p + ss * q, cs * (p - q), ss * p + cc * q
        sxx, sxy, syy = abs(cc * p) + abs(ss * q), abs(cs) * (p + q), abs(ss * p) + abs(cc * q)
        m = [
            [xx, xy, -s * g, -xx, -xy, -s * g],
            [xy, yy, c * g, -xy, -yy, c * g],
            [-s * g, c * g, h, s * g, -c * g, h2],
            [-xx, -xy, s * g, xx, xy, s * g],
            [-xy, -yy, -c * g, xy, yy, -c * g],
            [-s * g, c * g, h2, s * g, -c * g, h],
        ]
        sc = [[abs(v) for v in row] for row in m]
        for r, cidx in ((0, 0), (0, 3), (3, 0), (3, 3)):
            sc[r][cidx] = sxx
            sc[r + 1][cidx + 1] = syy
            sc[r][cidx + 1] = sc[r + 1][cidx] = sxy
        return m, sc


def frame_global_stiffness_s(e: float, a: float, i: float, start: tuple, end: tuple) -> list:
    """Route S: T^T k T as a matrix product at 100 digits, the direction from atan2."""
    with mp.workdps(S_DPS):
        dx = mpf(end[0]) - mpf(start[0])
        dy = mpf(end[1]) - mpf(start[1])
        ang = mpmath.atan2(dy, dx)
        length = mpmath.hypot(dx, dy)
        k = mpmath.matrix(frame_local_stiffness_s(e, a, i, length))
        t = rotation(mpmath.cos(ang), mpmath.sin(ang), 6)
        out = t.T * k * t
        return [[out[r, c] for c in range(6)] for r in range(6)]


def truss_global_stiffness(e: float, a: float, start: tuple, end: tuple) -> tuple:
    """Route O: (matrix, scale matrix) of the 4x4 bar stiffness."""
    positive("e", e)
    positive("a", a)
    with mp.workdps(O_DPS):
        c, s, length = geometry(start, end)
        p = mpf(e) * mpf(a) / length
        base = [[c * c, c * s], [c * s, s * s]]
        m = [[mpf(0)] * 4 for _ in range(4)]
        for r in range(2):
            for cc in range(2):
                v = p * base[r][cc]
                m[r][cc], m[r][cc + 2], m[r + 2][cc], m[r + 2][cc + 2] = v, -v, -v, v
        return m, [[abs(v) for v in row] for row in m]


def truss_global_stiffness_s(e: float, a: float, start: tuple, end: tuple) -> list:
    """Route S: T^T k T of the bar at 100 digits."""
    with mp.workdps(S_DPS):
        dx = mpf(end[0]) - mpf(start[0])
        dy = mpf(end[1]) - mpf(start[1])
        ang = mpmath.atan2(dy, dx)
        p = mpf(e) * mpf(a) / mpmath.hypot(dx, dy)
        k = mpmath.matrix([[p, -p], [-p, p]])
        t = rotation(mpmath.cos(ang), mpmath.sin(ang), 4)
        out = t.T * k * t
        return [[out[r, c] for c in range(4)] for r in range(4)]


# ---------------------------------------------------------------- releases

RELEASE_INDEX = {0: (), 1: (2,), 2: (5,), 3: (2, 5)}


def check_release(code: float) -> int:
    """Return the release code 0 None, 1 Start, 2 End, 3 Both (fixtures only hold these)."""
    return int(code)


def condense(k: list, r: int) -> list:
    """Return static condensation of the degree of freedom r."""
    out = [[k[i][j] - k[i][r] * k[r][j] / k[r][r] for j in range(6)] for i in range(6)]
    for j in range(6):
        out[r][j] = out[j][r] = mpf(0)
    return out


def released_local_stiffness(e: float, a: float, i: float, length: float, code: float) -> tuple:
    """Route O: the generic condensation at 60 digits; (matrix, scale matrix)."""
    check_section(e, a, i)
    positive("l", length)
    rel = check_release(code)
    with mp.workdps(O_DPS):
        k = local_matrix(*parts(e, a, i, mpf(length)))
        sc = [[abs(v) for v in row] for row in k]
        for r in RELEASE_INDEX[rel]:
            sc = [[sc[x][y] + abs(k[x][r] * k[r][y] / k[r][r]) for y in range(6)]
                  for x in range(6)]
            k = condense(k, r)
        return k, sc


def released_local_stiffness_s(e: float, a: float, i: float, length: float, code: float) -> list:
    """Route S: the closed forms of the released bending stiffness (3EI/L^3 forms)."""
    with mp.workdps(S_DPS):
        el = mpf(length)
        p = mpf(e) * mpf(a) / el
        b = 3 * mpf(e) * mpf(i) / el**3
        rel = int(code)
        if rel == 0:
            return local_matrix(*parts(e, a, i, el))
        bend = {
            1: [[1, 0, -1, el], [0, 0, 0, 0], [-1, 0, 1, -el], [el, 0, -el, el * el]],
            2: [[1, el, -1, 0], [el, el * el, -el, 0], [-1, -el, 1, 0], [0, 0, 0, 0]],
            3: [[0] * 4 for _ in range(4)],
        }[rel]
        out = [[mpf(0)] * 6 for _ in range(6)]
        out[0][0] = out[3][3] = p
        out[0][3] = out[3][0] = -p
        for x, gx in enumerate(BENDING):
            for y, gy in enumerate(BENDING):
                out[gx][gy] = b * bend[x][y]
        return out


def released_fixed_end(length: float, fef: tuple, code: float) -> tuple:
    """Route O: the ratio vectors of the stub doc; (vector, scale vector)."""
    positive("l", length)
    finite("fef", *fef)
    rel = check_release(code)
    with mp.workdps(O_DPS):
        el = mpf(length)
        f = [mpf(v) for v in fef]
        sc = [abs(v) for v in f]
        start = [0, 3 / (2 * el), 1, 0, -3 / (2 * el), mpf(1) / 2]
        end = [0, 3 / (2 * el), mpf(1) / 2, 0, -3 / (2 * el), 1]
        both = [0, 1 / el, 0, 0, -1 / el, 1]
        steps = {0: [], 1: [(start, 2)], 2: [(end, 5)], 3: [(start, 2), (both, 5)]}[rel]
        for vec, r in steps:
            fr = f[r]
            f = [f[j] - vec[j] * fr for j in range(6)]
            sc = [sc[j] + abs(vec[j] * fr) for j in range(6)]
            f[r] = mpf(0)
        return f, sc


def released_fixed_end_s(length: float, fef: tuple, code: float) -> list:
    """Route S: the generic condensation with the stiffness matrix at 100 digits."""
    with mp.workdps(S_DPS):
        k = local_matrix(*parts(1.0, 1.0, 1.0, mpf(length)))
        f = [mpf(v) for v in fef]
        for r in RELEASE_INDEX[int(code)]:
            f = [f[j] - k[j][r] * f[r] / k[r][r] for j in range(6)]
            k = condense(k, r)
            f[r] = mpf(0)
        return f


# ---------------------------------------------------------------- fixed-end forces


def fef_from_integrals(ints: tuple, el: mpf) -> list:
    """[0, -I1, -l I2, 0, -I3, -l I4] from the integrals of load times shape function."""
    return [mpf(0), -ints[0], -el * ints[1], mpf(0), -ints[2], -el * ints[3]]


def load_poly(w1: mpf, w2: mpf, xa: mpf, xb: mpf) -> tuple:
    """Return the linear load in xi (alpha + beta xi), w1 at xa and w2 at xb."""
    beta = (w2 - w1) / (xb - xa)
    return (w1 - beta * xa, beta)


def fef_linear_core(w1: float, w2: float, a: float, b: float, length: float) -> tuple:
    """Return closed form: integrals of the linear load times each shape function over [a, b]."""
    el = mpf(length)
    xa, xb = mpf(a) / el, mpf(b) / el
    lp = load_poly(mpf(w1), mpf(w2), xa, xb)
    out = []
    terms = []
    for nh in HERMITE:
        anti = poly_int(poly_mul(lp, nh))
        out.append(el * (poly_eval(anti, xb) - poly_eval(anti, xa)))
        absanti = poly_int(poly_mul(tuple(abs(c) for c in lp), tuple(abs(c) for c in nh)))
        terms.append(el * (poly_eval(absanti, xb) - poly_eval(absanti, xa)))
    return fef_from_integrals(tuple(out), el), fef_from_integrals(tuple(terms), el)


def check_span(length: float, a: float, b: float) -> None:
    """0 <= a < b <= l."""
    positive("l", length)
    finite("a", a)
    finite("b", b)
    if a < 0:
        raise InvalidError(name="a")
    if not (a < b <= length):
        raise InvalidError(name="b")


def fef_uniform(w: float, length: float) -> tuple:
    """Route O: the uniform transverse load over the whole member."""
    finite("w", w)
    positive("l", length)
    with mp.workdps(O_DPS):
        w, el = mpf(w), mpf(length)
        v = [mpf(0), -w * el / 2, -w * el * el / 12, mpf(0), -w * el / 2, w * el * el / 12]
        return v, [abs(x) for x in v]


def fef_partial_uniform(w: float, a: float, b: float, length: float) -> tuple:
    """Route O: a uniform transverse load from a to b."""
    finite("w", w)
    check_span(length, a, b)
    with mp.workdps(O_DPS):
        v, sc = fef_linear_core(w, w, a, b, length)
        return v, [abs(x) + abs(t) for x, t in zip(v, sc, strict=True)]


def fef_linear(w1: float, w2: float, a: float, b: float, length: float) -> tuple:
    """Route O: a linearly varying transverse load, w1 at a and w2 at b."""
    finite("w1", w1)
    finite("w2", w2)
    check_span(length, a, b)
    with mp.workdps(O_DPS):
        v, sc = fef_linear_core(w1, w2, a, b, length)
        return v, [abs(x) + abs(t) for x, t in zip(v, sc, strict=True)]


def fef_quad_s(w1: float, w2: float, a: float, b: float, length: float) -> list:
    """Route S of the distributed loads: mpmath.quad of load times shape function."""
    with mp.workdps(S_DPS):
        el = mpf(length)
        xa, xb = mpf(a) / el, mpf(b) / el
        lp = load_poly(mpf(w1), mpf(w2), xa, xb)
        ints = tuple(
            el * mpmath.quad(lambda x, nh=nh: poly_eval(lp, x) * poly_eval(nh, x), [xa, xb])
            for nh in HERMITE
        )
        return fef_from_integrals(ints, el)


def check_point(length: float, a: float) -> None:
    """0 <= a <= l."""
    positive("l", length)
    finite("a", a)
    if not (0 <= a <= length):
        raise InvalidError(name="a")


def fef_point(p: float, a: float, length: float) -> tuple:
    """Route O: a transverse point load at a (factored shape functions)."""
    finite("p", p)
    check_point(length, a)
    with mp.workdps(O_DPS):
        p, el = mpf(p), mpf(length)
        xi = mpf(a) / el
        eta = 1 - xi
        n = (eta * eta * (1 + 2 * xi), el * xi * eta * eta, xi * xi * (3 - 2 * xi),
             -el * xi * xi * eta)
        v = [mpf(0), -p * n[0], -p * n[1], mpf(0), -p * n[2], -p * n[3]]
        return v, [abs(x) for x in v]


def fef_point_s(p: float, a: float, length: float) -> list:
    """Route S: the textbook forms P b^2 (3a + b) / L^3, P a b^2 / L^2 and their mirrors."""
    with mp.workdps(S_DPS):
        p, el, a = mpf(p), mpf(length), mpf(a)
        b = el - a
        return [mpf(0), -p * b * b * (3 * a + b) / el**3, -p * a * b * b / el**2, mpf(0),
                -p * a * a * (a + 3 * b) / el**3, p * a * a * b / el**2]


def fef_couple(m: float, a: float, length: float) -> tuple:
    """Route O: a couple (counterclockwise positive) at a: -m times the shape derivatives."""
    finite("m", m)
    check_point(length, a)
    with mp.workdps(O_DPS):
        m, el = mpf(m), mpf(length)
        xi = mpf(a) / el
        eta = 1 - xi
        d = (-6 * xi * eta / el, eta * (1 - 3 * xi), 6 * xi * eta / el, xi * (3 * xi - 2))
        v = [mpf(0), -m * d[0], -m * d[1], mpf(0), -m * d[2], -m * d[3]]
        return v, [abs(x) for x in v]


def fef_couple_s(m: float, a: float, length: float) -> list:
    """Route S: the derivative of the expanded Hermite polynomials at 100 digits."""
    with mp.workdps(S_DPS):
        m, el = mpf(m), mpf(length)
        xi = mpf(a) / el
        scale = (1 / el, 1, 1 / el, 1)
        d = [poly_eval(poly_der(nh), xi) * sc for nh, sc in zip(HERMITE, scale, strict=True)]
        return [mpf(0), -m * d[0], -m * d[1], mpf(0), -m * d[2], -m * d[3]]


def fef_axial_uniform(n: float, length: float) -> tuple:
    """Route O: a uniform axial load n per length along local x."""
    finite("n", n)
    positive("l", length)
    with mp.workdps(O_DPS):
        v = -mpf(n) * mpf(length) / 2
        out = [v, mpf(0), mpf(0), v, mpf(0), mpf(0)]
        return out, [abs(x) for x in out]


def fef_axial_uniform_s(n: float, length: float) -> list:
    """Route S: quad of n times the linear shape functions."""
    with mp.workdps(S_DPS):
        el = mpf(length)
        i1 = mpmath.quad(lambda x: mpf(n) * (1 - x / el), [0, el])
        i2 = mpmath.quad(lambda x: mpf(n) * x / el, [0, el])
        return [-i1, mpf(0), mpf(0), -i2, mpf(0), mpf(0)]


def fef_axial_point(p: float, a: float, length: float) -> tuple:
    """Route O: an axial point load at a."""
    finite("p", p)
    check_point(length, a)
    with mp.workdps(O_DPS):
        el = mpf(length)
        out = [-mpf(p) * (el - mpf(a)) / el, mpf(0), mpf(0), -mpf(p) * mpf(a) / el, mpf(0),
               mpf(0)]
        return out, [abs(x) for x in out]


def fef_axial_point_s(p: float, a: float, length: float) -> list:
    """Route S: the lever rule in the other form."""
    with mp.workdps(S_DPS):
        el = mpf(length)
        n2 = -mpf(p) * mpf(a) / el
        return [-mpf(p) - n2, mpf(0), mpf(0), n2, mpf(0), mpf(0)]


def fef_thermal(*args: float) -> tuple:
    """Route O: the forces that hold a member with a temperature change.

    The arguments are e, a, i, alpha, dt, dt_grad, depth.
    """
    e, a, i, alpha, dt, dt_grad, depth = args
    check_section(e, a, i)
    finite("alpha", alpha)
    finite("dt", dt)
    finite("dt_grad", dt_grad)
    positive("depth", depth)
    with mp.workdps(O_DPS):
        e, a, i, alpha = mpf(e), mpf(a), mpf(i), mpf(alpha)
        nn = e * a * alpha * mpf(dt)
        mm = e * i * alpha * mpf(dt_grad) / mpf(depth)
        out = [nn, mpf(0), -mm, -nn, mpf(0), mm]
        return out, [abs(x) for x in out]


def fef_thermal_s(*args: float) -> list:
    """Route S: minus the stiffness times the free thermal end displacements of a cantilever.

    The arguments are e, a, i, alpha, dt, dt_grad, depth.
    """
    e, a, i, alpha, dt, dt_grad, depth = args
    with mp.workdps(S_DPS):
        el = mpf(1)
        k = local_matrix(*parts(e, a, i, el))
        kappa = -mpf(alpha) * mpf(dt_grad) / mpf(depth)
        d = [0, 0, 0, mpf(alpha) * mpf(dt) * el, kappa * el * el / 2, kappa * el]
        return [-mpmath.fsum(k[r][c] * d[c] for c in range(6)) for r in range(6)]


def local_load(qx: float, qy: float, start: tuple, end: tuple) -> tuple:
    """Route O: the local components of a load per member length given in global axes."""
    finite("qx", qx)
    finite("qy", qy)
    with mp.workdps(O_DPS):
        c, s, _ = geometry(start, end)
        qx, qy = mpf(qx), mpf(qy)
        out = [c * qx + s * qy, -s * qx + c * qy]
        sc = [abs(c * qx) + abs(s * qy), abs(s * qx) + abs(c * qy)]
        return out, sc


def local_load_s(qx: float, qy: float, start: tuple, end: tuple) -> list:
    """Route S: the rotation by the angle from atan2."""
    with mp.workdps(S_DPS):
        ang = mpmath.atan2(mpf(end[1]) - mpf(start[1]), mpf(end[0]) - mpf(start[0]))
        qx, qy = mpf(qx), mpf(qy)
        return [mpmath.cos(ang) * qx + mpmath.sin(ang) * qy,
                -mpmath.sin(ang) * qx + mpmath.cos(ang) * qy]


def projected_load(qy: float, start: tuple, end: tuple) -> tuple:
    """Route O: a vertical load per horizontal projected length, per member length, local."""
    finite("qy", qy)
    with mp.workdps(O_DPS):
        c, s, _ = geometry(start, end)
        w = mpf(qy) * abs(c)
        out = [s * w, c * w]
        return out, [abs(x) for x in out]


def projected_load_s(qy: float, start: tuple, end: tuple) -> list:
    """Route S: the load of a strip of horizontal length dx spread over its member length."""
    with mp.workdps(S_DPS):
        dx = mpf(end[0]) - mpf(start[0])
        dy = mpf(end[1]) - mpf(start[1])
        length = mpmath.hypot(dx, dy)
        total = mpf(qy) * abs(dx)
        per = total / length
        ang = mpmath.atan2(dy, dx)
        return [mpmath.sin(ang) * per, mpmath.cos(ang) * per]


# ---------------------------------------------------------------- section results


def check_station(length: float, x: float) -> None:
    """0 <= x <= l."""
    positive("l", length)
    finite("x", x)
    if not (0 <= x <= length):
        raise InvalidError(name="x")


def section_forces(q: tuple, w: float, n: float, length: float, x: float) -> tuple:
    """Route O: [N, V, M] at x from the start end forces and the uniform loads."""
    finite("q", *q)
    finite("w", w)
    finite("n", n)
    check_station(length, x)
    with mp.workdps(O_DPS):
        n1, v1, m1 = (mpf(v) for v in q[:3])
        w, n, x = mpf(w), mpf(n), mpf(x)
        out = [-(n1 + n * x), v1 + w * x, -m1 + v1 * x + w * x * x / 2]
        sc = [abs(n1) + abs(n * x), abs(v1) + abs(w * x),
              abs(m1) + abs(v1 * x) + abs(w * x * x / 2)]
        return out, sc


def section_forces_s(q: tuple, w: float, n: float, length: float, x: float) -> list:
    """Route S: integration of N' = -n, V' = w, M' = V from the start by mpmath.quad."""
    _ = length
    with mp.workdps(S_DPS):
        n1, v1, m1 = (mpf(v) for v in q[:3])
        w, n, x = mpf(w), mpf(n), mpf(x)
        nn = -n1 - mpmath.quad(lambda _s: n, [0, x])
        vv = v1 + mpmath.quad(lambda _s: w, [0, x])
        mm = -m1 + mpmath.quad(lambda s: v1 + w * s, [0, x])
        return [nn, vv, mm]


def section_deflection(d: tuple, e: float, i: float, w: float, *station: float) -> tuple:
    """Route O: [u, v] at x: linear and Hermite interpolation plus the fixed-end particular.

    The station arguments are the member length and x.
    """
    length, x = station
    finite("d", *d)
    positive("e", e)
    positive("i", i)
    finite("w", w)
    check_station(length, x)
    with mp.workdps(O_DPS):
        el = mpf(length)
        dd = [mpf(v) for v in d]
        xi = mpf(x) / el
        eta = (el - mpf(x)) / el
        u = dd[0] * eta + dd[3] * xi
        n = (eta * eta * (1 + 2 * xi), el * xi * eta * eta, xi * xi * (3 - 2 * xi),
             -el * xi * xi * eta)
        terms = [n[0] * dd[1], n[1] * dd[2], n[2] * dd[4], n[3] * dd[5]]
        part = mpf(w) * (mpf(x) * (el - mpf(x))) ** 2 / (24 * mpf(e) * mpf(i))
        v = mpmath.fsum(terms) + part
        sc = [abs(dd[0] * eta) + abs(dd[3] * xi), mpmath.fsum(abs(t) for t in terms) + abs(part)]
        return [u, v], sc


def section_deflection_s(d: tuple, e: float, i: float, w: float, *station: float) -> list:
    """Route S: expanded Hermite polynomials and the double integral of the fixed-end moment.

    The station arguments are the member length and x.
    """
    length, x = station
    with mp.workdps(S_DPS):
        el = mpf(length)
        dd = [mpf(v) for v in d]
        xi = mpf(x) / el
        u = dd[0] + (dd[3] - dd[0]) * xi
        v = (poly_eval(HERMITE[0], xi) * dd[1] + el * poly_eval(HERMITE[1], xi) * dd[2]
             + poly_eval(HERMITE[2], xi) * dd[4] + el * poly_eval(HERMITE[3], xi) * dd[5])
        # The moment (v'' = M / EI) of a fixed-fixed beam: w (L^2 - 6 s L + 6 s^2) / 12.
        moment = (mpf(w) * el * el / 12, -mpf(w) * el / 2, mpf(w) / 2)
        curv = tuple(c / (mpf(e) * mpf(i)) for c in moment)
        v += poly_eval(poly_int(poly_int(curv)), mpf(x))
        return [u, v]


# ---------------------------------------------------------------- structures


@dataclass
class Model:
    """A truss (dofs 2) or a frame (dofs 3), in the order of the fixture layout."""

    dofs: int
    nodes: list
    elems: list  # truss: (start, end, e, a); frame: (start, end, e, a, i, release)
    supports: list  # truss: (node, fx, fy, kx, ky); frame: (node, fx, fy, fr, kx, ky, kr)
    loads: list  # truss: (node, fx, fy); frame: (node, fx, fy, mz)
    mloads: list = field(default_factory=list)  # frame: (member, f0..f5)


def check_elements(m: Model) -> None:
    """Return the input rules of the bars or members of a model."""
    nn = len(m.nodes)
    elem_name = "bars" if m.dofs == 2 else "members"
    for el in m.elems:
        st, en = int(el[0]), int(el[1])
        if st >= nn or en >= nn or st == en:
            raise InvalidError(elem_name)
        for v in el[2 : 4 if m.dofs == 2 else 5]:
            positive(elem_name, v)
        if m.nodes[st] == m.nodes[en]:
            raise InvalidError(elem_name)


def check_model(m: Model) -> None:
    """Return the input rules of a truss or a frame, in the order of the stub doc."""
    nn = len(m.nodes)
    for p in m.nodes:
        finite("nodes", *p)
    check_elements(m)
    for sup in m.supports:
        if int(sup[0]) >= nn:
            raise InvalidError(name="supports")
        fix = sup[1 : 1 + m.dofs]
        spr = sup[1 + m.dofs :]
        finite("supports", *spr)
        if any(k < 0 for k in spr) or any(f and k > 0 for f, k in zip(fix, spr, strict=True)):
            raise InvalidError(name="supports")
    for ld in m.loads:
        if int(ld[0]) >= nn:
            raise InvalidError(name="loads")
        finite("loads", *ld[1:])
    for ml in m.mloads:
        if int(ml[0]) >= len(m.elems):
            raise InvalidError(name="member_loads")
        finite("member_loads", *ml[1:])


def element_global(m: Model, el: tuple, dps: int, *, atan: bool) -> tuple:
    """(global matrix, T, local k) of one element; route S uses atan2 and the flexibility."""
    with mp.workdps(dps):
        p0, p1 = m.nodes[int(el[0])], m.nodes[int(el[1])]
        dx = mpf(p1[0]) - mpf(p0[0])
        dy = mpf(p1[1]) - mpf(p0[1])
        length = mpmath.hypot(dx, dy)
        if atan:
            ang = mpmath.atan2(dy, dx)
            c, s = mpmath.cos(ang), mpmath.sin(ang)
        else:
            c, s = dx / length, dy / length
        if m.dofs == 2:
            p = mpf(el[2]) * mpf(el[3]) / length
            k = mpmath.matrix([[p, 0, -p, 0], [0, 0, 0, 0], [-p, 0, p, 0], [0, 0, 0, 0]])
            t = mpmath.matrix([[c, s, 0, 0], [-s, c, 0, 0], [0, 0, c, s], [0, 0, -s, c]])
            return t.T * k * t, t, k
        if atan:
            kl = frame_local_stiffness_s(el[2], el[3], el[4], length)
        else:
            kl = local_matrix(*parts(el[2], el[3], el[4], length))
        for r in RELEASE_INDEX[int(el[5])]:
            kl = condense(kl, r)
        k = mpmath.matrix(kl)
        t = rotation(c, s, 6)
        return t.T * k * t, t, k


def member_fef(m: Model, index: int, dps: int) -> mpmath.matrix:
    """Return the sum of the fixed-end forces of a member, condensed by its release (local)."""
    with mp.workdps(dps):
        el = m.elems[index]
        total = [mpf(0)] * 6
        for ml in m.mloads:
            if int(ml[0]) == index:
                total = [t + mpf(v) for t, v in zip(total, ml[1:], strict=True)]
        p0, p1 = m.nodes[int(el[0])], m.nodes[int(el[1])]
        length = mpmath.hypot(mpf(p1[0]) - mpf(p0[0]), mpf(p1[1]) - mpf(p0[1]))
        kl = local_matrix(*parts(1.0, 1.0, 1.0, length))
        for r in RELEASE_INDEX[int(el[5])]:
            total = [total[j] - kl[j][r] * total[r] / kl[r][r] for j in range(6)]
            kl = condense(kl, r)
            total[r] = mpf(0)
        return mpmath.matrix(total)


def assemble(m: Model, dps: int, *, atan: bool) -> tuple:
    """Full K, the load vector P - T^T fef, the per-element data."""
    with mp.workdps(dps):
        n = m.dofs * len(m.nodes)
        big_k = mpmath.matrix(n, n)
        load = mpmath.matrix(n, 1)
        data = []
        for idx, el in enumerate(m.elems):
            kg, t, k = element_global(m, el, dps, atan=atan)
            f = member_fef(m, idx, dps) if m.dofs == 3 else mpmath.matrix(4, 1)
            fg = t.T * f
            dof = [m.dofs * int(el[0]) + j for j in range(m.dofs)]
            dof += [m.dofs * int(el[1]) + j for j in range(m.dofs)]
            for a, da in enumerate(dof):
                load[da] -= fg[a]
                for b, db in enumerate(dof):
                    big_k[da, db] += kg[a, b]
            data.append((dof, kg, fg, t, k, f))
        for ld in m.loads:
            for j in range(m.dofs):
                load[m.dofs * int(ld[0]) + j] += mpf(ld[1 + j])
        return big_k, load, data


def restraints(m: Model) -> tuple:
    """Return (fixed flags, spring values) per global degree of freedom."""
    n = m.dofs * len(m.nodes)
    fixed = [False] * n
    spring = [mpf(0)] * n
    for sup in m.supports:
        for j in range(m.dofs):
            d = m.dofs * int(sup[0]) + j
            fixed[d] = fixed[d] or bool(sup[1 + j])
            spring[d] += mpf(sup[1 + m.dofs + j])
    return fixed, spring


def singular(kff: mpmath.matrix) -> bool:
    """Return an LDL^T pivot test at the working precision (a mechanism has a zero pivot)."""
    n = kff.rows
    a = kff.copy()
    for j in range(n):
        d = a[j, j]
        if d <= PIVOT_TOL * kff[j, j]:
            return True
        for i in range(j + 1, n):
            f = a[i, j] / d
            for c in range(j, n):
                a[i, c] -= f * a[j, c]
    return False


def solve(m: Model, *, route: str) -> dict:
    """Displacements, reactions and element end forces (local) of a model.

    Route O: 60 digits, given node order, reactions K u - load. Route S: 100 digits, the node
    numbers reversed, reactions from the element end forces.
    """
    check_model(m)
    if route == "S":
        nn = len(m.nodes)
        perm = list(range(nn))[::-1]
        rev = Model(
            m.dofs,
            [m.nodes[perm[i]] for i in range(nn)],
            [(perm[int(e[0])], perm[int(e[1])], *e[2:]) for e in m.elems],
            [(perm[int(s[0])], *s[1:]) for s in m.supports],
            [(perm[int(ld[0])], *ld[1:]) for ld in m.loads],
            m.mloads,
        )
        res = solve_core(rev, S_DPS, atan=True, element_reactions=True)
        back = {}
        for key in ("disp", "react"):
            vec = res[key]
            out = [mpf(0)] * len(vec)
            for i in range(nn):
                for j in range(m.dofs):
                    out[m.dofs * i + j] = vec[m.dofs * perm[i] + j]
            back[key] = out
        back["end"] = res["end"]
        return back
    return solve_core(m, O_DPS, atan=False, element_reactions=False)


def solve_core(m: Model, dps: int, *, atan: bool, element_reactions: bool) -> dict:
    """Solve one model at the given precision."""
    with mp.workdps(dps):
        big_k, load, data = assemble(m, dps, atan=atan)
        fixed, spring = restraints(m)
        n = len(fixed)
        free = [d for d in range(n) if not fixed[d]]
        kff = mpmath.matrix(len(free), len(free))
        rhs = mpmath.matrix(len(free), 1)
        for a, da in enumerate(free):
            rhs[a] = load[da]
            for b, db in enumerate(free):
                kff[a, b] = big_k[da, db]
            kff[a, a] += spring[da]
        if free and singular(kff):
            raise UnstableError
        uf = mpmath.lu_solve(kff, rhs) if free else []
        u = [mpf(0)] * n
        for a, da in enumerate(free):
            u[da] = uf[a]
        ends = []
        for dof, _, _, t, k, f in data:
            ue = mpmath.matrix([u[d] for d in dof])
            ends.append(k * (t * ue) + f)
        if element_reactions:
            react = element_react(m, data, ends, n)
        else:
            ku = big_k * mpmath.matrix(u)
            react = [ku[d] - load[d] for d in range(n)]
        for d in range(n):
            if not fixed[d]:
                react[d] = -spring[d] * u[d]
        return {"disp": u, "react": react, "end": [[q[r] for r in range(q.rows)] for q in ends]}


def element_react(m: Model, data: list, ends: list, n: int) -> list:
    """Return the reactions from the element end forces, minus the nodal loads."""
    react = [mpf(0)] * n
    for (dof, _, _, t, _, _), q in zip(data, ends, strict=True):
        qg = t.T * q
        for a, da in enumerate(dof):
            react[da] += qg[a]
    pload = [mpf(0)] * n
    for ld in m.loads:
        for j in range(m.dofs):
            pload[m.dofs * int(ld[0]) + j] += mpf(ld[1 + j])
    return [react[d] - pload[d] for d in range(n)]
