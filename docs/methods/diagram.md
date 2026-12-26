# Methods of src/diagram.rs

Shared starting equations. The station `x` is the distance from the start node along local `x`. Conventions: `N` tension positive, `V = V1 + w x` and `dM/dx = V` (beam convention), `q[0..3] = [N1, V1, M1]` are the start end forces from `member_end_forces`; the load `w` is transverse (local `y`) and `n` is axial, both uniform over the whole length.

## section_forces

Gives `[N, V, M]` at `x` for a member with uniform loads `w` and `n`.

Equation: `[N, V, M] = [-(N1 + n x), V1 + w x, x (V1 + w x / 2) - M1]`.

Steps: check every value of `q`, then `w`, `n`, `l` (positive), `x` (`0 <= x <= l`); the three expressions; each value finite (`Error::NoValue`). The values `q[3..6]` are not used.

Range and errors: `Error::InvalidInput` for `q`, `w`, `n`, `l`, `x` in that order.

Derivation: take the free body from the start to `x`. The axial force obeys `dN/dx = -n` with `N(0) = -N1` (the start force `N1` acts on the member, tension is the opposite sign), so `N = -(N1 + n x)`. The shear is `V(x) = V1 + w x` by the starting equation. The moment obeys `dM/dx = V` with `M(0) = -M1` (the start moment acts on the member, the section moment has the opposite sign), so `M = -M1 + V1 x + w x^2 / 2 = x (V1 + w x / 2) - M1`.

## section_deflection

Gives `[u, v]` at `x` from the local end displacements `d`, the stiffness `e`, `i` and the uniform load `w`.

Equation: `u = u1 eta + u2 xi`; `v = N1 v1 + N2 theta1 + N3 v2 + N4 theta2 + w (x (l - x))^2 / (24 E I)` with `xi = x / l`, `eta = (l - x) / l` and the Hermite functions `N1 = eta^2 (1 + 2 xi)`, `N2 = l xi eta^2`, `N3 = xi^2 (3 - 2 xi)`, `N4 = -l xi^2 eta`.

Steps: check `d`, `e`, `i` positive, `w`, `l`, `x`; `t = x (l - x)`; `part = w / (24 e) / i * (t t)`; the Hermite values; the sum in the order `N1 v1`, `N2 theta1`, `N3 v2`, `N4 theta2`, `part`.

Range and errors: `Error::InvalidInput` for `d`, `e`, `i`, `w`, `l`, `x`; `Error::NoValue` for a non-finite result.

Derivation: the end displacements give the homogeneous solution of `E I v'''' = 0`, a cubic, which is the Hermite interpolation of the four end values. For the load, take the beam with both ends fixed: `E I v'''' = w` has the solution `v = w x^2 (l - x)^2 / (24 E I)`, because the fourth derivative of `x^4` is 24, and `v(0) = v'(0) = v(l) = v'(l) = 0`. The sum is the solution for the end displacements plus the fixed-fixed deflection. The axial displacement is linear between `u1` and `u2`.

## section_forces_point

Gives `[N, V, M]` at `x` for a point load `p` at `a` (signature `q, p, a, l, x`).

Equation: `[N, V, M] = [-N1, V1 + R, x V1 - M1 + p (x - a)]` with `R = p` for `x > a` and `R = 0` otherwise (the term `p (x - a)` is 0 for `x <= a`).

Steps: check `q`, `p` finite, `a` finite and not negative, `l` finite, positive and not less than `a`, `x` finite with `0 <= x <= l`; `(r, mw) = (p, p (x - a))` if `x > a`, else `(0, 0)`; the three values; each value finite.

Range and errors: `Error::InvalidInput` for `q`, `p`, `a`, `l`, `x` in that order; `Error::NoValue` for a non-finite result. At `x = a` the value on the start side is returned (`x > a` is strict).

