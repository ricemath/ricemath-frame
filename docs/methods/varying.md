# Methods of src/varying.rs

Shared starting equations. The result is `[N1, V1, M1, N2, V2, M2]` in local axes (forces and moments that the fixed ends apply to the member). A transverse load is positive along local `y`, an axial load along local `x`; `a`, `b` are distances from the start. With `xi = x / l`, `eta = (l - x) / l` the Hermite functions are `N1 = eta^2 (1 + 2 xi)`, `N2 = l xi eta^2`, `N3 = xi^2 (3 - 2 xi)`, `N4 = -l xi^2 eta`, and the axial shape functions are `eta` (start) and `xi` (end). The fixed-end forces are minus the work-equivalent end loads: `V1 = -integral w N1`, `M1 = -integral w N2`, `V2 = -integral w N3`, `M2 = -integral w N4`, and `N1 = -integral n eta`, `N2 = -integral n xi` for an axial load `n`.

## fef_linear

Gives the fixed-end forces of a transverse load that is `w1` at `x = a` and `w2` at `x = b`, linear between, and zero outside `[a, b]`.

Equation: `w(x) = (w1 + w2) / 2 + (w2 - w1) / 2 t` with `t = (x - mid) / half`, `mid = (a + b) / 2`, `half = (b - a) / 2`; `V1 = -integral over [a, b] of w N1 dx`, and the same for `M1` (`N2`), `V2` (`N3`), `M2` (`N4`); the axial entries are 0. Load in force/length, `l`, `a`, `b` in length; moments in force x length.

Steps: check `w1`, `w2` finite, `l` positive, `a` finite and at least 0, `b` finite with `a < b <= l`; `half = (b - a) / 2`, `mid = a + half`, `r0 = sqrt(0.6)`, `r = r0 half`; the points `mid - r`, `mid`, `mid + r` with the weights `5/9`, `8/9`, `5/9` and `t = -r0, 0, r0`; at each point the load, then `xi = x / l`, `eta = (l - x) / l` and the four Hermite values; add `weight (load N_k)` to the sum `k`; multiply each sum by `half`; the result is `[0, -s1, -s2, 0, -s3, -s4]`; each value finite (`Error::NoValue`).

Range and errors: `Error::InvalidInput` for `w1`, `w2`, `l`, `a`, `b` in that order; `Error::NoValue` for a result that is not finite.

Derivation: the load is a polynomial of degree 1 and each `N_k` is a polynomial of degree 3, so the product has degree 4. The three-point Gauss-Legendre rule on `[a, b]` (nodes `mid + half t` with `t = -sqrt(3/5), 0, sqrt(3/5)`, weights `5/9, 8/9, 5/9`, multiplied by `half`) is exact for every polynomial of degree 5 or less; this is the starting fact. So the sums are the exact integrals over `[a, b]`; the signs follow from the starting equations above.

## fef_axial_uniform

Gives the fixed-end forces of a uniform axial load `n` (force/length) over the whole length `l`.

Equation: `[-n l / 2, 0, 0, -n l / 2, 0, 0]`.

Steps: check `n` finite and `l` positive; `v = -(n l) / 2`; result `[v, 0, 0, v, 0, 0]`; each value finite.

Range and errors: `Error::InvalidInput` for `n`, `l` in that order; `Error::NoValue` for a result that is not finite.

Derivation: with `x = l xi` the integral of `eta` over the length is `l (1 - 1/2) = l / 2` and that of `xi` is `l / 2`. Multiplying by `-n` gives `N1 = N2 = -n l / 2`.

## fef_axial_point

Gives the fixed-end forces of an axial point load `p` at the distance `a` from the start.

Equation: `[-p (l - a) / l, 0, 0, -p a / l, 0, 0]`.

Steps: check `p` finite, `l` positive, `a` finite with `0 <= a <= l`; start entry `-(p ((l - a) / l))`, end entry `-(p (a / l))`; the other entries 0; each value finite.

Range and errors: `Error::InvalidInput` for `p`, `l`, `a` in that order; `Error::NoValue` for a result that is not finite. A load at an end is valid.

Derivation: the work-equivalent end load of an axial point load is `p` times the axial shape value at `a`: `p eta(a) = p (l - a) / l` at the start and `p xi(a) = p a / l` at the end. The fixed-end force is minus that.
