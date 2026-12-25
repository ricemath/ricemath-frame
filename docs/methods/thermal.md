# Methods of src/thermal.rs

## fef_thermal

Gives the local fixed-end forces `[N1, V1, M1, N2, V2, M2]` of a member with a uniform temperature change `dt` and a temperature difference `dt_grad` (top minus bottom) over the depth `depth`.

Equations: `nn = E A alpha dt`, `mm = E I alpha dt_grad / depth`, result `[nn, 0, -mm, -nn, 0, mm]`. Units: force and force times length.

Steps: check `e`, `a`, `i` finite and positive, `alpha`, `dt`, `dt_grad` finite, `depth` finite and positive; `nn = e * a * (alpha * dt)`; `mm = e * i * (alpha * dt_grad / depth)`; the six values; each must be finite (`Error::NoValue`).

Range and errors: `Error::InvalidInput` in the order of the checks above.

Derivation: a free member has the thermal strain `eps = alpha dt` (uniform) and the curvature `kappa = alpha dt_grad / depth` (linear strain over the depth). Both ends fixed (no displacement and no rotation) means that the member carries the force `E A eps` and the moment `E I kappa` that the free member would have removed. The ends then apply to the member: at the start the force `+nn` along `x` and the moment `-mm`, at the end the force `-nn` and the moment `+mm`, with the signs of the local end-force convention (forces on the member, `M` counterclockwise positive). The shear is 0 because the moment is constant.
