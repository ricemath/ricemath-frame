# Methods of src/projection.rs

## local_load

Turns a distributed load `(qx, qy)` per member length in global axes into the components `[wx, wy]` along and across the member.

Equation: `wx = c qx + s qy`, `wy = c qy - s qx`; `(c, s)` are the direction cosines of the member. Unit: force per length.

Steps: check `qx`, `qy` finite; `(c, s, l) = direction(start, end)` with `dx = x2 - x1`, `dy = y2 - y1`, `l = hypot(dx, dy)`, `c = dx / l`, `s = dy / l`; then the two products and sums above. The result must be finite (`Error::NoValue`).

Range and errors: `Error::InvalidInput` for non-finite `qx`, `qy`, `start`, `end` or coincident end points.

Derivation: the local axis `x` is the unit vector `(c, s)` and the local axis `y` is `(-s, c)`. The component of the load `(qx, qy)` along an axis is the dot product with its unit vector: `wx = (qx, qy) . (c, s)` and `wy = (qx, qy) . (-s, c)`.

## projected_load

Turns a vertical load `qy` per horizontal projected length into local components per member length.

Equation: `w = qy |c|`; `[wx, wy] = [s w, c w]`.

Steps: check `qy` finite; `(c, s, l)` as in `local_load`; `w = qy * |c|`; result `[s w, c w]`; the result must be finite.

Range and errors: as `local_load`; a vertical member (`c = 0`) gets zero.

Derivation: a member of length `l` covers the horizontal length `l |c|`. The load on it is `qy l |c|`, so per member length it is `w = qy |c|`, acting vertically as the global vector `(0, w)`. Its components along `(c, s)` and `(-s, c)` are `s w` and `c w`.
