# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-frame-wasm`, not published) is a WebAssembly module with a plain C ABI.
It has no import and no formula of its own. It uses the C library `capi/` for status codes and error detail.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, call exports, 20 functions, this document | done |
| 2 | The other 21 calls (frame, thermal, truss, varying, diagram) | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step: types check and fixture replay | done |
| 5 | Document and example | done |

## Install from npm

```sh
npm install @ricemath/frame
```

Use Node 22 or later. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/frame. The repository is https://github.com/ricemath/ricemath-frame.

## Build from source

The owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then:

```sh
cargo build --release -p ricemath-frame-wasm --target wasm32-unknown-unknown
```

The module is `target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm`. The gate copies it to `target/wasm/`.

## Use from Node

Use Node 22. Read the `.wasm` file, pass the bytes to `load` of `wasm/js/frame.js`, and call the members of `m.f64` or `m.f32` (code in the section "JavaScript wrapper" and in `wasm/js/example.mjs`).

## Rules

- One instance per thread. The module has one state record and no lock.
- The module has no import: instantiate it with an empty import object.
- The f32 object rounds each float argument to f32; its results are widened to f64.
- A count is a whole number from 0 to 2^53; a list has at most 16777216 values.
- A panic in the module is a `WebAssembly.RuntimeError`, not a `FrameError`.
- The package `@ricemath/frame` is on npm: `npm install @ricemath/frame`.

## Module ABI

All lists are f64. The f32 export rounds each float argument to f32 and gives f32 results as f64.
An integer wider than 53 bits travels as its bit pattern in an f64 slot (`f64::from_bits`).
A count (a length, or `n` of `work_len`) is a whole number from 0 to 2^53.
An address is a `u32` in the module memory. State is one record per module: the argument list, the result list and one detail struct of the C library.

Exports:

| Export | Meaning |
| --- | --- |
| `rm_frame_wasm_args(count) -> u32` | Sets the argument list to `count` values (zero) and gives its address; 0 if `count` is above 16777216. |
| `rm_frame_wasm_call(function) -> i32` | Calls function number `function` in f64; gives the status. |
| `rm_frame_wasm_call_f32(function) -> i32` | The same, with each float argument rounded to f32. |
| `rm_frame_wasm_result_ptr() -> u32`, `rm_frame_wasm_result_len() -> u32` | Address and length of the result list. |
| `rm_frame_wasm_error_ptr() -> u32` | Address of the detail struct of the C library (`RmFrameErrorDetail`, 208 bytes; layout in `docs/c-api.md`). |
| `rm_frame_wasm_function_count() -> u32` | Count of function numbers. |
| `rm_frame_wasm_function_name(function) -> u32` | Address of the nul-terminated name; 0 for an unknown number. |
| `rm_frame_wasm_status_name(status) -> u32` | Address of the nul-terminated status name. |
| `rm_frame_wasm_version() -> u32` | Address of the nul-terminated core version. |

Call order: `args(count)`, write the values at the address (read the address again after every call: memory can grow), `call`, then read the status. On status 0 read `result_ptr` and `result_len`. On another status the result list is empty and the detail struct holds the error.
A call must not hold an address across another `args` call.

Status: 0 is success. A core error gives its C code (kind plus 256 times the one-based argument position, see `docs/c-api.md`). 100 (`RM_FRAME_WASM_BAD_CALL`, name `bad_call`) is a wrong argument count, an unknown number, a list above 16777216 values or a function that a later part adds.

Model records (numbers 21 to 24, 33 to 35, 41, 42): the list starts with the model, all values f64. Truss: counts `nodes, bars, supports, loads`, then the rows: node (x, y), bar (start, end, e, area), support (node, fix x, y, rotation as 0 or 1, spring x, y, rotation), load (node, fx, fy, mz). Frame: counts `nodes, members, supports, loads, member loads`, then node rows, member rows (start, end, e, a, i, release 0 to 3), support rows, load rows and member load rows (member, fef 6). The tail after the model is named in the table. The module makes the zeroed work, displacement and reaction lists itself. Solve calls give the displacements, then the reactions; `frame_solve_p_delta` then adds the axial forces and the iteration count.

Record layout: a matrix result is row-major. A slice argument is the rest of the list; where two slices meet, a length comes first.

Function numbers: 0 to 24 follow the export order of the C library; 25 and up are core functions that have no C export yet, in module order. A later C part adds the missing C exports at the end in the same order.
Parts 1 and 2 serve the numbers below. The others (19 `truss_check`, 20 `frame_check`) answer status 100.

