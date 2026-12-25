# Methods of src/fixed_end.rs

Shared starting equations. The result is `[N1, V1, M1, N2, V2, M2]` in local axes (forces and moments that the fixed ends apply to the member). A load is positive along local `y`, a couple counterclockwise. With `xi = x / l`, `eta = (l - x) / l` the Hermite functions are `N1 = eta^2 (1 + 2 xi)`, `N2 = l xi eta^2`, `N3 = xi^2 (3 - 2 xi)`, `N4 = -l xi^2 eta`. The fixed-end forces are minus the work-equivalent end loads: `V1 = -integral w N1`, `M1 = -integral w N2`, `V2 = -integral w N3`, `M2 = -integral w N4`; a point load `p` at `a` uses `-p N_k(a)`; a couple `m` at `a` uses `-m N_k'(a)`.

## fef_uniform

Gives the fixed-end forces of a uniform transverse load `w` over the length `l`.

Equation: `[0, -w l / 2, -w l^2 / 12, 0, -w l / 2, w l^2 / 12]`.

Steps: check `w` finite and `l` positive; `wl = w l`; `v = -wl / 2`; `m = wl l / 12`; result `[0, v, -m, 0, v, m]`; each value finite (`Error::NoValue`).

Range and errors: `Error::InvalidInput` for `w`, `l`.

Derivation: with `x = l xi`, `N1 = 1 - 3 xi^2 + 2 xi^3` integrates to `l (1 - 1 + 1/2) = l / 2`; `N2 = l (xi - 2 xi^2 + xi^3)` to `l^2 (1/2 - 2/3 + 1/4) = l^2 / 12`; `N3 = 3 xi^2 - 2 xi^3` to `l (1 - 1/2) = l / 2`; `N4 = -l (xi^2 - xi^3)` to `-l^2 (1/3 - 1/4) = -l^2 / 12`. Multiplying by `-w` gives `V1 = -w l / 2`, `M1 = -w l^2 / 12`, `V2 = -w l / 2`, `M2 = +w l^2 / 12`.

## fef_partial_uniform

Gives the fixed-end forces of a uniform load `w` on the part `a` to `b` of the member.

Equation: `V1 = -integral over [a, b] of w N1 dx`, and the same for `M1` (`N2`), `V2` (`N3`), `M2` (`N4`); the axial entries are 0.

Steps: check `w` finite, `l` positive, `a` finite with `0 <= a <= l`, `b` finite with `a < b <= l`; `half = (b - a) / 2`, `mid = a + half`, `r = sqrt(0.6) half`; the three points `mid - r`, `mid`, `mid + r` with the weights `5/9`, `8/9`, `5/9`; for each point add `weight (w N_k(x))` to the sum `k`; multiply each sum by `half`; the result is `[0, -s1, -s2, 0, -s3, -s4]`.

Range and errors: `Error::InvalidInput` for `w`, `l`, `a`, `b` in that order.

Derivation: each `N_k` is a polynomial of degree 3. The three-point Gauss-Legendre rule on `[a, b]` (nodes `mid + half t` with `t = -sqrt(3/5), 0, sqrt(3/5)`, weights `5/9, 8/9, 5/9`, multiplied by `half`) is exact for every polynomial of degree 5 or less; this is the starting fact. So it gives the exact integral of `w N_k` over `[a, b]`; the signs follow from the starting equations above.

## fef_point

Gives the fixed-end forces of a transverse point load `p` at the distance `a` from the start.

Equation: `[0, -p N1(a), -p N2(a), 0, -p N3(a), -p N4(a)]`.

Steps: check `p` finite, `l` positive, `a` finite with `0 <= a <= l`; `xi = a / l`, `eta = (l - a) / l`; the four Hermite values; the products; each value finite.

Range and errors: `Error::InvalidInput` for `p`, `l`, `a`. The factored form of `N_k` keeps its digits near the ends.

Derivation: the work-equivalent end load of a point load is `p N_k(a)` (virtual work of the load on the Hermite displacement); the fixed-end force is minus that.

## fef_couple

Gives the fixed-end forces of a counterclockwise couple `m` at the distance `a`.

Equation: `[0, -m N1'(a), -m N2'(a), 0, -m N3'(a), -m N4'(a)]` with `N1' = -6 xi eta / l`, `N2' = eta (1 - 3 xi)`, `N3' = 6 xi eta / l`, `N4' = xi (3 xi - 2)`.

Steps: check `m` finite, `l` positive, `a` finite with `0 <= a <= l`; `d1 = -(6 (xi eta)) / l`; `d2 = eta (((l - 2a) - a) / l)`; `d3 = 6 (xi eta) / l`; `d4 = xi (((2a - l) + (a - l)) / l)`; the products with `-m`; each value finite.

Range and errors: `Error::InvalidInput` for `m`, `l`, `a`.

Derivation: the work of a couple on the displacement is `m v'(a)`, so the work-equivalent end loads are `m N_k'(a)`. With `d/dx = (1/l) d/d xi` and `d eta / d xi = -1`: `N1' = (-6 xi + 6 xi^2) / l = -6 xi eta / l`; `N2' = eta^2 - 2 xi eta = eta (1 - 3 xi)`; `N3' = 6 xi eta / l`; `N4' = -2 xi eta + xi^2 = xi (3 xi - 2)`. The code writes `1 - 3 xi` and `3 xi - 2` as differences of lengths so that they do not lose digits.
