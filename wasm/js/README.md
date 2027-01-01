# @ricemath/frame, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

The package `@ricemath/frame` brings the library to JavaScript and TypeScript. Every number comes from a WebAssembly module (`ricemath_frame_wasm.wasm`) that the package holds. The plain calculations run in WebAssembly. Exact ratio calculations use bigint arithmetic. TypeScript types are in the package.

## Install

```sh
npm install @ricemath/frame
```

- Versions: use Node 22 or later. A browser needs WebAssembly and ES modules; the current browsers have both.
- The package is an ES module only. Use `import`, not `require`.
- Platforms: the package has no native code, so it runs on any system that runs Node 22 or a current browser.
- Import line: `import { load, FrameError, STATUS } from '@ricemath/frame';`

## Quick start

A program for Node that gets a result. `load()` reads the module. `m.f64` calls in double precision (f64). The call `fefUniform(10, 4)` gives the end forces of a beam of length 4 with an even load of 10 for each length.

```js
import { load } from '@ricemath/frame';

const m = await load();
console.log(m.version);
const r = m.f64.fefUniform(10, 4);
console.log(Array.from(r).join(' '));
```

```text
0.2.0
0 -20 -13.333333333333334 0 -20 13.333333333333334
```

A program that shows an error. A length of -4 is not valid, so the call throws `FrameError`.

```js
import { load, FrameError } from '@ricemath/frame';

const m = await load();
try {
  m.f64.fefUniform(10, -4);
} catch (e) {
  if (e instanceof FrameError) console.log(e.status, e.code, e.input, e.reason);
}
```

```text
513 invalid_input l must be finite and greater than 0
```

In a browser, call `load()` with no argument. It fetches `ricemath_frame_wasm.wasm` from the place next to `frame.js`. A bundler can move the `.wasm` file. Then load the file yourself and pass the bytes to `load(bytes)`. The bytes can be an `ArrayBuffer` or a typed array. You can also pass a `WebAssembly.Module`.

