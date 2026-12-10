# @ricemath/frame

This package calculates plane frame and truss element mechanics by the direct stiffness method. Every number comes from the packaged `ricemath_frame_wasm.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/frame
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, FrameError } from '@ricemath/frame';

const m = await load();
console.log(m.version);
// 0.1.1
console.log(Array.from(m.f64.fefUniform(10, 4)).join(' '));
// 0 -20 -13.333333333333334 0 -20 13.333333333333334
console.log(Array.from(m.f64.ldltSolve(4, [4, 1, 1, 3], [1, 2])).join(' '));
// 0.09090909090909091 0.6363636363636364
try {
  m.f64.fefUniform(10, -4);
} catch (e) {
  if (e instanceof FrameError) console.log(e.status, e.code, e.input, e.reason);
}
// 513 invalid_input l must be finite and greater than 0
```

## Example (browser)

Call `load()` with no argument. It fetches `ricemath_frame_wasm.wasm` from the place next to `frame.js`.
A bundler can move the `.wasm` file. In that case, load the file yourself and pass the bytes to `load(bytes)`. The bytes can be an `ArrayBuffer` or a typed array.
You can also pass a `WebAssembly.Module`.

```js
import { load } from '@ricemath/frame';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The `f32` object rounds each float argument to f32. Its results are widened to f64.
Each of `f64` and `f32` has these members. A list argument is spread into the argument list. A list result is a `Float64Array`.

| Function or group | Meaning |
| --- | --- |
| `call(name, args)` | Calls a function by its name. |
| `frameLocalStiffness`, `frameGlobalStiffness`, `trussGlobalStiffness` | Element stiffness matrices. |
| `releasedLocalStiffness`, `releasedFixedEnd` | Frame element with released ends. |
| `timoshenkoLocalStiffness`, `timoshenkoGlobalStiffness` | Stiffness with shear deformation. |
| `springLocalStiffness`, `springFixedEnd` | Spring element. |
| `frameLocalGeometricStiffness`, `frameGlobalGeometricStiffness` | Geometric stiffness matrices. |
| `localLoad`, `projectedLoad` | Load conversion. |
| `fefUniform`, `fefPartialUniform`, `fefPoint`, `fefCouple`, `fefLinear` | Fixed-end forces of member loads. |
| `fefAxialUniform`, `fefAxialPoint`, `fefThermal` | Fixed-end forces of axial and thermal loads. |
| `sectionForces`, `sectionForcesPoint`, `sectionForcesLinear`, `sectionForcesCouple` | Forces at a section. |
| `sectionDeflection`, `sectionDeflectionPoint`, `sectionDeflectionLinear`, `sectionDeflectionCouple` | Deflection at a section. |
| `ldltSolve`, `workLen`, `checkSlices` | Linear solve helpers. |
| `trussSolve`, `trussSolveImposed`, `barForces`, `barForcesImposed` | Truss solve and bar forces. |
| `frameSolve`, `frameSolveWithAxial`, `frameSolvePDelta`, `frameSolvePrescribed`, `memberEndForces` | Frame solve and member end forces. |

A solve gives `{ disp, react }`. `frameSolvePDelta` adds `axial` and `iterations`.
The module also exports `STATUS`, the status codes.

## Errors

A non-zero status throws `FrameError`. It has `status`, `code` (the status name), `input` (the field of the error detail) and `reason`.
The `STATUS` codes are `OK` 0, `INVALID_INPUT` 1, `UNSTABLE` 2, `NO_VALUE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
`BAD_CALL` is a wrong argument count or an unknown function name. A panic in the module is a `WebAssembly.RuntimeError`, not a `FrameError`.

## Numbers and accuracy

All numbers are `f64` values in JavaScript. Use consistent units: the package does not convert units.
The `f32` object rounds each float argument to f32. A count is a whole number from 0 to 2^53. A list has at most 16777216 values.
The model is linear elastic, small-displacement and plane. The package does not check a member against a design standard.
The validation report compares results with an mpmath oracle. Its `worst` value is a measured ratio to the machine epsilon. It is not a percentage and not a guarantee for each model.

## Documentation

https://github.com/ricemath/ricemath-frame/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