| No. | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `frame_local_stiffness` | e, a, i, l | 36 |
| 1 | `frame_global_stiffness` | e, a, i, start x, start y, end x, end y | 36 |
| 2 | `truss_global_stiffness` | e, a, start x, start y, end x, end y | 16 |
| 3 | `released_local_stiffness` | e, a, i, l, release (0 to 3) | 36 |
| 4 | `released_fixed_end` | l, fef (6), release | 6 |
| 5 | `local_load` | qx, qy, start x, start y, end x, end y | 2 |
| 6 | `projected_load` | qy, start x, start y, end x, end y | 2 |
| 7 | `fef_uniform` | w, l | 6 |
| 8 | `fef_partial_uniform` | w, a, b, l | 6 |
| 9 | `fef_point` | p, a, l | 6 |
| 10 | `fef_couple` | m, a, l | 6 |
| 11 | `fef_linear` | w1, w2, a, b, l | 6 |
| 12 | `fef_axial_uniform` | n, l | 6 |
| 13 | `fef_axial_point` | p, a, l | 6 |
| 14 | `fef_thermal` | e, a, i, alpha, dt, dt grad, depth | 6 |
| 15 | `section_forces` | q (6), w, n, l, x | 3 |
| 16 | `section_deflection` | d (6), e, i, w, l, x | 2 |
| 17 | `ldlt_solve` | a length, a (row-major), b | x (as long as b) |
| 18 | `work_len` | n | 1 |
| 21 | `truss_solve` | truss | disp, react |
| 22 | `bar_forces` | truss, disp | one per bar |
| 23 | `frame_solve` | frame | disp, react |
| 24 | `member_end_forces` | frame, disp | 6 per member |
| 25 | `section_forces_point` | q (6), p, a, l, x | 3 |
| 26 | `section_forces_linear` | q (6), w1, w2, a, b, l, x | 3 |
| 27 | `section_forces_couple` | q (6), m, a, l, x | 3 |
| 28 | `section_deflection_point` | d (6), e, i, p, a, l, x | 2 |
| 29 | `section_deflection_couple` | d (6), e, i, m, a, l, x | 2 |
| 30 | `section_deflection_linear` | d (6), e, i, w1, w2, a, b, l, x | 2 |
| 31 | `frame_local_geometric_stiffness` | n, l | 36 |
| 32 | `frame_global_geometric_stiffness` | n, start x, start y, end x, end y | 36 |
| 33 | `frame_solve_with_axial` | frame, axial (one per member) | disp, react |
| 34 | `frame_solve_p_delta` | frame, max iter, tol | disp, react, axial, iteration count |
| 35 | `frame_solve_prescribed` | frame, prescribed (one per dof) | disp, react |
| 36 | `check_slices` | n, work length, disp length, work, disp, react | empty |
| 37 | `timoshenko_local_stiffness` | e, g, a, a shear, i, l | 36 |
| 38 | `timoshenko_global_stiffness` | e, g, a, a shear, i, start x, start y, end x, end y | 36 |
| 39 | `spring_local_stiffness` | e, a, i, l, k1, k2 | 36 |
| 40 | `spring_fixed_end` | e, i, l, k1, k2, fef (6) | 6 |
| 41 | `truss_solve_imposed` | truss, strain length, strain, prescribed | disp, react |
| 42 | `bar_forces_imposed` | truss, strain length, strain, disp | one per bar |
| 43 | `frame3d_rotation` | start, end, up (3 each) | 9 |
| 44 | `frame3d_local_stiffness` | e, g, area, iy, iz, j, l | 144 |
| 45 | `frame3d_global_stiffness` | e, g, area, iy, iz, j, start, end, up | 144 |
| 46 | `frame3d_amplify_p_delta_af` | first order, p, p_cr | 1 |
| 47 | `frame3d_combine` | count, len, factors, cases (row-major) | len |
| 48 | `inclined_rotation` | cos, sin | 9 |
| 49 | `inclined_restrain` | n, node, cos, sin, k (n * n, row-major), f (n) | k then f |
| 50 | `inclined_restore` | node, cos, sin, v | v |
| 51 | `half_bandwidth` | n, a (n * n, row-major) | 1 |
| 52 | `band_from_dense` | n, bw, a (n * n, row-major) | n * (bw + 1) |
| 53 | `band_ldlt_solve` | bw, n, band (n * (bw + 1)), b (n) | n |

## JavaScript wrapper

`wasm/js/frame.js` is an ES module for Node 22 and browsers (no static import; only `load()` with no argument reads a file or fetches). `wasm/js/frame.d.ts` holds the hand-written types; `wasm/js/package.json` is the npm package `@ricemath/frame`.
`wasm/build-npm.sh` builds the module and copies it (`ricemath_frame_wasm.wasm`) and the licence files into `wasm/js/`; these copies are git-ignored. `.github/workflows/npm.yml` publishes the package on a tag `npm-v*` with npm trusted publishing; `wasm/tests/package.mjs` checks the `npm pack` tarball.
The wrapper computes nothing: every number comes from the module.

Exports:

- `STATUS`: frozen object with the C kinds and `BAD_CALL: 100`.
- `FrameError`: `status`, `code` (status name), `input` (field of the detail struct) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. With no argument, `load()` loads `ricemath_frame_wasm.wasm` next to `frame.js` (Node: `node:fs/promises`; browser: `fetch`). It gives exactly `version`, `exports`, `functionNames`, `f64` and `f32`. A function number is found by its name in `functionNames`.