```js
import { load } from '@ricemath/frame';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

Examples in the function sections use the variable `m` from `const m = await load();`.

## Number types

The existing plain functions take JavaScript numbers and return their existing result lists.
Add `F32` to a function name to round its numeric inputs with `Math.fround`, calculate in
single precision and return single precision values in the result list. A value outside
that range throws `FrameError`. The existing `m.f32` calls remain available.

```js
console.log([...m.f64.fefAxialUniformF32(4, 2)]);
// [-4, 0, 0, -4, 0, 0]
console.log([...m.f64.fefAxialUniformRatio(4n, 2n)]);
// [-4, 0, 0, -4, 0, 0]
console.log([...m.f64.fefAxialUniformRatio({ num: 1n, den: 2n }, 4n)]);
// [-1, 0, 0, -1, 0, 0]
console.log(m.f64.frame3dAmplifyPDeltaAfRatio(3n, 50n, 100n));
// { num: 6n, den: 1n }
```

`Ratio` takes integers as `bigint`, or fractions as `{ num, den }` with bigint parts.
You can mix both in a call, including inside lists. Each input part must fit a signed
64-bit integer and a denominator must be nonzero. A rounded form refuses an integer
that double precision cannot represent, including `2n ** 53n + 1n`. Other fractions
round once to double precision before the plain calculation. Rounded results keep the
plain result shape. An exact form returns a reduced `{ num, den }` with a positive
denominator, and it preserves large integers. Both suffix forms are available under
`m.f64` and `m.f32`; `Ratio` always follows the inventory's exact or double precision rule.
The unavailable forms and their reasons appear at the end of this page.

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Each of `f64` and `f32` has all the functions below. `call(name, args)` calls a function by its name, with a list of arguments. A list argument is spread into the argument list. A list result is a `Float64Array`. A solve gives a frozen object `{ disp, react }`; `frameSolvePDelta` adds `axial` and `iterations`. The TypeScript types are `Arg`, `SolveResult`, `PDeltaResult`, `Functions` and `Module`.

| Function | What it does |
| --- | --- |
| [`workLen`](#worklen) | Tells you how much work space the solvers need. |
| [`frameLocalStiffness`](#framelocalstiffness) | Tells you how stiff one beam is, in the axes of the beam. |
| [`frameGlobalStiffness`](#frameglobalstiffness) | Tells you how stiff one beam is, when it lies at any angle in the structure. |
| [`trussGlobalStiffness`](#trussglobalstiffness) | Tells you how stiff one truss bar is, when it lies at any angle. |
| [`releasedLocalStiffness`](#releasedlocalstiffness) | Tells you how stiff a beam is when one or both ends have a hinge. |
| [`fefUniform`](#fefuniform) | Tells you the end forces of a beam that carries an even load along its whole length. |
| [`fefPartialUniform`](#fefpartialuniform) | Tells you the end forces of a beam when an even load covers only a part of it. |
| [`fefPoint`](#fefpoint) | Tells you the end forces of a beam that carries one force at one place. |
| [`fefCouple`](#fefcouple) | Tells you the end forces of a beam that carries one turning force at one place. |
| [`fefLinear`](#feflinear) | Tells you the end forces of a beam that carries a load that grows or falls in a straight line. |
| [`fefAxialUniform`](#fefaxialuniform) | Tells you the end forces of a beam that carries an even load along its own axis. |
| [`fefAxialPoint`](#fefaxialpoint) | Tells you the end forces of a beam that carries one push or pull along its axis at one place. |
| [`fefThermal`](#fefthermal) | Tells you the end forces that heat puts into a beam that cannot grow or bend. |
| [`releasedFixedEnd`](#releasedfixedend) | Changes the end forces of a load when a member has a hinge. |
| [`localLoad`](#localload) | Turns a load that you know in global directions into the directions along and across a member. |
| [`projectedLoad`](#projectedload) | Turns a vertical load that is given for each horizontal length into a load for each member length. |
| [`trussSolve`](#trusssolve) | Tells you how a whole truss moves under its loads, and what force each support gives. |
| [`barForces`](#barforces) | Tells you the pull or push in each bar of a truss after you solved it. |
| [`frameSolve`](#framesolve) | Tells you how a whole frame moves under its loads, and what force and moment each support gives. |
| [`memberEndForces`](#memberendforces) | Tells you the forces at both ends of each member after you solved a frame. |
| [`sectionForces`](#sectionforces) | Tells you the axial force, shear force and moment at one place along a member. |
| [`sectionDeflection`](#sectiondeflection) | Tells you how far a member bends at one place along its length. |

These functions are in the package too. They take the same kind of arguments. Each one is a variant of a function above: `frameLocalGeometricStiffness`, `frameGlobalGeometricStiffness` (geometric stiffness of a member under axial force), `timoshenkoLocalStiffness`, `timoshenkoGlobalStiffness` (stiffness with shear deformation), `springLocalStiffness`, `springFixedEnd` (member with end springs), `sectionForcesPoint`, `sectionForcesLinear`, `sectionForcesCouple`, `sectionDeflectionPoint`, `sectionDeflectionLinear`, `sectionDeflectionCouple` (section results for other loads), `ldltSolve`, `checkSlices`, `trussSolveImposed`, `barForcesImposed`, `frameSolveWithAxial`, `frameSolvePDelta`, `frameSolvePrescribed`, `frame3dRotation`, `frame3dLocalStiffness`, `frame3dGlobalStiffness`, `frame3dAmplifyPDeltaAf` and `frame3dCombine` (3-D member axes, stiffness, P-Delta amplification and result combination). Also in the package: `inclinedRotation`, `inclinedRestrain`, `inclinedRestore` (inclined roller supports), `halfBandwidth`, `bandFromDense` and `bandLdltSolve` (banded storage and its solver). The argument order is in `wasm/js/frame.d.ts` and in the table of [docs/wasm.md](https://github.com/ricemath/ricemath-frame/blob/main/docs/wasm.md).

### workLen

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Call:** `m.f64.workLen(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | count | The count of degrees of freedom. | whole number, 0 to 2^53 |

- **Result:** `Float64Array` with one number (a count, no unit): the work count. The number `n * (n + 1)`.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: it does not return an error. A very large `n` makes the number too big for the type. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.workLen` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It multiplies `n` by `n + 1`.
- **Example:**

```js
console.log(m.f64.workLen(6)[0]);
```

```text
42
```

### frameLocalStiffness

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Call:** `m.f64.frameLocalStiffness(e, a, i, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | force per area | The modulus of elasticity | more than 0 |
| `a` | `number` | length² | The cross-section area | more than 0 |
| `i` | `number` | length to the 4th power | The second moment of area of the cross-section | more than 0 |
| `l` | `number` | length | The length  | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. A 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`). What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.frameLocalStiffness` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.
- **Example:**

```js
const r = m.f64.frameLocalStiffness(200000000, 0.01, 0.00008, 4);
for (let k = 0; k < 36; k += 6) console.log(Array.from(r.slice(k, k + 6)).join(' '));
```

```text
500000 0 0 -500000 0 0
0 3000.0000000000005 6000.000000000001 0 -3000.0000000000005 6000.000000000001
0 6000.000000000001 16000.000000000002 0 -6000.000000000001 8000.000000000001
-500000 0 0 500000 0 0
0 -3000.0000000000005 -6000.000000000001 0 3000.0000000000005 -6000.000000000001
0 6000.000000000001 8000.000000000001 0 -6000.000000000001 16000.000000000002
```

### frameGlobalStiffness

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Call:** `m.f64.frameGlobalStiffness(e, a, i, start, end)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | force per area | The modulus of elasticity | more than 0 |
| `a` | `number` | length² | The cross-section area | more than 0 |
| `i` | `number` | length to the 4th power | The second moment of area of the cross-section | more than 0 |
| `start` | `number[]` | length | The end points `[x, y]` in length units | finite; the two points differ |
| `end` | `number[]` | length | The end points `[x, y]` in length units | finite; the two points differ |

- **Result:** `Float64Array`; a matrix is row-major. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.frameGlobalStiffness` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.
- **Example:**

```js
const r = m.f64.frameGlobalStiffness(200000000, 0.01, 0.00008, [0, 0], [4, 3]);
for (let k = 0; k < 36; k += 6) console.log(Array.from(r.slice(k, k + 6)).join(' '));
```

```text
256552.96000000005 191262.72 -2304.0000000000005 -256552.96000000005 -191262.72 -2304.0000000000005
191262.72 144983.04 3072.000000000001 -191262.72 -144983.04 3072.000000000001
-2304.0000000000005 3072.000000000001 12800.000000000002 2304.0000000000005 -3072.000000000001 6400.000000000001
-256552.96000000005 -191262.72 2304.0000000000005 256552.96000000005 191262.72 2304.0000000000005
-191262.72 -144983.04 -3072.000000000001 191262.72 144983.04 -3072.000000000001
-2304.0000000000005 3072.000000000001 6400.000000000001 2304.0000000000005 -3072.000000000001 12800.000000000002
```

### trussGlobalStiffness

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Call:** `m.f64.trussGlobalStiffness(e, a, start, end)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | force per area | The modulus of elasticity | more than 0 |
| `a` | `number` | length² | The area | more than 0 |
| `start` | `number[]` | length | The end points `[x, y]`, finite and different | finite |
| `end` | `number[]` | length | The end points `[x, y]`, finite and different | finite |

- **Result:** `Float64Array`; a matrix is row-major. A 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.trussGlobalStiffness` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.
- **Example:**

```js
const r = m.f64.trussGlobalStiffness(200000000, 0.004, [0, 0], [4, 3]);
for (let k = 0; k < 16; k += 4) console.log(Array.from(r.slice(k, k + 4)).join(' '));
```

```text
102400.00000000001 76800 -102400.00000000001 -76800
76800 57600 -76800 -57600
-102400.00000000001 -76800 102400.00000000001 76800
-76800 -57600 76800 57600
```

### releasedLocalStiffness

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Call:** `m.f64.releasedLocalStiffness(e, a, i, l, release)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | force per area | The modulus of elasticity | more than 0 |
| `a` | `number` | length² | The cross-section area | more than 0 |
| `i` | `number` | length to the 4th power | The second moment of area of the cross-section | more than 0 |
| `l` | `number` | length | The length  | more than 0 |
| `release` | `number` | none | Which end is a hinge: `Neither` 0, `Start` 1, `End` 2 or `Both` 3. | 0 to 3 |

- **Result:** `Float64Array`; a matrix is row-major. A 6 by 6 table in local axes. A hinged end carries no moment.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.releasedLocalStiffness` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.
- **Example:**

```js
const r = m.f64.releasedLocalStiffness(200000000, 0.01, 0.00008, 4, 1);
for (let k = 0; k < 36; k += 6) console.log(Array.from(r.slice(k, k + 6)).join(' '));
```

```text
500000 0 0 -500000 0 0
0 750 0 0 -750 3000.0000000000005
0 0 0 0 0 0
-500000 0 0 500000 0 0
0 -750 0 0 750 -3000.0000000000005
0 3000.0000000000005 0 0 -3000.0000000000005 12000.000000000002
```

### fefUniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Call:** `m.f64.fefUniform(w, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `number` | finite | The load for each length | force per length |
| `l` | `number` | length | The member length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `w` is not finite, `l` is not finite or not more than 0, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefUniform` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It uses the closed formula for a beam with both ends held.
- **Example:**

```js
const r = m.f64.fefUniform(10, 4);
console.log(Array.from(r).join(' '));
```

```text
0 -20 -13.333333333333334 0 -20 13.333333333333334
```

### fefPartialUniform

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Call:** `m.f64.fefPartialUniform(w, a, b, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | `number` | force per length | The load for each length | finite |
| `a` | `number` | length | The start of the load, measured from the start node | from 0 to `l` |
| `b` | `number` | more than `a` | The end of the load, measured from the start node | up to `l` |
| `l` | `number` | length | The length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefPartialUniform` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.
- **Example:**

```js
const r = m.f64.fefPartialUniform(10, 1, 3, 4);
console.log(Array.from(r).join(' '));
```

```text
0 -10 -9.166666666666666 0 -10 9.166666666666666
```

### fefPoint

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Call:** `m.f64.fefPoint(p, a, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | finite | The force across the beam | force |
| `a` | `number` | length | The place, measured from the start node | from 0 to `l` |
| `l` | `number` | length | The length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefPoint` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It uses the beam shape functions at the place of the force.
- **Example:**

```js
const r = m.f64.fefPoint(20, 2, 4);
console.log(Array.from(r).join(' '));
```

```text
0 -10 -10 0 -10 10
```

### fefCouple

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Call:** `m.f64.fefCouple(m, a, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | finite | The moment | force times length |
| `a` | `number` | length | The place, measured from the start node | from 0 to `l` |
| `l` | `number` | length | The length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefCouple` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.
- **Example:**

```js
const r = m.f64.fefCouple(15, 1, 4);
console.log(Array.from(r).join(' '));
```

```text
0 4.21875 -2.8125 0 -4.21875 4.6875
```

### fefLinear

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Call:** `m.f64.fefLinear(w1, w2, a, b, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w1` | `number` | force per length | The load for each length at `a` | finite |
| `w2` | `number` | force per length | The load for each length at `b` | finite |
| `a` | `number` | from 0 | The start of the load | less than `b` |
| `b` | `number` | more than `a` | The end of the load | up to `l` |
| `l` | `number` | length | The length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefLinear` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It integrates the straight-line load against the beam shape functions.
- **Example:**

```js
const r = m.f64.fefLinear(0, 10, 0, 4, 4);
console.log(Array.from(r).join(' '));
```

```text
0 -6 -5.333333333333334 0 -14 8
```

### fefAxialUniform

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Call:** `m.f64.fefAxialUniform(n, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | force per length | The load for each length along the member | finite |
| `l` | `number` | length | The length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefAxialUniform` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It shares the total load `n·l` equally between the two ends.
- **Example:**

```js
const r = m.f64.fefAxialUniform(5, 4);
console.log(Array.from(r).join(' '));
```

```text
-10 0 0 -10 0 0
```

### fefAxialPoint

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Call:** `m.f64.fefAxialPoint(p, a, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | force | The axial force | finite |
| `a` | `number` | length | The place, measured from the start node | from 0 to `l` |
| `l` | `number` | length | The length | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces. Only the two axial values are not zero.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefAxialPoint` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It shares the force between the two ends in the ratio of the distances.
- **Example:**

```js
const r = m.f64.fefAxialPoint(20, 1, 4);
console.log(Array.from(r).join(' '));
```

```text
-15 0 0 -5 0 0
```

### fefThermal

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Call:** `m.f64.fefThermal(e, a, i, alpha, dt, dtGrad, depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | force per area | The modulus of elasticity | more than 0 |
| `a` | `number` | length² | The area | more than 0 |
| `i` | `number` | length⁴ | The second moment of area | more than 0 |
| `alpha` | `number` | 1 per degree | The expansion for each degree of temperature | finite |
| `dt` | `number` | temperature | The change of temperature of the whole member | finite |
| `dtGrad` | `number` | temperature | The top temperature minus the bottom temperature | finite |
| `depth` | `number` | length | The height of the cross-section | more than 0 |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces in local axes: an axial pair and a moment pair.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dtGrad` is not finite, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.fefThermal` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.
- **Example:**

```js
const r = m.f64.fefThermal(200000000, 0.01, 0.00008, 0.000012, 20, 10, 0.3);
console.log(Array.from(r).join(' '));
```

```text
480 0 -6.400000000000001 -480 0 6.400000000000001
```

### releasedFixedEnd

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Call:** `m.f64.releasedFixedEnd(l, fef, release)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `number` | length | The member length | more than 0 |
| `fef` | `number[]` | force; moment | The six end forces from a `fef_` function | all finite |
| `release` | `number` | none | `Neither`, `Start`, `End` or `Both` | finite |

- **Result:** `Float64Array`; a matrix is row-major. Six end forces for the member with the hinge.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.releasedFixedEnd` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It removes the moment of each hinged end by static condensation.
- **Example:**

```js
const r = m.f64.releasedFixedEnd(4, [0, -20, -13.33, 0, -20, 13.33], 1);
console.log(Array.from(r).join(' '));
```

```text
0 -15.001249999999999 0 0 -24.99875 19.995
```

### localLoad

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Call:** `m.f64.localLoad(qx, qy, start, end)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `qx` | `number` | force per length | The load components for each member length in global X and Y | finite |
| `qy` | `number` | force per length | The load components for each member length in global X and Y | finite |
| `start` | `number[]` | length | The member end points `[x, y]` | finite and different |
| `end` | `number[]` | length | The member end points `[x, y]` | finite and different |

- **Result:** `Float64Array`; a matrix is row-major. Two numbers `[along, across]`, the load for each length in local axes.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.localLoad` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It rotates the load by the angle of the member.
- **Example:**

```js
const r = m.f64.localLoad(3, -5, [0, 0], [4, 3]);
console.log(Array.from(r).join(' '));
```

```text
-0.5999999999999996 -5.8
```

### projectedLoad

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Call:** `m.f64.projectedLoad(qy, start, end)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `qy` | `number` | force per length | The vertical load for each horizontal length | finite |
| `start` | `number[]` | length | The member end points `[x, y]` | finite and different |
| `end` | `number[]` | length | The member end points `[x, y]` | finite and different |

- **Result:** `Float64Array`; a matrix is row-major. Two numbers `[along, across]`, the load for each member length in local axes.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.projectedLoad` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.
- **Example:**

```js
const r = m.f64.projectedLoad(-2, [0, 0], [4, 3]);
console.log(Array.from(r).join(' '));
```

```text
-0.96 -1.2800000000000002
```

### trussSolve

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Call:** `const r = m.f64.trussSolve(...model);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `truss` | `list of `number` and `number[]` (`Arg[]`), spread into the call` | length, force, force per area, area | The model. First the counts `nodes, bars, supports, loads`. Then the node rows (x, y), the bar rows (start, end, e, area), the support rows (node, fix x, y, rotation as 0 or 1, spring x, y, rotation) and the load rows (node, fx, fy, mz). | node numbers must exist; all numbers finite; `e` and area more than 0; no rotation, moment or rotation spring |

- **Result:** Object `{ disp, react }`. Each field is a `Float64Array` of length `n`. `disp` is in length and radian. `react` is in force and moment. `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite, and `unstable` for a mechanism. Cause: the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite. What to correct: Add supports until the structure cannot move without bending, and check the lists and counts.
- **Single precision:** `m.f32.trussSolve` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.
- **Example:**

```js
const truss = [3, 3, 2, 1,
  [0, 0, 4, 0, 2, 3], // nodes: x, y
  [0, 1, 2e8, 0.004, 1, 2, 2e8, 0.004, 0, 2, 2e8, 0.004], // bars: start, end, e, area
  [0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0], // supports: node, fix x, y, rotation, spring x, y, rotation
  [2, 10, -20, 0]]; // load: node, fx, fy, mz
const r = m.f64.trussSolve(...truss);
console.log(Array.from(r.disp).join(' '));
console.log(Array.from(r.react).join(' '));
```

```text
0 0 0.000058333333333333346 0 0.00010240442694952894 -0.00008454467580698868
-10.000000000000004 2.499999999999999 0 17.5 0 0
```

### barForces

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Call:** `const r = m.f64.barForces(...model, disp);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `truss` | `list (`Arg[]`)` | as for `trussSolve` | The same model as for the solve. | valid truss |
| `disp` | `Float64Array` | length; radian | The `disp` result of `trussSolve`. | exactly 2 numbers for each node |

- **Result:** `Float64Array`; a matrix is row-major. `out` holds the axial force of each bar. A pull is positive.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.barForces` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It multiplies the stiffness of each bar by the change of its length.
- **Example:**

```js
const truss = [3, 3, 2, 1,
  [0, 0, 4, 0, 2, 3], // nodes: x, y
  [0, 1, 2e8, 0.004, 1, 2, 2e8, 0.004, 0, 2, 2e8, 0.004], // bars: start, end, e, area
  [0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0], // supports: node, fix x, y, rotation, spring x, y, rotation
  [2, 10, -20, 0]]; // load: node, fx, fy, mz
const r = m.f64.trussSolve(...truss);
const f = m.f64.barForces(...truss, r.disp);
console.log(Array.from(f).join(' '));
```

```text
11.66666666666667 -21.032382440206604 -3.004626062886657
```

### frameSolve

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Call:** `const r = m.f64.frameSolve(...model);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frame` | `list of `number` and `number[]` (`Arg[]`), spread into the call` | length, force, force per area, area, length⁴ | The model. First the counts `nodes, members, supports, loads, member loads`. Then the node rows, the member rows (start, end, e, area, inertia, release 0 to 3), the support rows, the load rows and the member-load rows (member, six end forces from a `fef` function). | node and member numbers must exist; all numbers finite; `e`, area and inertia more than 0; a support part is not both fixed and on a spring |

- **Result:** Object `{ disp, react }`. Each field is a `Float64Array` of length `n`. `disp` is in length and radian. `react` is in force and moment. `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite, and `unstable` for a mechanism. Cause: the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite. What to correct: Add supports until the structure cannot move without bending, and check the lists and counts.
- **Single precision:** `m.f32.frameSolve` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.
- **Example:**

```js
const frame = [2, 1, 1, 1, 0,
  [0, 0, 4, 0], // nodes: x, y
  [0, 1, 2e8, 0.01, 8e-5, 0], // member: start, end, e, area, inertia, release
  [0, 1, 1, 1, 0, 0, 0], // support: node, fix x, y, rotation, spring x, y, rotation
  [1, 0, -10, 0]]; // load: node, fx, fy, mz
const r = m.f64.frameSolve(...frame);
console.log(Array.from(r.disp).join(' '));
console.log(Array.from(r.react).join(' '));
```

```text
0 0 0 0 -0.013333333333333332 -0.005
0 9.999999999999996 39.99999999999999 0 0 0
```

### memberEndForces

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Call:** `const r = m.f64.memberEndForces(...model, disp);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `frame` | `list (`Arg[]`)` | as for `frameSolve` | The same model as for the solve. | valid frame |
| `disp` | `Float64Array` | length; radian | The `disp` result of `frameSolve`. | exactly 3 numbers for each node |

- **Result:** `Float64Array`; a matrix is row-major. Each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.memberEndForces` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.
- **Example:**

```js
const frame = [2, 1, 1, 1, 0,
  [0, 0, 4, 0], // nodes: x, y
  [0, 1, 2e8, 0.01, 8e-5, 0], // member: start, end, e, area, inertia, release
  [0, 1, 1, 1, 0, 0, 0], // support: node, fix x, y, rotation, spring x, y, rotation
  [1, 0, -10, 0]]; // load: node, fx, fy, mz
const r = m.f64.frameSolve(...frame);
const f = m.f64.memberEndForces(...frame, r.disp);
console.log(Array.from(f).join(' '));
```

```text
0 9.999999999999996 39.99999999999999 0 -9.999999999999996 -1.4210854715202004e-14
```

### sectionForces

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Call:** `m.f64.sectionForces(q, w, n, l, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number[]` | force; moment | The six end forces of the member from `member_end_forces` | finite |
| `w` | `number` | force per length | The even transverse load for each length on the member | finite |
| `n` | `number` | force per length | The even axial load for each length | finite |
| `l` | `number` | length | The length | more than 0 |
| `x` | `number` | length | The place, measured from the start node | from 0 to `l` |

- **Result:** `Float64Array`; a matrix is row-major. Three numbers `[N, V, M]` at `x`.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.sectionForces` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.
- **Example:**

```js
const r = m.f64.sectionForces([0, 20, 13.33, 0, 20, -13.33], 10, 0, 4, 2);
console.log(Array.from(r).join(' '));
```

```text
0 40 46.67
```

### sectionDeflection

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Call:** `m.f64.sectionDeflection(d, e, i, w, l, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number[]` | length; radian | The six end movements of the member in local axes | finite |
| `e` | `number` | force per area | The modulus of elasticity | more than 0 |
| `i` | `number` | length⁴ | The second moment of area | more than 0 |
| `w` | `number` | force per length | The even transverse load for each length | finite |
| `l` | `number` | length | The length | more than 0 |
| `x` | `number` | length | The place, measured from the start node | from 0 to `l` |

- **Result:** `Float64Array`; a matrix is row-major. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:** It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite. Cause: a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. What to correct: Correct the input that the error names (`e.input`) so that it meets its limits.
- **Single precision:** `m.f32.sectionDeflection` takes the same arguments. It rounds each number to f32, and it widens the result to f64.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.
- **Example:**

```js
const r = m.f64.sectionDeflection([0, 0, 0, 0, -0.002, 0.0005], 200000000, 0.00008, 10, 4, 2);
console.log(Array.from(r).join(' '));
```

```text
0 -0.0008333333333333334
```

## Numbers with an uncertainty

Plain calls do not change: same signature, same result type, same result bits.

A function that takes real numbers also accepts one measured number `{ value, stdDev }` for each input, in the order of the plain function. A plain number is an exact input. The inputs count as independent. If they are not, use the `gradient` of the result and your own correlation matrix.

```js
const plain = m.f64.fefUniform(-10, 4);
const measured = m.f64.fefUniform({ value: -10, stdDev: 0.5 }, { value: 4, stdDev: 0.01 });
// measured.value has the same bits as plain; measured.stdDev, measured.gradient, measured.warnings, measured.unavailable
```

- `warnings` lists `near_limit` when an input plus or minus 2 standard deviations leaves its range. The call also uses `console.warn`.
- `unavailable` maps an output number to the reason when no correct standard deviation exists. That output has `NaN` as its standard deviation.
- A `stdDev` that is negative, infinite or NaN gives an error that names `std_dev`.
- An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost.

## Errors

A non-zero status throws `FrameError`. It has these members:

- `status`: the number of the C library (for example 513).
- `code`: the name of the kind (`invalid_input`, `unstable`, `no_value`, `null_pointer`, `panic`, `unknown_error`).
- `input`: the name of the field that has the fault.
- `reason`: a short text of the cause.

The module `STATUS` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `UNSTABLE` 2, `NO_VALUE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100. `BAD_CALL` means a wrong argument count or an unknown function name. A panic in the module is a `WebAssembly.RuntimeError`, not a `FrameError`. A status above 255 holds the kind in its low 8 bits, and the position of the wrong argument counted from 1 in the rest. For example, 513 is kind 1 at argument 2.

## Number types

- All numbers are `number` values (f64) in JavaScript. The package does not convert units: use one consistent set of units.
- `m.f32` rounds each number to f32 before the call. The result is widened to f64.
- A count is a whole number from 0 to 2^53. A list has at most 16777216 values.
- Matrices are row-major lists. A node has `[x, y, rotation]` for a frame, or `[x, y]` for a truss. X goes right, Y goes up, and a counterclockwise rotation is positive.
- Arguments: `number` or an array-like of numbers (`Arg`). Results: `Float64Array`, or an object of `Float64Array` for a solve.

## Accuracy

The library results were compared with an independent calculation made with the Python package `mpmath` at high precision. The comparison covers 21 functions, in f64 and f32, and 4802 test rows in all. For each row, the report measures the error as a multiple of the machine epsilon (the smallest relative step of the number type). The largest measured ratio is 6578 for f64 and 56.91 for f32. This is a measured ratio, not a percentage, and it is no guarantee for each model. The calculation is linear elastic, small-displacement and plane. The library does not check a member against a design standard.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.d/_frame.md).

### 0.1.1 (2026-12-10)

- First release of the npm package `@ricemath/frame`: a WebAssembly module with a JavaScript and TypeScript wrapper.
- Every function works in `f64` and `f32`, and gives the same bits as the native build.

## Help

Open an issue at https://github.com/ricemath/ricemath-frame/issues for a question or a fault.

## Technical notes

- How the binding is made, the call numbers of the module and the build steps are in [docs/wasm.md](https://github.com/ricemath/ricemath-frame/blob/main/docs/wasm.md).
- The package has the files `frame.js`, `frame.d.ts`, `package.json` and `ricemath_frame_wasm.wasm`. The licence files are in the package.

---

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- number-form omissions -->

These forms are unavailable; the shared inventory or the current binding gives the reason.

| Function | Form | Reason |
| --- | --- | --- |
| band.band_from_dense | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| band.band_ldlt_solve | Ratio | The shared inventory does not offer this form. ratio and integer: the solver overwrites floating-point buffers; uncertain: to do |
| batch/kernel.batch_kernel | F32 | The shared inventory does not offer this form. no real number |
| batch/kernel.batch_kernel | Ratio | The shared inventory does not offer this form. no real number |
| batch.fef_uniform_batch | F32 | The shared inventory does not offer this form. no real number: the batch function fills a slice of Lane values |
| batch.fef_uniform_batch | Ratio | The shared inventory does not offer this form. no real number: the batch function fills a slice of Lane values |
| batch.fef_point_batch | F32 | The shared inventory does not offer this form. no real number: the batch function fills a slice of Lane values |
| batch.fef_point_batch | Ratio | The shared inventory does not offer this form. no real number: the batch function fills a slice of Lane values |
| batch.fef_couple_batch | F32 | The shared inventory does not offer this form. no real number: the batch function fills a slice of Lane values |
| batch.fef_couple_batch | Ratio | The shared inventory does not offer this form. no real number: the batch function fills a slice of Lane values |
| frame.frame_solve | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| frame.frame_solve | Ratio | The shared inventory does not offer this form. ratio and integer: real inputs are nested structures or mutable buffers; uncertain: to do |
| frame.member_end_forces | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| frame.member_end_forces | Ratio | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| frame.frame_solve_with_axial | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| frame.frame_solve_with_axial | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| frame.frame_solve_p_delta | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| frame.frame_solve_p_delta | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| frame.frame_solve_prescribed | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| frame.frame_solve_prescribed | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| frame3d.rotation | Ratio | The shared inventory does not offer this form. ratio and integer: real inputs are nested structures or mutable buffers; uncertain: to do |
| frame3d.global_stiffness | Ratio | The shared inventory does not offer this form. ratio and integer: real inputs are nested structures or mutable buffers; uncertain: to do |
| frame3d.solve | F32 | The current WebAssembly dispatcher has no plain binding. |
| frame3d.solve | Ratio | The shared inventory does not offer this form. ratio and integer: real inputs are nested structures or mutable buffers; uncertain: to do |
| frame3d.solve_p_delta_gs | F32 | The current WebAssembly dispatcher has no plain binding. |
| frame3d.solve_p_delta_gs | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| frame3d.member_end_forces | F32 | The current WebAssembly dispatcher has no plain binding. |
| frame3d.member_end_forces | Ratio | The current WebAssembly dispatcher has no plain binding. |
| frame3d.combine | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| inclined.inclined_restrain | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| inclined.inclined_restore | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| linalg.ldlt_solve | Ratio | The shared inventory does not offer this form. ratio and integer: the solver overwrites floating-point buffers; uncertain: to do |
| model.work_len | F32 | The shared inventory does not offer this form. no real number |
| model.work_len | Ratio | The shared inventory does not offer this form. no real number |
| model.check_slices | F32 | The shared inventory does not offer this form. no real number |
| model.check_slices | Ratio | The shared inventory does not offer this form. no real number |
| truss.truss_solve | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| truss.truss_solve | Ratio | The shared inventory does not offer this form. ratio and integer: real inputs are nested structures or mutable buffers; uncertain: to do |
| truss.bar_forces | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| truss.bar_forces | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| truss.truss_solve_imposed | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| truss.truss_solve_imposed | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
| truss.bar_forces_imposed | F32 | The packed model mixes counts, indices and real values; it has no typed conversion workspace for this form. Use the existing f32 dispatcher for models. |
| truss.bar_forces_imposed | Ratio | The shared inventory does not offer this form. ratio and integer: generated tests create unused f32 mutable buffers and fail warning checks; uncertain: to do |
