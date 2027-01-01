# ricemath-frame

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

The [bibliography](https://github.com/ricemath/ricemath-frame/blob/main/docs/bibliography/README.md) names the source of each function.

- Rust crate for plane frames and trusses: linear elastic, small displacement, 2-D.
- It uses the direct stiffness method with Euler-Bernoulli beam elements.
- `no_std` with no allocation: all work memory is in slices that the caller owns.
- Without `simd`, the crate has `#![forbid(unsafe_code)]`. The optional SIMD kernels use unsafe intrinsics.
- `f32` and `f64`: both types implement the sealed `Float` trait.
- Two dependencies: `libm`, for transcendental math, and `ricemath-core`, for shared measured-value types.
- Pure mechanics: the crate makes no design check against a standard.

[Worked examples](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/examples.md) show stiffness, member loads, and section results.

## Install

- Perl: install `Math::RiceMath::Frame` with `cpanm Math::RiceMath::Frame`. See the [Perl install guide](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md).
- Ada: see the [Ada page](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) for source install steps.

Run this command in your project:

```sh
cargo add ricemath-frame
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-frame = "0.1"
```

- **Versions:** the releases are 0.1.0 and 0.1.1 (both 2026-12-08). The minimum Rust version that the crate declares is 1.85. This version is declared, not tested.
- **Platforms:** it builds for each target that Rust supports, with or without `std`. Optional SIMD kernels support x86-64 and ARM64.
- **`no_std`:** set `default-features = false` on the dependency to remove the `std` feature.

The `simd` feature is off by default. To turn it on, use:

```toml
[dependencies]
ricemath-frame = { version = "0.1", features = ["simd"] }
```

It processes lanes together in `fef_uniform_batch`, `fef_point_batch` and `fef_couple_batch`.
ARM64 uses NEON. With `std`, x86-64 uses AVX2 for f32 uniform and couple batches when the processor supports it; other x86-64 batches use the scalar kernel (`docs/benchmarks.md`).
Other builds use scalar lanes. Each result has the same bits as its scalar function.
The kernels keep the scalar operation order and do not use fused multiply-add.
See [measured batch timings](https://github.com/ricemath/ricemath-frame/blob/main/docs/benchmarks.md) for the speed and commands to repeat the test.

Import what you need:

```rust
use ricemath_frame::{
    Frame, Member, NodalLoad, Release, Support, frame_solve,
    work_len,
};
```

## Quick start

This program solves a cantilever. A cantilever is a beam that is fixed at one end, like a diving board. The units are kN and m: E in kN/m², area in m² and inertia in m⁴. The downward tip load gives a tip displacement of −1/15 m.

```rust
use ricemath_frame::{
    Frame, Member, NodalLoad, Release, Support, frame_solve, work_len,
};

fn main() {
    // A cantilever: one beam, fixed at node 0,
    // with a downward load at node 1.
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
    let members = [Member {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
        inertia: 4.0,
        release: Release::Neither,
    }];
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let loads = [NodalLoad {
        node: 1,
        force: [0.0, -10.0, 0.0],
    }];
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
    match frame_solve(&frame, &mut work, &mut disp, &mut react) {
        Ok(()) => println!(
            "tip moves {:.4} right, {:.4} up, turns {:.4}",
            disp[3], disp[4], disp[5]
        ),
        Err(error) => println!("error: {error:?}"),
    }
}
```

```text
tip moves 0.0000 right, -0.0667 up, turns -0.0500
```

This program shows an error. The beam has no support, so it can move without bending. The solver cannot find an answer and gives `Error::Unstable`. The number is the degree of freedom where the test failed.

```rust
use ricemath_frame::{
    Frame, Member, NodalLoad, Release, frame_solve, work_len,
};

fn main() {
    // The same beam with no support: it is a mechanism,
    // so there is no answer.
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
    let members = [Member {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
        inertia: 4.0,
        release: Release::Neither,
    }];
    let loads = [NodalLoad {
        node: 1,
        force: [0.0, -10.0, 0.0],
    }];
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &[],
        loads: &loads,
        member_loads: &[],
    };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
    match frame_solve(&frame, &mut work, &mut disp, &mut react) {
        Ok(()) => println!("solved"),
        Err(error) => println!("error: {error:?}"),
    }
}
```

```text
error: Unstable { dof: 3 }
```

A test in [tests/doc_examples.rs](https://github.com/ricemath/ricemath-frame/blob/main/tests/doc_examples.rs) runs each example on this page and compares its output with the block after it.

## Functions

The crate root exports all these functions ([src/lib.rs](https://github.com/ricemath/ricemath-frame/blob/main/src/lib.rs)). Click a name to go to its section.

The crate has no fixed units. F is force, L is length and Θ is temperature difference.
For kN and m: E is kN/m², A is m², I is m⁴, distributed load is kN/m and moment is kN·m.
Rotations are in radians. Member-end vectors are `[N1, V1, M1, N2, V2, M2]`.
Their force entries are in F and their moment entries are in F·L.
End displacements are `[u1, v1, theta1, u2, v2, theta2]`, with translations in L and rotations in radians.
Stiffness entries change these displacement units to the related force or moment units.
Thus frame stiffness entries have the units F/L, F or F·L.
Local x points from start to end. Local y is x turned by +90 degrees. Global X points right and Y points up.
Counterclockwise rotations and moments are positive.

- [`work_len`](#work_len): returns Work slice length, dimensionless count; inputs Total degrees of freedom n, count. n(n + 1); use sizes whose arithmetic fits usize.
- [`frame_local_stiffness`](#frame_local_stiffness): returns Local 6×6 stiffness, F/L, F, F·L; inputs E (F/L²), A (L²), I (L⁴), l (L). Euler-Bernoulli element; no shear deformation.
- [`frame_global_stiffness`](#frame_global_stiffness): returns Global 6×6 stiffness, F/L, F, F·L; inputs E (F/L²), A (L²), I (L⁴), endpoints (L). Rotates local stiffness to global axes.
- [`truss_global_stiffness`](#truss_global_stiffness): returns Global 4×4 stiffness, F/L; inputs E (F/L²), A (L²), endpoints (L). Axial bar with pinned ends.
- [`released_local_stiffness`](#released_local_stiffness): returns Local 6×6 stiffness, F/L, F, F·L; inputs E (F/L²), A (L²), I (L⁴), l (L), release. Static condensation of start, end or both hinges.
- [`fef_uniform`](#fef_uniform): returns Fixed-end forces (F, F·L); inputs w (F/L), l (L). Full-span transverse uniform load.
- [`fef_partial_uniform`](#fef_partial_uniform): returns Fixed-end forces (F, F·L); inputs w (F/L), l, a, b (L). Uniform transverse load on [a, b].
- [`fef_point`](#fef_point): returns Fixed-end forces (F, F·L); inputs p (F), l, a (L). Transverse point load at a.
- [`fef_couple`](#fef_couple): returns Fixed-end forces (F, F·L); inputs m (F·L), l, a (L). Applied couple at a.
- [`fef_uniform_batch`](#fef_uniform_batch): returns Fixed-end forces (F, F·L); inputs w (F/L), l (L), as slices. `fef_uniform` for many members.
- [`fef_point_batch`](#fef_point_batch): returns Fixed-end forces (F, F·L); inputs p (F), a, l (L), as slices. `fef_point` for many members.
- [`fef_couple_batch`](#fef_couple_batch): returns Fixed-end forces (F, F·L); inputs m (F·L), a, l (L), as slices. `fef_couple` for many members.
- [`batch_kernel`](#batch_kernel): returns Name of the kernel; inputs none. Gives `"scalar"`, `"avx2"` or `"neon"`.
- [`fef_linear`](#fef_linear): returns Fixed-end forces (F, F·L); inputs w1, w2 (F/L), l, a, b (L). Linearly varying transverse load on [a, b].
- [`fef_axial_uniform`](#fef_axial_uniform): returns Fixed-end forces (F, F·L); inputs n (F/L), l (L). Full-span axial uniform load.
- [`fef_axial_point`](#fef_axial_point): returns Fixed-end forces (F, F·L); inputs p (F), l, a (L). Axial point load at a.
- [`fef_thermal`](#fef_thermal): returns Fixed-end forces (F, F·L); inputs E (F/L²), A (L²), I (L⁴), alpha (1/Θ), dt, dt_grad (Θ), depth (L). Restrained temperature change and depth temperature difference.
- [`released_fixed_end`](#released_fixed_end): returns Released end forces (F, F·L); inputs l (L), release, fixed-end vector (F, F·L). Condenses the load for the same releases.
- [`local_load`](#local_load): returns Local distributed components [n, w] (F/L); inputs qx, qy (F/L), endpoints (L). Global loads per member length, rotated to local axes.
- [`projected_load`](#projected_load): returns Local distributed components [n, w] (F/L); inputs qy (F/L of horizontal projection), endpoints (L). Vertical load per horizontal projected length.
- [`truss_solve`](#truss_solve): returns Writes disp (L), react (F); returns (); inputs Truss coordinates (L), E (F/L²), A (L²), forces (F), springs (F/L), work. Dense LDLᵀ solve; 2 degrees of freedom per node.
- [`bar_forces`](#bar_forces): returns Writes axial forces (F); returns (); inputs Truss with E (F/L²), A (L²), coordinates and disp (L). Tension positive.
- [`frame_solve`](#frame_solve): returns Writes disp (L, rad), react (F, F·L); returns (); inputs Frame coordinates (L), E (F/L²), A (L²), I (L⁴), loads (F, F·L), springs (F/L, F·L/rad), work. Dense LDLᵀ solve; 3 degrees of freedom per node.
- [`member_end_forces`](#member_end_forces): returns Writes local end vectors (F, F·L); returns (); inputs Frame with E (F/L²), A (L²), I (L⁴), coordinates (L), loads (F, F·L), disp (L, rad). Includes member loads and moment releases.
- [`section_forces`](#section_forces): returns [N, V, M] (F, F, F·L); inputs End forces (F, F·L), w, n (F/L), l, x (L). Equilibrium at station x; full-span uniform loads only.
- [`section_deflection`](#section_deflection): returns Local [u, v] (L); inputs End displacements (L, rad), E (F/L²), I (L⁴), w (F/L), l, x (L). Hermite interpolation plus uniform transverse-load deflection.

`T` is `f32` or `f64` in each section. Each function works in both types. The examples use `f64`.

### `work_len`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Call:**

```rust
pub const fn work_len(n: usize) -> usize
```

- **Inputs:**

- `n`: `usize`, count. Number of degrees of freedom of the model. Limits: n × (n + 1) must fit in `usize`.

- **Result:** A `usize` count: the number of values that the `work` slice of a solver needs. It is `n × (n + 1)`.

- **Errors:** none. The function returns a count directly. A very large `n` makes `n × (n + 1)` too big for `usize`: use sizes whose arithmetic fits.

- **Example:**

```rust
use ricemath_frame::work_len;
println!("{}", work_len(6));
```

```text
42
```

- **Method:** It multiplies `n` by `n + 1`. This is the size of the matrix that the solver factors, plus room for the load vector.

### `frame_local_stiffness`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Call:**

```rust
pub fn frame_local_stiffness<T: Float>(
    e: T,
    a: T,
    i: T,
    l: T,
) -> Result<[[T; 6]; 6], Error>
```

- **Inputs:**

- `e`: `T`, F/L². Modulus of elasticity. Limits: finite, more than 0.
- `a`: `T`, L². Cross-section area. Limits: finite, more than 0.
- `i`: `T`, L⁴. Second moment of area of the cross-section. Limits: finite, more than 0.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** A 6 × 6 table (`[[T; 6]; 6]`) of the stiffness of one beam in its own axes. The order is `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end. Entries have the units F/L, F or F·L (see the table of units above).

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `e`, `a`, `i` or `l` is not finite or is not more than 0. The error names the first bad value in the order of the call. | Give finite values more than 0. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::frame_local_stiffness;
let k = frame_local_stiffness(200e6_f64, 0.01, 8e-5, 4.0).unwrap();
println!(
    "axial {:.1}, shear {:.1}, turn {:.1}",
    k[0][0], k[1][1], k[2][2]
);
```

```text
axial 500000.0, shear 3000.0, turn 16000.0
```

- **Method:** Euler-Bernoulli beam element. The terms are `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### `frame_global_stiffness`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Call:**

```rust
pub fn frame_global_stiffness<T: Float>(
    e: T,
    a: T,
    i: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[[T; 6]; 6], Error>
```

- **Inputs:**

- `e`: `T`, F/L². Modulus of elasticity. Limits: finite, more than 0.
- `a`: `T`, L². Cross-section area. Limits: finite, more than 0.
- `i`: `T`, L⁴. Second moment of area of the cross-section. Limits: finite, more than 0.
- `start`: `[T; 2]`, L. Start point `[x, y]`. Limits: finite; not the same point as `end`.
- `end`: `[T; 2]`, L. End point `[x, y]`. Limits: finite; not the same point as `start`.

- **Result:** A 6 × 6 table (`[[T; 6]; 6]`) of the stiffness of one beam in global axes. The order is `[x1, y1, turn1, x2, y2, turn2]`. Entries have the units F/L, F or F·L (see the table of units above).

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `e`, `a` or `i` is not finite or not more than 0; a point is not finite; or the two points are the same. | Correct the value or move one point. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::frame_global_stiffness;
let k = frame_global_stiffness(
    200e6_f64,
    0.01,
    8e-5,
    [0.0, 0.0],
    [3.0, 4.0],
)
.unwrap();
println!("{:.1} {:.1} {:.1}", k[0][0], k[0][1], k[1][1]);
```

```text
144983.0 191262.7 256553.0
```

- **Method:** It builds the local table of `frame_local_stiffness` and rotates it to global axes with the angle of the beam.

### `truss_global_stiffness`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Call:**

```rust
pub fn truss_global_stiffness<T: Float>(
    e: T,
    a: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[[T; 4]; 4], Error>
```

- **Inputs:**

- `e`: `T`, F/L². Modulus of elasticity. Limits: finite, more than 0.
- `a`: `T`, L². Cross-section area. Limits: finite, more than 0.
- `start`: `[T; 2]`, L. Start point `[x, y]`. Limits: finite; not the same point as `end`.
- `end`: `[T; 2]`, L. End point `[x, y]`. Limits: finite; not the same point as `start`.

- **Result:** A 4 × 4 table (`[[T; 4]; 4]`) of the stiffness of one bar in global axes. The order is `[x1, y1, x2, y2]`. The unit is F/L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `e` or `a` is not finite or not more than 0; a point is not finite; or the two points are the same. | Correct the value or move one point. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::truss_global_stiffness;
let k = truss_global_stiffness(
    200e6_f64,
    0.002,
    [0.0, 0.0],
    [3.0, 4.0],
)
.unwrap();
println!("{:.1} {:.1} {:.1}", k[0][0], k[0][1], k[1][1]);
```

```text
28800.0 38400.0 51200.0
```

- **Method:** The axial stiffness `EA/l` times the products of the direction cosines of the bar.

### `released_local_stiffness`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Call:**

```rust
pub fn released_local_stiffness<T: Float>(
    e: T,
    a: T,
    i: T,
    l: T,
    release: Release,
) -> Result<[[T; 6]; 6], Error>
```

- **Inputs:**

- `e`: `T`, F/L². Modulus of elasticity. Limits: finite, more than 0.
- `a`: `T`, L². Cross-section area. Limits: finite, more than 0.
- `i`: `T`, L⁴. Second moment of area of the cross-section. Limits: finite, more than 0.
- `l`: `T`, L. Member length. Limits: finite, more than 0.
- `release`: `Release`, -. Which member ends are hinges. Limits: one of the four values below.

`Release` is an enum with four values:

- `Release::Neither`: no hinge. This is the default.
- `Release::Start`: a hinge at the start end.
- `Release::End`: a hinge at the end end.
- `Release::Both`: a hinge at both ends.

- **Result:** A 6 × 6 table (`[[T; 6]; 6]`) in local axes, in the order of `frame_local_stiffness`. A hinged end carries no moment.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `e`, `a`, `i` or `l` is not finite or not more than 0. | Give finite values more than 0. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::{Release, released_local_stiffness};
let k = released_local_stiffness(
    200e6_f64,
    0.01,
    8e-5,
    4.0,
    Release::Start,
)
.unwrap();
println!("{:.1} {:.1}", k[1][1], k[2][2]);
```

```text
750.0 0.0
```

- **Method:** Static condensation: it removes the turn of each hinged end from the full local table.

### `fef_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Call:**

```rust
pub fn fef_uniform<T: Float>(w: T, l: T) -> Result<[T; 6], Error>
```

- **Inputs:**

- `w`: `T`, F/L. Even transverse load for each length. Limits: finite; can be negative or 0.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes: axial force, shear force and moment at the start, then at the end. Units: F, F, F·L, F, F, F·L. A transverse load acts along local y, so a negative value is down on a horizontal member.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `w` is not finite, or `l` is not finite or not more than 0. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_uniform;
println!("{:.3?}", fef_uniform(-10.0_f64, 6.0).unwrap());
```

```text
[0.000, 30.000, 30.000, 0.000, 30.000, -30.000]
```

- **Method:** The closed formula for a beam with both ends fixed: shear `-w·l/2` at each end, moment `-w·l²/12` at the start and `w·l²/12` at the end.

### `fef_uniform_batch`

**In plain words:** Does the work of `fef_uniform` for many members in one call. Each result has the same bits as the single call.
- **Call:**

```rust
pub fn fef_uniform_batch<T: Float>(
    w: &[T],
    l: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError>
```

- **Inputs:**

- `w`: `&[T]`, F/L. Uniform loads. Limits: finite per lane.
- `l`: `&[T]`, L. Member lengths. Limits: positive and finite per lane.
- `out`: `&mut [Lane<T>]`, F, F·L. One result per member. Limits: same length as every input.

- **Result:** Writes six end forces or a scalar error to each lane. Returns `Ok(())` when the lengths match.
- **Example:**

```rust
let mut out = [Ok([0.0; 6]); 1];
ricemath_frame::fef_uniform_batch(&[-10.0_f64], &[4.0], &mut out)
    .unwrap();
println!("{}", out.len());
```

```text
1
```

- **Method:** Uses the selected kernel in chunks of at most 64 lanes. Each lane keeps the scalar result bits.
- **Errors:** `BatchError::LengthMismatch` when a slice is not as long as `out`; nothing is written. Each lane holds the error of `fef_uniform` for its inputs.
- **Note:** This function is in the Rust library only.

### `fef_point_batch`

**In plain words:** Does the work of `fef_point` for many members in one call. Each result has the same bits as the single call.
- **Call:**

```rust
pub fn fef_point_batch<T: Float>(
    p: &[T],
    a: &[T],
    l: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError>
```

- **Inputs:**

- `p`: `&[T]`, F. Point loads. Limits: finite per lane.
- `a`: `&[T]`, L. Distances from the start. Limits: 0 to `l` per lane.
- `l`: `&[T]`, L. Member lengths. Limits: positive and finite per lane.
- `out`: `&mut [Lane<T>]`, F, F·L. One result per member. Limits: same length as every input.

- **Result:** Writes six end forces or a scalar error to each lane. Returns `Ok(())` when the lengths match.
- **Example:**

```rust
let mut out = [Ok([0.0; 6]); 1];
ricemath_frame::fef_point_batch(
    &[-12.0_f64],
    &[1.0],
    &[4.0],
    &mut out,
)
.unwrap();
println!("{}", out.len());
```

```text
1
```

- **Method:** Uses the selected kernel in chunks of at most 64 lanes. Each lane keeps the scalar result bits.
- **Errors:** `BatchError::LengthMismatch` when a slice is not as long as `out`; nothing is written. Each lane holds the error of `fef_point` for its inputs.
- **Note:** This function is in the Rust library only.

### `fef_couple_batch`

**In plain words:** Does the work of `fef_couple` for many members in one call. Each result has the same bits as the single call.
- **Call:**

```rust
pub fn fef_couple_batch<T: Float>(
    m: &[T],
    a: &[T],
    l: &[T],
    out: &mut [Lane<T>],
) -> Result<(), BatchError>
```

- **Inputs:**

- `m`: `&[T]`, F·L. Couples. Limits: finite per lane.
- `a`: `&[T]`, L. Distances from the start. Limits: 0 to `l` per lane.
- `l`: `&[T]`, L. Member lengths. Limits: positive and finite per lane.
- `out`: `&mut [Lane<T>]`, F, F·L. One result per member. Limits: same length as every input.

- **Result:** Writes six end forces or a scalar error to each lane. Returns `Ok(())` when the lengths match.
- **Example:**

```rust
let mut out = [Ok([0.0; 6]); 1];
ricemath_frame::fef_couple_batch(
    &[10.0_f64],
    &[1.0],
    &[4.0],
    &mut out,
)
.unwrap();
println!("{}", out.len());
```

```text
1
```

- **Method:** Uses the selected kernel in chunks of at most 64 lanes. Each lane keeps the scalar result bits.
- **Errors:** `BatchError::LengthMismatch` when a slice is not as long as `out`; nothing is written. Each lane holds the error of `fef_couple` for its inputs.
- **Note:** This function is in the Rust library only.

### `batch_kernel`

**In plain words:** Tells you which kernel the batch functions use. It gives the text `scalar`, `avx2` or `neon`.
- **Call:**

```rust
pub fn batch_kernel() -> &'static str
```

- **Inputs:**

- none: —, —. No arguments. Limits: —.

- **Result:** The kernel name as a static string: `"scalar"`, `"avx2"` or `"neon"`.
- **Errors:** None.
- **Example:**

```rust
println!("{}", ricemath_frame::batch_kernel());
```

```text
scalar
```

- **Method:** Returns the name of the selected kernel. This function is in the Rust library only.

### `fef_partial_uniform`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Call:**

```rust
pub fn fef_partial_uniform<T: Float>(
    w: T,
    a: T,
    b: T,
    l: T,
) -> Result<[T; 6], Error>
```

- **Inputs:**

- `w`: `T`, F/L. Even transverse load for each length. Limits: finite; can be negative or 0.
- `a`: `T`, L. Where the load starts, from the start node. Limits: finite; 0 to `l`; less than `b`.
- `b`: `T`, L. Where the load ends, from the start node. Limits: finite; more than `a`; up to `l`.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes: axial force, shear force and moment at the start, then at the end. Units: F, F, F·L, F, F, F·L. A transverse load acts along local y, so a negative value is down on a horizontal member.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `w` is not finite; `l` is not finite or not more than 0; `a` is outside 0 to `l`; or `b` is not more than `a` or is more than `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_partial_uniform;
println!(
    "{:.3?}",
    fef_partial_uniform(-10.0_f64, 1.0, 3.0, 6.0).unwrap()
);
```

```text
[0.000, 14.630, 16.667, 0.000, 5.370, -8.889]
```

- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### `fef_point`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Call:**

```rust
pub fn fef_point<T: Float>(p: T, a: T, l: T) -> Result<[T; 6], Error>
```

- **Inputs:**

- `p`: `T`, F. Force across the member. Limits: finite; can be negative or 0.
- `a`: `T`, L. Distance from the start node. Limits: finite; 0 to `l`.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes: axial force, shear force and moment at the start, then at the end. Units: F, F, F·L, F, F, F·L. A transverse load acts along local y, so a negative value is down on a horizontal member.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `p` is not finite; `l` is not finite or not more than 0; or `a` is outside 0 to `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_point;
println!("{:.3?}", fef_point(-20.0_f64, 2.0, 6.0).unwrap());
```

```text
[0.000, 14.815, 17.778, 0.000, 5.185, -8.889]
```

- **Method:** The beam shape functions, evaluated at the place of the force.

### `fef_couple`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Call:**

```rust
pub fn fef_couple<T: Float>(m: T, a: T, l: T) -> Result<[T; 6], Error>
```

- **Inputs:**

- `m`: `T`, F·L. Applied moment (a couple). Limits: finite; can be negative or 0.
- `a`: `T`, L. Distance from the start node. Limits: finite; 0 to `l`.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes: axial force, shear force and moment at the start, then at the end. Units: F, F, F·L, F, F, F·L. A transverse load acts along local y, so a negative value is down on a horizontal member.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `m` is not finite; `l` is not finite or not more than 0; or `a` is outside 0 to `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_couple;
println!("{:.3?}", fef_couple(15.0_f64, 2.0, 6.0).unwrap());
```

```text
[0.000, 3.333, -0.000, 0.000, -3.333, 5.000]
```

- **Method:** The slopes of the beam shape functions, evaluated at the place of the moment.

### `fef_linear`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Call:**

```rust
pub fn fef_linear<T: Float>(
    w1: T,
    w2: T,
    a: T,
    b: T,
    l: T,
) -> Result<[T; 6], Error>
```

- **Inputs:**

- `w1`: `T`, F/L. Transverse load for each length at `a`. Limits: finite; can be negative or 0.
- `w2`: `T`, F/L. Transverse load for each length at `b`. Limits: finite; can be negative or 0.
- `a`: `T`, L. Where the load starts, from the start node. Limits: finite; 0 to `l`; less than `b`.
- `b`: `T`, L. Where the load ends, from the start node. Limits: finite; more than `a`; up to `l`.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes: axial force, shear force and moment at the start, then at the end. Units: F, F, F·L, F, F, F·L. A transverse load acts along local y, so a negative value is down on a horizontal member.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `w1` or `w2` is not finite; `l` is not finite or not more than 0; `a` is negative; or `b` is not more than `a` or is more than `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_linear;
println!(
    "{:.3?}",
    fef_linear(0.0_f64, -10.0, 0.0, 6.0, 6.0).unwrap()
);
```

```text
[0.000, 9.000, 12.000, 0.000, 21.000, -18.000]
```

- **Method:** It integrates the straight-line load against the beam shape functions.

### `fef_axial_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Call:**

```rust
pub fn fef_axial_uniform<T: Float>(
    n: T,
    l: T,
) -> Result<[T; 6], Error>
```

- **Inputs:**

- `n`: `T`, F/L. Even load for each length, along the member axis. Limits: finite; can be negative or 0.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes. Only the two axial values are not zero. Each is half of the total load, with a minus sign. Units: F.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `n` is not finite, or `l` is not finite or not more than 0. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_axial_uniform;
println!("{:.3?}", fef_axial_uniform(2.0_f64, 6.0).unwrap());
```

```text
[-6.000, 0.000, 0.000, -6.000, 0.000, 0.000]
```

- **Method:** It shares the total load `n·l` equally between the two ends.

### `fef_axial_point`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Call:**

```rust
pub fn fef_axial_point<T: Float>(
    p: T,
    a: T,
    l: T,
) -> Result<[T; 6], Error>
```

- **Inputs:**

- `p`: `T`, F. Force along the member axis. Limits: finite; can be negative or 0.
- `a`: `T`, L. Distance from the start node. Limits: finite; 0 to `l`.
- `l`: `T`, L. Member length. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes. Only the two axial values are not zero. Units: F.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `p` is not finite; `l` is not finite or not more than 0; or `a` is outside 0 to `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_axial_point;
println!("{:.3?}", fef_axial_point(12.0_f64, 2.0, 6.0).unwrap());
```

```text
[-8.000, 0.000, 0.000, -4.000, 0.000, 0.000]
```

- **Method:** It shares the force between the two ends in the ratio of the distances.

### `fef_thermal`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Call:**

```rust
pub fn fef_thermal<T: Float>(
    e: T,
    a: T,
    i: T,
    alpha: T,
    dt: T,
    dt_grad: T,
    depth: T,
) -> Result<[T; 6], Error>
```

- **Inputs:**

- `e`: `T`, F/L². Modulus of elasticity. Limits: finite, more than 0.
- `a`: `T`, L². Cross-section area. Limits: finite, more than 0.
- `i`: `T`, L⁴. Second moment of area of the cross-section. Limits: finite, more than 0.
- `alpha`: `T`, 1/Θ. Thermal expansion coefficient. Limits: finite.
- `dt`: `T`, Θ. Temperature change of the whole member. Limits: finite.
- `dt_grad`: `T`, Θ. Top temperature minus bottom temperature. Limits: finite.
- `depth`: `T`, L. Height of the cross-section. Limits: finite, more than 0.

- **Result:** Six fixed-end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) in local axes: an axial pair and a moment pair. Units: F and F·L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `e`, `a`, `i` or `depth` is not finite or not more than 0; or `alpha`, `dt` or `dt_grad` is not finite. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::fef_thermal;
let fef =
    fef_thermal(200e6_f64, 0.01, 8e-5, 1.2e-5, 20.0, 0.0, 0.3)
        .unwrap();
println!("{:.3?}", fef);
```

```text
[480.000, 0.000, -0.000, -480.000, 0.000, 0.000]
```

- **Method:** It multiplies the restrained thermal strain and curvature by the axial and bending stiffness.

### `released_fixed_end`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Call:**

```rust
pub fn released_fixed_end<T: Float>(
    l: T,
    fef: [T; 6],
    release: Release,
) -> Result<[T; 6], Error>
```

- **Inputs:**

- `l`: `T`, L. Member length. Limits: finite, more than 0.
- `fef`: `[T; 6]`, F, F·L. Fixed-end forces from a `fef_` function. Limits: all finite.
- `release`: `Release`, -. Which ends are hinges (see `released_local_stiffness`). Limits: any value.

- **Result:** Six end forces `[N1, V1, M1, N2, V2, M2]` (`[T; 6]`) for the member with the hinges. Units: F, F, F·L, F, F, F·L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `l` is not finite or not more than 0, or a value of `fef` is not finite. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::{Release, fef_uniform, released_fixed_end};
let fef = fef_uniform(-10.0_f64, 6.0).unwrap();
println!(
    "{:.3?}",
    released_fixed_end(6.0, fef, Release::Start).unwrap()
);
```

```text
[0.000, 22.500, 0.000, 0.000, 37.500, -45.000]
```

- **Method:** Static condensation: it removes the moment of each hinged end.

### `local_load`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Call:**

```rust
pub fn local_load<T: Float>(
    qx: T,
    qy: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `qx`: `T`, F/L. Load for each member length in global X. Limits: finite; can be negative or 0.
- `qy`: `T`, F/L. Load for each member length in global Y. Limits: finite; can be negative or 0.
- `start`: `[T; 2]`, L. Start point `[x, y]`. Limits: finite; not the same point as `end`.
- `end`: `[T; 2]`, L. End point `[x, y]`. Limits: finite; not the same point as `start`.

- **Result:** Two numbers `[n, w]` (`[T; 2]`): the load for each length along the member and across it, in local axes. Unit: F/L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `qx` or `qy` is not finite; a point is not finite; or the two points are the same. | Correct the value or move one point. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::local_load;
println!(
    "{:.3?}",
    local_load(0.0_f64, -10.0, [0.0, 0.0], [4.0, 3.0]).unwrap()
);
```

```text
[-6.000, -8.000]
```

- **Method:** It rotates the load by the angle of the member.

### `projected_load`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Call:**

```rust
pub fn projected_load<T: Float>(
    qy: T,
    start: [T; 2],
    end: [T; 2],
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `qy`: `T`, F/L. Vertical load for each horizontal length. Limits: finite; can be negative or 0.
- `start`: `[T; 2]`, L. Start point `[x, y]`. Limits: finite; not the same point as `end`.
- `end`: `[T; 2]`, L. End point `[x, y]`. Limits: finite; not the same point as `start`.

- **Result:** Two numbers `[n, w]` (`[T; 2]`): the load for each member length along the member and across it, in local axes. Unit: F/L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `qy` is not finite; a point is not finite; or the two points are the same. | Correct the value or move one point. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::projected_load;
println!(
    "{:.3?}",
    projected_load(-1.5_f64, [0.0, 0.0], [4.0, 3.0]).unwrap()
);
```

```text
[-0.720, -0.960]
```

- **Method:** It scales the vertical load from horizontal length to member length, then rotates it to the local axes.

### `truss_solve`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Call:**

```rust
pub fn truss_solve<T: Float>(
    truss: &Truss<'_, T>,
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `truss`: `&Truss<T>`, -. The model. Limits: must pass `Truss::check`.
- `work`: `&mut [T]`, F/L. Work memory that you own. Limits: at least `work_len(n)` values.
- `disp`: `&mut [T]`, L. The function fills it with the displacements. Limits: exactly `n` values.
- `react`: `&mut [T]`, F. The function fills it with the support forces. Limits: exactly `n` values.

Types for the model (a truss has 2 degrees of freedom for each node):

- `Truss { nodes, bars, supports, loads }`: four slices.
  - `nodes: &[[T; 2]]`: node coordinates `[x, y]` in L.
  - `bars: &[Bar<T>]`: the bars.
  - `supports: &[Support<T>]`: the supports.
  - `loads: &[NodalLoad<T>]`: the nodal loads.
- `Bar { start, end, e, area }`: `start` and `end` are node indexes (`usize`). `e` is the modulus in F/L². `area` is the area in L². Both are more than 0.
- `Support { node, fix, spring }`: `node` is a node index. `fix` is `[bool; 3]`: `true` holds the component `[x, y, turn]`. `spring` is `[T; 3]`: the spring stiffness of each component, in F/L, F/L and F·L/rad. It is not negative. A component cannot be fixed and on a spring. For a truss, `fix[2]` is `false` and `spring[2]` is 0.
- `NodalLoad { node, force }`: `node` is a node index. `force` is `[T; 3]`: the force `[Fx, Fy, M]` in F and F·L. For a truss, M is 0.

- **Result:** Nothing (`()`). `disp` holds `[ux, uy]` for each node. `react` holds the support force at each degree of freedom. `n` is 2 for each node (`Truss::dofs`).

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | The model is not valid (see `Truss::check`), or a slice has the wrong length. The error names the slice. | Correct the model or the slice length. |
| `Error::Unstable { dof }` | The truss is a mechanism, for example a support is missing. `dof` is the global degree of freedom where the test failed. | Add supports or bars. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::{
    Bar, NodalLoad, Support, Truss, truss_solve, work_len,
};
let nodes = [[0.0_f64, 0.0], [4.0, 0.0], [2.0, 3.0]];
let bars = [
    Bar {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
    },
    Bar {
        start: 0,
        end: 2,
        e: 100.0,
        area: 2.0,
    },
    Bar {
        start: 1,
        end: 2,
        e: 100.0,
        area: 2.0,
    },
];
let supports = [
    Support {
        node: 0,
        fix: [true, true, false],
        spring: [0.0; 3],
    },
    Support {
        node: 1,
        fix: [false, true, false],
        spring: [0.0; 3],
    },
];
let loads = [NodalLoad {
    node: 2,
    force: [0.0, -10.0, 0.0],
}];
let truss = Truss {
    nodes: &nodes,
    bars: &bars,
    supports: &supports,
    loads: &loads,
};
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
println!("disp {:.4?}", disp);
println!("react {:.4?}", react);
```

```text
disp [0.0000, 0.0000, 0.0667, 0.0000, 0.0333, -0.1524]
react [0.0000, 5.0000, -0.0000, 5.0000, -0.0000, 0.0000]
```

- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with a dense LDLᵀ factorization, then finds the reactions.

### `bar_forces`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Call:**

```rust
pub fn bar_forces<T: Float>(
    truss: &Truss<'_, T>,
    disp: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `truss`: `&Truss<T>`, -. The model. Limits: must pass `Truss::check`.
- `disp`: `&[T]`, L. Displacements from `truss_solve`. Limits: exactly `n` values.
- `out`: `&mut [T]`, F. The function fills it with the axial forces. Limits: one value for each bar.

- **Result:** Nothing (`()`). `out` holds the axial force of each bar. A pull (tension) is positive. Unit: F.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | The model is not valid, or `disp` or `out` has the wrong length. | Correct the model or the slice length. This function does not check that the truss is stable. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::{
    Bar, NodalLoad, Support, Truss, bar_forces, truss_solve,
    work_len,
};
let nodes = [[0.0_f64, 0.0], [4.0, 0.0], [2.0, 3.0]];
let bars = [
    Bar {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
    },
    Bar {
        start: 0,
        end: 2,
        e: 100.0,
        area: 2.0,
    },
    Bar {
        start: 1,
        end: 2,
        e: 100.0,
        area: 2.0,
    },
];
let supports = [
    Support {
        node: 0,
        fix: [true, true, false],
        spring: [0.0; 3],
    },
    Support {
        node: 1,
        fix: [false, true, false],
        spring: [0.0; 3],
    },
];
let loads = [NodalLoad {
    node: 2,
    force: [0.0, -10.0, 0.0],
}];
let truss = Truss {
    nodes: &nodes,
    bars: &bars,
    supports: &supports,
    loads: &loads,
};
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
let mut forces = [0.0; 3];
bar_forces(&truss, &disp, &mut forces).unwrap();
println!("{:.3?}", forces);
```

```text
[3.333, -6.009, -6.009]
```

- **Method:** It multiplies the stiffness of each bar by the change of its length.

### `frame_solve`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Call:**

```rust
pub fn frame_solve<T: Float>(
    frame: &Frame<'_, T>,
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

- `frame`: `&Frame<T>`, -. The model. Limits: must pass `Frame::check`.
- `work`: `&mut [T]`, F/L. Work memory that you own. Limits: at least `work_len(n)` values.
- `disp`: `&mut [T]`, L, rad. The function fills it with the displacements. Limits: exactly `n` values.
- `react`: `&mut [T]`, F, F·L. The function fills it with the support forces and moments. Limits: exactly `n` values.

Types for the model (a frame has 3 degrees of freedom for each node). `Support` and `NodalLoad` are as in `truss_solve`.

- `Frame { nodes, members, supports, loads, member_loads }`: five slices. `member_loads: &[MemberLoad<T>]` is new here.
- `Member { start, end, e, area, inertia, release }`: `start` and `end` are node indexes (`usize`). `e` is the modulus in F/L². `area` is the area in L². `inertia` is the second moment of area in L⁴. `release` is a `Release` (see `released_local_stiffness`).
- `MemberLoad { member, fef }`: `member` is a member index. `fef` is `[T; 6]`: the fixed-end forces of one load on that member, in local axes. Get them from the `fef_` functions. A member can have many entries.

- **Result:** Nothing (`()`). `disp` holds `[ux, uy, rz]` for each node (L, L, radians). `react` holds the support force or moment at each degree of freedom. `n` is 3 for each node (`Frame::dofs`).

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | The model is not valid (see `Frame::check`), or a slice has the wrong length. The error names the slice. | Correct the model or the slice length. |
| `Error::Unstable { dof }` | The frame is a mechanism, for example a support is missing. `dof` is the global degree of freedom where the test failed. | Add supports or members. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::{
    Frame, Member, NodalLoad, Release, Support, frame_solve,
    work_len,
};
let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
let members = [Member {
    start: 0,
    end: 1,
    e: 100.0,
    area: 2.0,
    inertia: 4.0,
    release: Release::Neither,
}];
let supports = [Support {
    node: 0,
    fix: [true; 3],
    spring: [0.0; 3],
}];
let loads = [NodalLoad {
    node: 1,
    force: [0.0, -10.0, 0.0],
}];
let frame = Frame {
    nodes: &nodes,
    members: &members,
    supports: &supports,
    loads: &loads,
    member_loads: &[],
};
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
println!("disp {:.4?}", disp);
println!("react {:.4?}", react);
```

```text
disp [0.0000, 0.0000, 0.0000, 0.0000, -0.0667, -0.0500]
react [0.0000, 10.0000, 20.0000, -0.0000, 0.0000, 0.0000]
```

- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with a dense LDLᵀ factorization, then finds the reactions.

### `member_end_forces`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Call:**

```rust
pub fn member_end_forces<T: Float>(
    frame: &Frame<'_, T>,
    disp: &[T],
    out: &mut [[T; 6]],
) -> Result<(), Error>
```

- **Inputs:**

- `frame`: `&Frame<T>`, -. The model. Limits: must pass `Frame::check`.
- `disp`: `&[T]`, L, rad. Displacements from `frame_solve`. Limits: exactly `n` values.
- `out`: `&mut [[T; 6]]`, F, F·L. The function fills it with one row for each member. Limits: one row for each member.

- **Result:** Nothing (`()`). Each row of `out` is `[N1, V1, M1, N2, V2, M2]` in local axes: the forces that act on the member at the start and at the end. It includes the member loads and the hinges.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | The model is not valid, or `disp` or `out` has the wrong length. | Correct the model or the slice length. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::{
    Frame, Member, NodalLoad, Release, Support, frame_solve,
    member_end_forces, work_len,
};
let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
let members = [Member {
    start: 0,
    end: 1,
    e: 100.0,
    area: 2.0,
    inertia: 4.0,
    release: Release::Neither,
}];
let supports = [Support {
    node: 0,
    fix: [true; 3],
    spring: [0.0; 3],
}];
let loads = [NodalLoad {
    node: 1,
    force: [0.0, -10.0, 0.0],
}];
let frame = Frame {
    nodes: &nodes,
    members: &members,
    supports: &supports,
    loads: &loads,
    member_loads: &[],
};
let mut work = [0.0; work_len(6)];
let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
let mut out = [[0.0; 6]; 1];
member_end_forces(&frame, &disp, &mut out).unwrap();
println!("{:.3?}", out[0]);
```

```text
[0.000, 10.000, 20.000, 0.000, -10.000, 0.000]
```

- **Method:** It multiplies the stiffness of each member by its end displacements and adds the fixed-end forces of its loads.

### `section_forces`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Call:**

```rust
pub fn section_forces<T: Float>(
    q: [T; 6],
    w: T,
    n: T,
    l: T,
    x: T,
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `q`: `[T; 6]`, F, F·L. End forces of the member from `member_end_forces`. Limits: all finite.
- `w`: `T`, F/L. Even transverse load for each length on the member. Limits: finite; can be negative or 0.
- `n`: `T`, F/L. Even axial load for each length on the member. Limits: finite; can be negative or 0.
- `l`: `T`, L. Member length. Limits: finite, more than 0.
- `x`: `T`, L. Place along the member, from the start node. Limits: finite; 0 to `l`.

- **Result:** Three numbers `[N, V, M]` (`[T; 3]`) at `x`: axial force (tension is positive), shear force and bending moment. Units: F, F, F·L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | A value of `q` is not finite; `w` or `n` is not finite; `l` is not finite or not more than 0; or `x` is outside 0 to `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::section_forces;
let q = [0.0_f64, 10.0, 20.0, 0.0, -10.0, 0.0];
println!("{:.3?}", section_forces(q, 0.0, 0.0, 2.0, 1.0).unwrap());
```

```text
[-0.000, 10.000, -10.000]
```

- **Method:** Equilibrium: it starts with the forces at the start end and adds the effect of the even loads up to `x`. It handles full-span even loads only.

### `section_deflection`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Call:**

```rust
pub fn section_deflection<T: Float>(
    d: [T; 6],
    e: T,
    i: T,
    w: T,
    l: T,
    x: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

- `d`: `[T; 6]`, L, rad. End displacements `[u1, v1, theta1, u2, v2, theta2]` in local axes. Limits: all finite.
- `e`: `T`, F/L². Modulus of elasticity. Limits: finite, more than 0.
- `i`: `T`, L⁴. Second moment of area of the cross-section. Limits: finite, more than 0.
- `w`: `T`, F/L. Even transverse load for each length. Limits: finite; can be negative or 0.
- `l`: `T`, L. Member length. Limits: finite, more than 0.
- `x`: `T`, L. Place along the member, from the start node. Limits: finite; 0 to `l`.

- **Result:** Two numbers `[u, v]` (`[T; 2]`) at `x`: the displacement along the member and across it. Unit: L.

- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Error::InvalidInput { name, reason }` | A value of `d` or `w` is not finite; `e`, `i` or `l` is not finite or not more than 0; or `x` is outside 0 to `l`. | Correct the value. |
| `Error::NoValue { reason }` | A result is not finite in `T`. | Use smaller values or scale the inputs. |

- **Example:**

```rust
use ricemath_frame::section_deflection;
let d = [0.0_f64, 0.0, 0.0, 0.0, -0.0667, -0.05];
println!(
    "{:.4?}",
    section_deflection(d, 100.0, 4.0, 0.0, 2.0, 1.0).unwrap()
);
```

```text
[0.0000, -0.0208]
```

- **Method:** Hermite interpolation of the end displacements plus the extra deflection of the even transverse load.

## Numbers with an uncertainty

The `Measured` type is shared by the ricemath libraries (it is `ricemath_core::measured::Measured`, re-exported here), so a measured value of one library goes into another with no conversion. Read this section only if your inputs are measured numbers. A plain call, as above, does not change. To add an uncertainty, give one `Measured` number (a value and a standard deviation) for each input, in the same order, and call the function with the suffix `_u`.

```rust
use ricemath_frame::fixed_end::fef_uniform_u;
use ricemath_frame::uncertain::Measured;
let w = Measured::new(-10.0_f64, 0.5).unwrap();
let f = fef_uniform_u(w, Measured::exact(4.0_f64)).unwrap();
println!("{}", f[1].unwrap()); // plain: fef_uniform(-10.0, 4.0)
```

Each result has the same value as the plain call, with a standard deviation. The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-frame/blob/main/docs/guide/numbers-with-an-uncertainty.md) has more.

## Errors

The functions return `Result<_, Error>`. `work_len` returns a count directly.
`Error` is non-exhaustive, so a `match` needs a fallback arm.

- `Error::InvalidInput { name, reason }`: an input is not finite; E, A, I or a length is not positive;
  a node index is not valid; two endpoints are the same; supports are not compatible; or a slice length is incorrect.
  Load magnitudes can be negative or zero. Point-load positions and section stations satisfy `0 <= a, x <= l`.
  Distributed-load intervals satisfy `0 <= a < b <= l`.
  The error gives the first bad argument in signature order. For a model, it gives the slice name.
- `Error::Unstable { dof }`: a solver fails the positive-pivot test. Examples are a missing support or a mechanism.
  The `dof` is global.
- `Error::NoValue { reason }`: a calculated value is not finite in the selected float type.

`Truss::check` and `Frame::check` validate the model data. A truss has no rotational support or load.
Springs must be finite and not negative. A component cannot be fixed and on a spring at the same time.
The solvers need a work slice of at least `work_len(n)` values.
The displacement and reaction slices need exactly n values. Force output slices have one entry for each bar or member.
A truss uses `[ux, uy]` for each node. A frame uses `[ux, uy, rz]`.
Member-end vectors give the forces on the member. Section axial force is positive in tension.
Section bending moment is positive when the local −y side is in tension.

## Number types

Select `f32` or `f64` through the input types. Both implement the sealed `Float` trait.
An input that is not finite in `f32` is not valid. A result that is not finite in `f32` gives `NoValue`.
The `f32` tests do not use the ill-conditioned mixed-truss case, because its pivot test fails in `f32`.
For `no_std`, set `default-features = false` on the Cargo dependency.
The library allocates nothing. It uses slices that the caller owns and calls `libm` for transcendental math.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers (`Measured`, a value with a standard deviation) and gives the result with its standard deviation. The form `name_ratio` takes integers and exact ratios. It gives a `Fraction` only when the result is exact: the function has a formula of `+ - * /` and whole powers, with no cases. Otherwise it gives the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold (above 2^53) is an error, `Error::InvalidInput`. The file `docs/number-forms.tsv` has the list of the forms of each function.

Examples, each with its output:
- `fef_uniform(-3.0, 4.0)` gives `[0.0, 6.0, 4.0, 0.0, 6.0, -4.0]`.
- Where the list says `native`, the function takes `f32` through its generic type: `fef_uniform(-3.0_f32, 4.0_f32)` gives the same six values in `f32`.
- `fef_uniform_ratio(-3_i32, 4_i32)` gives `Ok([0.0, 6.0, 4.0, 0.0, 6.0, -4.0])`, the same bits as the plain call.
- `fef_uniform_u(Measured::new(-10.0_f64, 0.5).unwrap(), Measured::exact(4.0_f64))` gives a start shear of 20.0 with a standard deviation of 1.0.

**Pure mechanics, no design check.** The model is linear elastic, small-displacement and plane (2-D).
It does not check a member, connection or deflection against a design standard.
An engineer must check the model, the loads and each result that is used for a structure.
3-D, P-Delta, prescribed support displacements and shear deformation are not in this release.

## Accuracy

The crate was compared with an independent reference for 21 functions. [The validation report](https://github.com/ricemath/ricemath-frame/blob/main/docs/validation-report.json) lists them.

- **What was compared:** for `f64` the report has 2,449 rows (63 error rows). For `f32` it has 2,353 rows (66 error rows). A row is one set of inputs.
- **The main reference:** a calculation with the Python package mpmath at 60 digits. A second calculation at 100 digits checks the first one.
- **The second reference:** an independent calculation in numpy and scipy with `float64`. It covers 2,343 `f64` rows and 2,244 `f32` rows.
- **Property tests:** they check that forces balance and that loads add up.
- **Error rows:** they check that bad input gives the right error.
- **The unit of error:** `|result - reference| / (eps * scale + tiny)`. `eps` is the machine epsilon of the type. `scale` is the size of the values in the row. The unit is not a percentage.
- **The largest error:** 6578.000 for `f64` (function `truss_solve`) and 56.910 for `f32` (function `frame_solve`). These numbers come from the report.

The largest error is not a guarantee for each model. Each case has its own limit. The report does not give separate counts for the model checks and `work_len`.

## Sources

The methods are standard textbook mechanics:

- the direct stiffness method for frames and trusses;
- Euler-Bernoulli beam elements;
- Hermite shape functions for loads and for the shape between the ends;
- rotation between local and global axes, and projected-load geometry;
- static condensation for hinges;
- restrained thermal strain and curvature;
- a dense LDLᵀ solve.

The book *Matrix Structural Analysis* by McGuire, Gallagher and Ziemian names the general method. No author of this crate read it, a paper or a design standard. The code is new. No code of another solver was copied or ported.
The checks use mpmath, numpy and scipy (BSD-3-Clause) for values only. The library uses two dependencies: `libm` (MIT OR Apache-2.0), for transcendental math, and `ricemath-core`, for the shared measured-value types.

[PROVENANCE.md](https://github.com/ricemath/ricemath-frame/blob/main/PROVENANCE.d/_frame.md) gives each source, its licence and its read status in a table.

## Release notes

The newest release is first. This list shows what a Rust user can see. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.d/_frame.md) has all releases for all languages.

### Rust 0.1.1 (2026-12-08)

- Second release of the crate `ricemath-frame` on crates.io.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-frame` on crates.io.
- Stiffness of beam elements and truss bars: `frame_local_stiffness`, `frame_global_stiffness`, `truss_global_stiffness`.
- Hinges at member ends: `released_local_stiffness`, `released_fixed_end`.
- Loads on a member: `fef_uniform`, `fef_partial_uniform`, `fef_point`, `fef_couple`, `fef_linear`, `fef_axial_uniform`, `fef_axial_point`, `fef_thermal`.
- Load direction: `local_load`, `projected_load`.
- Solvers: `truss_solve`, `bar_forces`, `frame_solve`, `member_end_forces`. They use caller slices and allocate nothing.
- Results along a member: `section_forces`, `section_deflection`.
- Works for `f32` and `f64`, with or without `std`. The only dependency is `libm`.
- Pure mechanics: the crate gives displacements, reactions and member forces. It does not check a design against a standard.

## Help

If you find a fault or have a question, open an issue on [the issues page](https://github.com/ricemath/ricemath-frame/issues).

The [guide index](https://github.com/ricemath/ricemath-frame/blob/main/docs/guide/index.md) maps usual questions to the guide pages: solve plane frames and trusses, element stiffness and end releases, fixed-end forces from member loads, and beam section forces and deflection. The Rust documentation of each function is on [docs.rs](https://docs.rs/ricemath-frame).

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
