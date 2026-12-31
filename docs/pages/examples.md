# Worked examples

These small examples show how to calculate member stiffness, load forces, and forces inside a member. Use one consistent unit system; these examples use kN and m.

## Find a beam's stiffness

A 4 m beam has modulus 200,000 kN/m², area 0.01 m², and second moment 0.00008 m⁴. The returned matrix gives stiffness in the beam's local axes.

```rust
use ricemath_frame::frame_local_stiffness;
let k = frame_local_stiffness(200_000.0_f64, 0.01, 0.00008, 4.0).unwrap();
println!("axial {:.1}, shear {:.1}, turn {:.1}", k[0][0], k[1][1], k[2][2]);
```

```python
import pyrmathframe as pf
k = pf.frame_local_stiffness(200_000.0, 0.01, 0.00008, 4.0)
print("axial {:.1f}, shear {:.1f}, turn {:.1f}".format(k[0][0], k[1][1], k[2][2]))
```

```text
axial 500.0, shear 3.0, turn 16.0
```

These values tell you the beam's axial, shear, and turning stiffness for the selected units.

## Turn a spread load into end forces

A 6 m beam carries a uniform downward load of 10 kN/m. The result gives the forces and moments at both fixed ends in the beam's local axes.

```rust
use ricemath_frame::fef_uniform;
println!("{:.3?}", fef_uniform(-10.0_f64, 6.0).unwrap());
```

```python
import pyrmathframe as pf
print("[{:.3f}, {:.3f}, {:.3f}, {:.3f}, {:.3f}, {:.3f}]".format(*pf.fef_uniform(-10.0, 6.0)))
```

```text
[0.000, 30.000, 30.000, 0.000, 30.000, -30.000]
```

The end forces balance the downward load and its turning effect.

## Read forces halfway along a member

A 2 m member has known end forces, with no distributed load. At 1 m, the section carries 10 kN shear and a −10 kN·m moment.

```rust
use ricemath_frame::section_forces;
let q = [0.0_f64, 10.0, 20.0, 0.0, -10.0, 0.0];
println!("{:.3?}", section_forces(q, 0.0, 0.0, 2.0, 1.0).unwrap());
```

```python
import pyrmathframe as pf
q = [0.0, 10.0, 20.0, 0.0, -10.0, 0.0]
print("[{:.3f}, {:.3f}, {:.3f}]".format(*pf.section_forces(q, 0.0, 0.0, 2.0, 1.0)))
```

```text
[-0.000, 10.000, -10.000]
```

This result shows the axial force, shear, and bending moment at the chosen section.