Derivation: take the free body of the member between the start and the cut at `x`, with the conventions of `section_forces`. The start end forces act on the body as `q = [N1, V1, M1]` (force along local `x`, force along local `y`, moment, counterclockwise positive). The cut carries the internal forces `N`, `V`, `M` with the sign rule of the code (`N` tension, `V` and `M` of the beam convention `dM/dx = V`). Axial equilibrium: no axial load is on the member, so `N = -N1`. Transverse equilibrium: the section shear is the start shear plus the transverse load on the body, `V = V1 + r`, where `r` is the part of the transverse load on `[0, x]`; for the point load `r = p` if `a < x` and `r = 0` if `x <= a` (this is the sign rule of the code, `V = V1 + w x` for a uniform load). Moment equilibrium about the cut: the start force `V1` has the arm `x`, the start moment enters with its sign as `-M1`, and the load enters with its arm `x - a`, so `M = x V1 - M1 + r (x - a)`. This is the same result as integrating `dM/dx = V` from the start with `M(0) = -M1`: `V` is `V1` up to `a` and `V1 + p` after it, so `M = -M1 + V1 x + p (x - a)` for `x > a`. The load term is continuous at `a` (it is 0 there), the shear jumps by `p`. With `p = 0` the result is `section_forces` with `w = n = 0`.

## section_forces_linear

Gives `[N, V, M]` at `x` for a partial linear load `w1` at `a` to `w2` at `b` (signature `q, w1, w2, a, b, l, x`).

Equation: `N = -N1`, `V = V1 + R`, `M = x V1 - M1 + Mw`. With `t = min(max(x, a), b) - a` and `wx = w1 + (w2 - w1) t / (b - a)`: `R = t (w1 + wx) / 2` and `Mw = t^2 (2 w1 + wx) / 6 + (x - a - t) R`.

Steps: check `q`, `w1`, `w2` finite, `a` finite and not negative, `b` finite and greater than `a`, `l` finite, positive and not less than `b`, `x` in `[0, l]`; `t` (0 for `x <= a`, `x - a` for `a < x < b`, `b - a` for `x >= b`); `wx`; `R`; `Mw`; each value finite.

Range and errors: `Error::InvalidInput` for `q`, `w1`, `w2`, `a`, `b`, `l`, `x` in that order; `Error::NoValue` for a non-finite result.

Derivation: take the free body from the start to the cut at `x`, as for `section_forces_point`: `N = -N1`, `V = V1 + R`, `M = x V1 - M1 + Mw`, where `R` is the resultant of the load on `[0, x]` and `Mw` its moment about the cut. The load is `w(s) = w1 + (w2 - w1) (s - a) / (b - a)` for `a <= s <= b` and 0 outside. Only the part from `a` to `e = min(x, b)` lies on the body; set `t = e - a` (0 if `x <= a`) and `wx = w(e)`. Resultant: `R = integral from 0 to t of (w1 + (wx - w1) u / t) du = t w1 + t (wx - w1) / 2 = t (w1 + wx) / 2` (the load is linear on the part, so `w(a + u) = w1 + (wx - w1) u / t`). Moment about the cut at `x`: a load element at `s = a + u` has the arm `x - a - u`, so `Mw = integral of w(a + u) (x - a - u) du`. Write the arm as `(x - a - t) + (t - u)`. The first part gives `(x - a - t) R`. The second part is `integral from 0 to t of (w1 + (wx - w1) u / t) (t - u) du = w1 t^2 / 2 + (wx - w1) (t^2 / 2 - t^2 / 3) = w1 t^2 / 2 + (wx - w1) t^2 / 6 = t^2 (2 w1 + wx) / 6`, using `integral of (t - u) du = t^2 / 2` and `integral of u (t - u) du = t^3 / 6` (divided by `t`). The sum is the `Mw` of the code. For `x <= a` all terms are 0; for `x >= b` the term `x - a - t = x - b` is the arm of the whole resultant from the end of the load. With `w1 = w2 = w` the result is `R = w t` and `Mw = w t^2 / 2 + w t (x - a - t)`, the uniform partial load.

## section_forces_couple