Each precision object has `call(name, args)` and one camelCase member per function. Members take the arguments of the table above in order; a list argument is spread into the argument list. An unknown name throws status 100 and makes no call. A non-zero status throws `FrameError`.
A list result is a `Float64Array`. A solve gives a frozen object `{ disp, react }`; `frameSolvePDelta` adds `axial` and `iterations`.

Members: `frameLocalStiffness`, `frameGlobalStiffness`, `trussGlobalStiffness`, `releasedLocalStiffness`, `releasedFixedEnd`, `localLoad`, `projectedLoad`, `fefUniform`, `fefPartialUniform`, `fefPoint`, `fefCouple`, `fefLinear`, `fefAxialUniform`, `fefAxialPoint`, `fefThermal`, `sectionForces`, `sectionDeflection`, `ldltSolve`, `workLen`, `trussSolve`, `barForces`, `frameSolve`, `memberEndForces`, `sectionForcesPoint`, `sectionForcesLinear`, `sectionForcesCouple`, `sectionDeflectionPoint`, `sectionDeflectionCouple`, `sectionDeflectionLinear`, `frameLocalGeometricStiffness`, `frameGlobalGeometricStiffness`, `frameSolveWithAxial`, `frameSolvePDelta`, `frameSolvePrescribed`, `checkSlices`, `timoshenkoLocalStiffness`, `timoshenkoGlobalStiffness`, `springLocalStiffness`, `springFixedEnd`, `trussSolveImposed`, `barForcesImposed`, `frame3dRotation`, `frame3dLocalStiffness`, `frame3dGlobalStiffness`, `frame3dAmplifyPDeltaAf`, `frame3dCombine`. Each is made from one table in `frame.js` (member, function name, argument names).

```js
import { readFile } from 'node:fs/promises';
import { load, FrameError } from './wasm/js/frame.js';

const m = await load(await readFile('ricemath_frame_wasm.wasm'));
console.log(m.version, m.f64.fefUniform(10, 4));
try {
  m.f64.fefUniform(10, -4);
} catch (e) {
  if (e instanceof FrameError) console.log(e.status, e.code, e.input, e.reason);
}
```

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. With Node and the `wasm32-unknown-unknown` target installed,
the gate builds the release module into `target/wasm/`, checks it has no imports, checks the
wrapper declarations, and replays all 18 fixture files in both precisions. Missing Node or
the target prints `SKIPPED:`. No package installation or network access is needed.

`wasm/examples/fixture_results.rs` includes the fixture data directly and translates the
layouts used by the Rust tests into ABI arguments. It requires successful rows to return
`Ok` and error rows to give the specified core error; `BadCall` fails the run.
Each tab-separated record is `R`, precision, function number, source and case, argument
bits, result bits, status, and detail field (empty lists and fields use `-`). Floats use
16 lowercase hex digits of their f64 bits, including widened f32 results. `END <count>`
terminates the stream. Supplemental probes cover LDLT, work length and slice checking;
reserved function numbers 19 and 20 have no implementation and are excluded.

`wasm/tests/replay.mjs` loads the module through the wrapper and compares complete result
lists, status and detail field, including signed zero and NaN bits. It rejects missing
function coverage or an incorrect final count and prints at most 20 differences.
It also compares `fefUniform`, `frameLocalStiffness` and `sectionForcesPoint` with `call`
in both precisions. `wasm/tests/check-types.mjs` compares runtime value exports with both
source declarations and the declaration file, and both precision objects with `Functions`.
It checks that the package is private and has no dependencies. These checks prove ABI and
wrapper agreement with native Rust; the Rust tests provide the independent oracle checks.

## Numbers with an uncertainty

Plain calls do not change. A function that takes real numbers also accepts `{ value, stdDev }` for each input in `wasm/js/frame.js`; `wasm/js/frame.d.ts` has the overloads, plain signature first. The calculation is exported from `wasm/src/uncertain_table.rs` and agrees with `tests/data/uncertain_reference.tsv` (`wasm/tests/uncertain.mjs`).

```js
const plain = m.f64.fefUniform(-10, 4);
const measured = m.f64.fefUniform({ value: -10, stdDev: 0.5 }, 4);
```

The inputs count as independent. The result has `value`, `stdDev`, `gradient`, `warnings` and `unavailable`. The warning `near_limit` also goes to `console.warn`. A `stdDev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Example

`wasm/js/example.mjs` prints the output below. The gate runs it and compares.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.2.0
fefUniform(10, 4): 0 -20 -13.333333333333334 0 -20 13.333333333333334
trussGlobalStiffness: 28800000 38400000 -28800000 -38400000 38400000 51200000.00000001 -38400000 -51200000.00000001 -28800000 -38400000 28800000 38400000 -38400000 -51200000.00000001 38400000 51200000.00000001
sectionForcesPoint f32: 0 10 10
ldltSolve: 0.09090909090909091 0.6363636363636364
error: 513 invalid_input l must be finite and greater than 0
```
