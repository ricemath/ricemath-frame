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

Gives `[N, V, M]` at `x` for a point load `p` at `a` (signature `q, p, a, l, x`). Not derived or cited yet.

## section_forces_linear

Gives `[N, V, M]` at `x` for a partial linear load. Not derived or cited yet.

## section_forces_couple

Gives `[N, V, M]` at `x` under a counterclockwise couple `m` at `a`. Not derived or cited yet.

## section_deflection_point

Gives `[u, v]` at `x` under a transverse point load `p` at `a`. Not derived or cited yet.

## section_deflection_couple

Gives `[u, v]` at `x` under a counterclockwise couple `m` at `a`. Not derived or cited yet.

## section_deflection_linear

Gives `[u, v]` at `x` under a load that varies from `w1` at `a` to `w2` at `b`. Not derived or cited yet.