Gives `[N, V, M]` at `x` under a counterclockwise couple `m` at `a` (signature `q, m, a, l, x`).

Equation: `[N, V, M] = [-N1, V1, x V1 - M1 - m]` for `x > a`, and `[-N1, V1, x V1 - M1]` for `x <= a`.

Steps: check `q`, `m` finite, `l` finite and positive, `a` finite with `0 <= a <= l`; call `section_forces` with `w = n = 0` (this checks `x`); subtract `m` from `M` when `x > a`; each value finite.

Range and errors: `Error::InvalidInput` for `q`, `m`, `l`, `a`, `x` in that order; `Error::NoValue` for a non-finite result. At `x = a` the value of the start side is returned.

Derivation: take the free body from the start to the cut at `x`. A concentrated couple has no resultant force, so `N` and `V` are those of the unloaded member: `N = -N1`, `V = V1`. Its moment about any point is `m`, whatever the arm. The unloaded moment is `x V1 - M1` (see `section_forces` with `w = 0`). The couple, counterclockwise on the body, enters the equilibrium of the body in the same way as the start moment `M1`, that is with the sign `-m` in the section moment of the beam convention (`M = -M1 + ...`), and only when the couple lies on the body, which is when `a < x`. Equivalent: `dM/dx = V` holds on each side of `a`, and `M` has the jump `-m` at `a` (the moment equation of the cut passes the couple). So `M = x V1 - M1 - m` for `x > a`.

## section_deflection_point

Gives `[u, v]` at `x` under a transverse point load `p` at `a` (signature `d, e, i, p, a, l, x`).

Equation: `u` as `section_deflection`; `v = v_h + (x^2 (-F2 / 2 + F1 x / 6) + p z^3 / 6) / (E I)` with `z = max(x - a, 0)`, `(F1, F2) = (q[1], q[2])` of `fef_point(p, a, l)` and `v_h` the Hermite value of `section_deflection` with `w = 0`. The load part is added only for `0 < x < l`.

Steps: check `d`, `e`, `i`; `q = fef_point(p, a, l)` (checks `p`, `a`, `l`); `v = section_deflection(d, e, i, 0, l, x)`; for `0 < x < l`: `z`, `moment_integral(q, x)`, the cubic term, division by `e` then by `i`; each value finite.

Range and errors: `Error::InvalidInput` for `d`, `e`, `i`, `p`, `l`, `a`, `x` in that order; `Error::NoValue` for a non-finite result.

Derivation: `E I v'' = M(x)` (Euler-Bernoulli), `E A u' = N(x)`. Write the member as the member with both ends fixed (`v = v' = 0` at both ends) plus the member with the end displacements `d` and no load. The unloaded member gives the Hermite cubic `v_h` (the solution of `E I v'''' = 0` that takes the four end values), and `u` is linear between `u1` and `u2`. For the fixed-fixed member under the point load, the moment is that of `section_forces_point` with `q = fef_point`: `M(x) = V1 x - M1 + p (x - a)_+` (the terms `N` do not enter the bending). Integrate twice from the start with `v(0) = 0`, `v'(0) = 0`: `E I v'(x) = -M1 x + V1 x^2 / 2 + p (x - a)_+^2 / 2` and `E I v(x) = -M1 x^2 / 2 + V1 x^3 / 6 + p (x - a)_+^3 / 6`. The first two terms are the code's `x^2 (-M1 / 2 + V1 x / 6)`. The last term, `p (x - a)^3 / 6` for `x > a`, is the double integral of the ramp `p (x - a)_+`: one integration gives `p (x - a)^2 / 2`, the second `p (x - a)^3 / 6`. Because `fef_point` are the end forces of the fixed-fixed member, `v(l) = v'(l) = 0` holds, so the sum with `v_h` has the end values `d`. The case `x = 0` or `x = l` has no load part.

## section_deflection_couple

Gives `[u, v]` at `x` under a counterclockwise couple `m` at `a` (signature `d, e, i, m, a, l, x`).

Equation: as `section_deflection_point` with the load part `(x^2 (-F2 / 2 + F1 x / 6) - m z^2 / 2) / (E I)`, `z = max(x - a, 0)`, `(F1, F2) = (q[1], q[2])` of `fef_couple(m, a, l)`.

Steps: check `d`, `e`, `i`; `q = fef_couple(m, a, l)`; Hermite part with `w = 0`; for `0 < x < l` the load part; each value finite.

Range and errors: `Error::InvalidInput` for `d`, `e`, `i`, `m`, `l`, `a`, `x` in that order; `Error::NoValue` for a non-finite result.

Derivation: as for `section_deflection_point`, with `E I v'' = M`. For the fixed-fixed member under the couple, the moment is `M(x) = V1 x - M1 - m (x > a)` (see `section_forces_couple`). Integrate twice from the start with zero value and slope: `E I v = -M1 x^2 / 2 + V1 x^3 / 6 - m (x - a)_+^2 / 2`, because one integration of the step `-m` for `x > a` is the ramp `-m (x - a)_+` and a second gives `-m (x - a)_+^2 / 2`. The first two terms are the code's `moment_integral`. The fixed-fixed end forces `fef_couple` make `v(l) = v'(l) = 0`; adding the Hermite value `v_h` of the end displacements `d` gives the full `v`. The axial `u` is the linear one of `section_deflection`.

## section_deflection_linear

Gives `[u, v]` at `x` under a load that varies from `w1` at `a` to `w2` at `b` (arguments `d, e, i, load, l, x`; `load` is a `LinearLoad`).

Equation: `v = v_h + (x^2 (-F2 / 2 + F1 x / 6) + L(x - a) - L(x - b)) / (E I)` with `L(z) = z_+^4 (w1 / 24 + s z_+ / 120)` for the start and `L_b(z) = z_+^4 (w2 / 24 + s z_+ / 120)` for the end, `s = (w2 - w1) / (b - a)`, `(F1, F2) = (q[1], q[2])` of `fef_linear(w1, w2, a, b, l)`; `z_+ = max(z, 0)`.

Steps: check `d`, `e`, `i`; `q = fef_linear`; Hermite part with `w = 0`; for `0 < x < l`: `za = (x - a)_+`, `zb = (x - b)_+`, `slope`, the two quartic-quintic terms, `moment_integral`; each value finite.

Range and errors: `Error::InvalidInput` for `d`, `e`, `i`, `w1`, `w2`, `l`, `a`, `b`, `x` in that order; `Error::NoValue` for a non-finite result.

Derivation: `E I v'''' = w(x)` for the load. Write the load as a ramp that starts at `a` and is cancelled at `b`: `w(x) = [w1 + s (x - a)] H(x - a) - [w2 + s (x - b)] H(x - b)`, with `H` the step, `s = (w2 - w1) / (b - a)` and `w2 = w1 + s (b - a)` (the sum is the linear load between `a` and `b`, and 0 outside, because the line `w1 + s (x - a)` equals `w2 + s (x - b)`). Four integrations of a term `w0 H(x - c)` give `w0 (x - c)_+^4 / 24`, and of `s (x - c) H(x - c)` give `s (x - c)_+^5 / 120`. So the load part of `E I v` is `(x - a)_+^4 (w1 / 24 + s (x - a)_+ / 120) - (x - b)_+^4 (w2 / 24 + s (x - b)_+ / 120)`, the code's expression. The rest of the particular solution is the polynomial of degree 3 fixed by the start conditions `v(0) = v'(0) = 0`, with the shear `V1` and moment `-M1` of the fixed-fixed member at the start: `x^2 (-M1 / 2 + V1 x / 6)`. The fixed-fixed end forces `fef_linear` make `v(l) = v'(l) = 0`. Adding the Hermite part `v_h` for the end displacements gives `v`. Check: for `w1 = w2`, `s = 0` and the sum is `w ((x - a)_+^4 - (x - b)_+^4) / 24`, the partial uniform load.

