# FRAME functions, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

In Excel you type a formula such as `=FRAME.FEF_UNIFORM(10,4)` in a cell. The functions give displacements, reactions and member forces. They never say that a design is safe.

## Install

There are two add-ins. Both give the same names `FRAME.<NAME>`. **Load only one of them**, or the names collide.

- **Office add-in (this page).** It runs in Excel on the web, on Mac and on Windows, when the host supports CustomFunctionsRuntime 1.1 and SharedRuntime 1.1. It needs a small local web server. Choose it when you do not use Windows desktop Excel.
- **XLL add-in.** It is a native file for 64-bit Excel for Windows only. It needs no web server. Choose it for Windows desktop Excel. See the [XLL page](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel-xll.md) to install it.

Neither add-in is in a package registry or in AppSource. You build the Office add-in from a checkout. There is no import line: the functions are in the `FRAME` namespace of the workbook.

### Build and sideload the Office add-in

Owner steps (not run by the gate): use an Excel host supporting CustomFunctionsRuntime 1.1
and SharedRuntime 1.1, install the Rust `wasm32-unknown-unknown` target and host tools below,
then build from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-frame-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm target/wasm/
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted certificate,
preserving its layout. Manifest URLs such as `https://localhost:3000/excel/src/functions.html`
and `https://localhost:3000/excel/generated/functions.json` are placeholders for owner sideloading.
The build copies the manifest, page, metadata, compiled adapters, wrapper and wasm;
it starts no server. Check wasm exists: a missing module copy is reported as skipped.

Use Insert > Add-ins > Upload My Add-in and select `target/excel/dist/excel/manifest.xml`
on a host offering that action. Enter `=FRAME.FEF_UNIFORM(10,4)` with six rows free.
The owner checks HTTPS, certificate trust and Excel separately. The online command
`office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check,
requiring validation tooling and network; it is not a gate step.

## Quick start

These cells get four results and then show two errors. The text below shows the formula and the cell result of each.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (rows separated by ;, columns by ,)
=FRAME.FEF_UNIFORM(10,4) | 0.00000000000; -20.0000000000; -13.3333333333; 0.00000000000; -20.0000000000; 13.3333333333
=FRAME.LOCAL_LOAD(0,-10,{0,0},{3,4}) | -8.00000000000; -6.00000000000
=FRAME.FEF_THERMAL(200,3,4,0.01,2,0,2) | 12.0000000000; 0.00000000000; 0.00000000000; -12.0000000000; 0.00000000000; 0.00000000000
=FRAME.SECTION_FORCES({0,-20,-13,0,-20,13},10,0,4,2) | 0.00000000000, 0.00000000000, -7.00000000000
=FRAME.FEF_UNIFORM(10,-4) | #NUM!: l: must be finite and greater than 0
=FRAME.LDLT_SOLVE({0},{1}) | #VALUE!
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/frame.js";
import { setEngine } from "../src/engine.ts";
import {
  fef_uniform,
  local_load,
  fef_thermal,
  section_forces,
  ldlt_solve,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number[][]): void {
  let result: string;
  try {
    result = calculate()
      .map((row: number[]): string =>
        row.map((value: number): string => value.toPrecision(12)).join(", "),
      )
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    result = error.message.startsWith("#VALUE!") ? "#VALUE!" : error.message;
  }
  process.stdout.write(`${formula} | ${result}\n`);
}

process.stdout.write("Formula | Result (rows separated by ;, columns by ,)\n");
cell("=FRAME.FEF_UNIFORM(10,4)", (): number[][] => fef_uniform(10, 4));
cell("=FRAME.LOCAL_LOAD(0,-10,{0,0},{3,4})", (): number[][] =>
  local_load(0, -10, [[0, 0]], [[3, 4]]),
);
cell("=FRAME.FEF_THERMAL(200,3,4,0.01,2,0,2)", (): number[][] =>
  fef_thermal(200, 3, 4, 0.01, 2, 0, 2),
);
cell("=FRAME.SECTION_FORCES({0,-20,-13,0,-20,13},10,0,4,2)", (): number[][] =>
  section_forces([[0, -20, -13, 0, -20, 13]], 10, 0, 4, 2),
);
cell("=FRAME.FEF_UNIFORM(10,-4)", (): number[][] => fef_uniform(10, -4));
cell("=FRAME.LDLT_SOLVE({0},{1})", (): number[][] => ldlt_solve([[0]], [[1]]));
```

## Functions

All calls use double precision (`f64`) and finite inputs in consistent units, for example kN and m.
Modulus is force/length², area length², inertia length⁴, moment force times length, rotation radians;
temperature uses consistent difference units. Loads may have either sign unless restricted below.
Arguments follow worksheet order; ranges flatten row by row. Endpoints have two coordinates.
End vectors are `[N1,V1,M1,N2,V2,M2]` and `[u1,v1,theta1,u2,v2,theta2]`.
Global X points right, Y up, with counterclockwise positive moments and rotations.
Local x runs start to end; local y is x turned +90°.

### Arguments

Stiffness matrices spill as row-major columns (36 frame or 16 truss entries); forces spill
as columns, section results as rows. Solvers return one row of displacements then reactions;
P-Delta appends axial forces and iteration count. Leave the spill area empty. The XLL puts every array result in one row.

Frames have `n = 3 * node_count` dofs; trusses have `n = 2 * node_count`.
Indices are zero-based within model counts; flags are 0 or 1; releases are 0 Neither,
1 Start, 2 End, 3 Both. Members need distinct endpoints and positive modulus, area and inertia.
Springs are nonnegative; a component cannot be fixed and on a spring. Supports combine per node.
Trusses have no rotational support or load; prescribed displacements apply only at fixed dofs.
Count-led ranges contain exactly the table's flattened records, without padding; use one column.

`work`, `disp`, `react` and `out` ranges check buffer lengths; results use fresh arrays.
Supply at least `n(n+1)` work entries, exactly `n` displacements and reactions,
six output values per member or one per bar. P-Delta requires finite initial axial values
per member but starts from zero. A failed positive-pivot test reports a mechanism.

Index of functions:

- [`BAND_FROM_DENSE`](#band_from_dense)
- [`BAND_LDLT_SOLVE`](#band_ldlt_solve)
- [`BAR_FORCES`](#bar_forces)
- [`BAR_FORCES_IMPOSED`](#bar_forces_imposed)
- [`CHECK_SLICES`](#check_slices)
- [`FEF_AXIAL_POINT`](#fef_axial_point)
- [`FEF_AXIAL_UNIFORM`](#fef_axial_uniform)
- [`FEF_COUPLE`](#fef_couple)
- [`FEF_LINEAR`](#fef_linear)
- [`FEF_PARTIAL_UNIFORM`](#fef_partial_uniform)
- [`FEF_POINT`](#fef_point)
- [`FEF_THERMAL`](#fef_thermal)
- [`FEF_UNIFORM`](#fef_uniform)
- [`FRAME3D_AMPLIFY_P_DELTA_AF`](#frame3d_amplify_p_delta_af)
- [`FRAME3D_COMBINE`](#frame3d_combine)
- [`FRAME3D_GLOBAL_STIFFNESS`](#frame3d_global_stiffness)
- [`FRAME3D_LOCAL_STIFFNESS`](#frame3d_local_stiffness)
- [`FRAME3D_ROTATION`](#frame3d_rotation)
- [`FRAME_GLOBAL_GEOMETRIC_STIFFNESS`](#frame_global_geometric_stiffness)
- [`FRAME_GLOBAL_STIFFNESS`](#frame_global_stiffness)
- [`FRAME_LOCAL_GEOMETRIC_STIFFNESS`](#frame_local_geometric_stiffness)
- [`FRAME_LOCAL_STIFFNESS`](#frame_local_stiffness)
- [`FRAME_SOLVE`](#frame_solve)
- [`FRAME_SOLVE_PRESCRIBED`](#frame_solve_prescribed)
- [`FRAME_SOLVE_P_DELTA`](#frame_solve_p_delta)
- [`FRAME_SOLVE_WITH_AXIAL`](#frame_solve_with_axial)
- [`HALF_BANDWIDTH`](#half_bandwidth)
- [`INCLINED_RESTORE`](#inclined_restore)
- [`INCLINED_RESTRAIN`](#inclined_restrain)
- [`INCLINED_ROTATION`](#inclined_rotation)
- [`LDLT_SOLVE`](#ldlt_solve)
- [`LOCAL_LOAD`](#local_load)
- [`MEMBER_END_FORCES`](#member_end_forces)
- [`PROJECTED_LOAD`](#projected_load)
- [`RELEASED_FIXED_END`](#released_fixed_end)
- [`RELEASED_LOCAL_STIFFNESS`](#released_local_stiffness)
- [`SECTION_DEFLECTION`](#section_deflection)
- [`SECTION_DEFLECTION_COUPLE`](#section_deflection_couple)
- [`SECTION_DEFLECTION_LINEAR`](#section_deflection_linear)
- [`SECTION_DEFLECTION_POINT`](#section_deflection_point)
- [`SECTION_FORCES`](#section_forces)
- [`SECTION_FORCES_COUPLE`](#section_forces_couple)
- [`SECTION_FORCES_LINEAR`](#section_forces_linear)
- [`SECTION_FORCES_POINT`](#section_forces_point)
- [`SPRING_FIXED_END`](#spring_fixed_end)
- [`SPRING_LOCAL_STIFFNESS`](#spring_local_stiffness)
- [`TIMOSHENKO_GLOBAL_STIFFNESS`](#timoshenko_global_stiffness)
- [`TIMOSHENKO_LOCAL_STIFFNESS`](#timoshenko_local_stiffness)
- [`TRUSS_GLOBAL_STIFFNESS`](#truss_global_stiffness)
- [`TRUSS_SOLVE`](#truss_solve)
- [`TRUSS_SOLVE_IMPOSED`](#truss_solve_imposed)
- [`WORK_LEN`](#work_len)

### `BAR_FORCES`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

- **Call:** `=FRAME.BAR_FORCES(truss, disp, out)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | cell or range (values are read row by row) | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `disp` | cell or range (values are read row by row) | length, radians for frames | Displacement range, n values | none |
  | `out` | cell or range (values are read row by row) | force | Output range, one force per bar | none |

- **Result:** Bar forces as a column (force).
- **Errors:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.BAR_FORCES({3,3,2,1,0,0,4,0,2,3,0,1,100,2,0,2,100,2,1,2,100,2,0,1,1,0,0,0,0,1,0,1,0,0,0,0,2,0,-10,0},{0,0,0.001,0,0.0005,-0.002},{0,0,0})
```

```text
0.0500000000000; -0.0769230769231; -0.0769230769231
```

- **Method:** It multiplies the stiffness of each bar by the change of its length.

### `BAR_FORCES_IMPOSED`

**In plain words:** Tells you the axial force in each truss bar when the bars have an initial strain.

- **Call:** `=FRAME.BAR_FORCES_IMPOSED(truss, strain, disp, out)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | cell or range (values are read row by row) | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `strain` | cell or range (values are read row by row) | unitless | One finite initial strain per bar | elongation positive |
  | `disp` | cell or range (values are read row by row) | length, radians for frames | Displacement range, n values | none |
  | `out` | cell or range (values are read row by row) | force | Output range, one force per bar | none |

- **Result:** Bar forces as a column (force).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.BAR_FORCES_IMPOSED({3,3,2,1,0,0,4,0,2,3,0,1,100,2,0,2,100,2,1,2,100,2,0,1,1,0,0,0,0,1,0,1,0,0,0,0,2,0,-10,0},{0,0,0},{0,0,0.001,0,0.0005,-0.002},{0,0,0})
```

```text
0.0500000000000; -0.0769230769231; -0.0769230769231
```

- **Method:** It multiplies the elastic strain of each bar by `E A`, with the initial strain taken out.

### `CHECK_SLICES`

**In plain words:** Checks that the work, displacement and reaction lists are long enough for a solver.

- **Call:** `=FRAME.CHECK_SLICES(n, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | consistent units | Unitless degree-of-freedom count, safe nonnegative integer | see meaning |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length | Reaction range, n values | none |

- **Result:** TRUE when buffer lengths match (unitless).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.CHECK_SLICES(2,{0,0,0,0,0,0},{0,0},{0,0})
```

```text
TRUE
```

- **Method:** It compares each list length with the length that `n` needs.

### `FEF_AXIAL_POINT`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

- **Call:** `=FRAME.FEF_AXIAL_POINT(p, a, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | number in a cell | force | Point force | finite |
  | `a` | number in a cell | length | Distance from start | finite in [0,l] |
  | `l` | number in a cell | length | Member length | finite and positive |

- **Result:** Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length).
- **Errors:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_AXIAL_POINT(10,2,4)
```

```text
-5.00000000000; 0.00000000000; 0.00000000000; -5.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It shares the force between the two ends in the ratio of the distances.

### `FEF_AXIAL_UNIFORM`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

- **Call:** `=FRAME.FEF_AXIAL_UNIFORM(n, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | force/length | Axial distributed load | finite |
  | `l` | number in a cell | length | Member length | finite and positive |

- **Result:** Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length).
- **Errors:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_AXIAL_UNIFORM(10,4)
```

```text
-20.0000000000; 0.00000000000; 0.00000000000; -20.0000000000; 0.00000000000; 0.00000000000
```

- **Method:** It shares the total load `n·l` equally between the two ends.

### `FEF_COUPLE`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

- **Call:** `=FRAME.FEF_COUPLE(m, a, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | number in a cell | force times length | Couple | finite |
  | `a` | number in a cell | length | Distance | finite in [0,l] |
  | `l` | number in a cell | length units | Length | finite and positive |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_COUPLE(10,2,4)
```

```text
0.00000000000; 3.75000000000; 2.50000000000; 0.00000000000; -3.75000000000; 2.50000000000
```

- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### `FEF_LINEAR`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

- **Call:** `=FRAME.FEF_LINEAR(w1, w2, a, b, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | number in a cell | force/length | Load at a | finite |
  | `w2` | number in a cell | force/length | Load at b | finite |
  | `a` | number in a cell | length | Load start | finite and nonnegative, a < b |
  | `b` | number in a cell | length | Load end | finite with a < b <= l |
  | `l` | number in a cell | length | Member length | finite and positive |

- **Result:** Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length).
- **Errors:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_LINEAR(10,20,1,3,4)
```

```text
0.00000000000; -13.8125000000; -13.0416666667; 0.00000000000; -16.1875000000; 14.4583333333
```

- **Method:** It integrates the straight-line load against the beam shape functions.

### `FEF_PARTIAL_UNIFORM`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

- **Call:** `=FRAME.FEF_PARTIAL_UNIFORM(w, a, b, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | number in a cell | force/length | Local transverse load | finite |
  | `a` | number in a cell | length | Start distance | finite in [0,l] |
  | `b` | number in a cell | length | End distance | finite in (a,l] |
  | `l` | number in a cell | length units | Length | finite and positive |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_PARTIAL_UNIFORM(10,1,3,4)
```

```text
0.00000000000; -10.0000000000; -9.16666666667; 0.00000000000; -10.0000000000; 9.16666666667
```

- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### `FEF_POINT`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

- **Call:** `=FRAME.FEF_POINT(p, a, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | number in a cell | force | Local transverse force | finite |
  | `a` | number in a cell | length | Distance | finite in [0,l] |
  | `l` | number in a cell | length units | Length | finite and positive |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_POINT(10,2,4)
```

```text
0.00000000000; -5.00000000000; -5.00000000000; 0.00000000000; -5.00000000000; 5.00000000000
```

- **Method:** It uses the beam shape functions at the place of the force.

### `FEF_THERMAL`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

- **Call:** `=FRAME.FEF_THERMAL(e, a, i, alpha, dt, dt_grad, depth)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `a` | number in a cell | length² | Area | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `alpha` | number in a cell | inverse temperature | Thermal expansion coefficient | finite |
  | `dt` | number in a cell | temperature | Uniform temperature change | finite |
  | `dt_grad` | number in a cell | temperature | Top minus bottom temperature change | finite |
  | `depth` | number in a cell | length | Section depth | finite and positive |

- **Result:** Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length).
- **Errors:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_THERMAL(200,3,4,0.01,2,0,2)
```

```text
12.0000000000; 0.00000000000; 0.00000000000; -12.0000000000; 0.00000000000; 0.00000000000
```

- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### `FEF_UNIFORM`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

- **Call:** `=FRAME.FEF_UNIFORM(w, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | number in a cell | force/length | Local transverse load | finite |
  | `l` | number in a cell | length units | Length | finite and positive |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FEF_UNIFORM(10,4)
```

```text
0.00000000000; -20.0000000000; -13.3333333333; 0.00000000000; -20.0000000000; 13.3333333333
```

- **Method:** It uses the closed formula for a beam with both ends held.

### `FRAME3D_AMPLIFY_P_DELTA_AF`

**In plain words:** Makes a first-order sway value larger, to include the effect of a compression force.

- **Call:** `=FRAME.FRAME3D_AMPLIFY_P_DELTA_AF(first_order, p, p_cr)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `first_order` | number | deflection or moment | First-order sway value | finite |
  | `p` | number | force | Compression force | 0 <= p < p_cr |
  | `p_cr` | number | force | Elastic critical load of the sway mode | finite |

- **Result:** One value in the unit of `first_order`.
- **Errors:** an input is not finite or is out of its limits. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names.
- **Example:**

```excel
=FRAME.FRAME3D_AMPLIFY_P_DELTA_AF(10,25,100)
```

```text
13.3333333333
```

- **Method:** It divides `first_order` by `1 - p / p_cr`.

### `FRAME3D_COMBINE`

**In plain words:** Adds the results of load cases, each times its factor.

- **Call:** `=FRAME.FRAME3D_COMBINE(factors, cases)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `factors` | cell or range (values are read row by row) | unitless | One factor per load case | finite |
  | `cases` | cell or range (values are read row by row) | any one set of units | The values of the first case, then of the second, and so on | finite, equal lengths |

- **Result:** The combined values as a column.
- **Errors:** the cases do not have equal lengths, or a value is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names.
- **Example:**

```excel
=FRAME.FRAME3D_COMBINE({2,3},{1,2,10,20})
```

```text
32.0000000000, 64.0000000000
```

- **Method:** It adds each value of each case, times the factor of that case.

### `INCLINED_ROTATION`

**In plain words:** Gives the rotation matrix of an inclined support.

`=FRAME.INCLINED_ROTATION(cos, sin)`: `cos`² + `sin`² = 1. Result: the 3 by 3 T, row by row.

### `INCLINED_RESTRAIN`

**In plain words:** Rotates a dense system at one node and fixes the local y dof.

`=FRAME.INCLINED_RESTRAIN(k, f, node, cos, sin)`: `k` (n²), `f` (n), `node` from zero, `cos` and `sin` of the support angle. Result: k then f.

### `INCLINED_RESTORE`

**In plain words:** Rotates the values of a node from local to global axes.

`=FRAME.INCLINED_RESTORE(v, node, cos, sin)`: `v` (n), `node` from zero, `cos` and `sin` of the support angle. Result: n values.

### `HALF_BANDWIDTH`

**In plain words:** Gives the half-bandwidth of a dense matrix.

`=FRAME.HALF_BANDWIDTH(a, n)`: `a` (n² values, row by row), order `n`. Result: one value.

### `BAND_FROM_DENSE`

**In plain words:** Copies the lower band of a dense matrix.

`=FRAME.BAND_FROM_DENSE(a, n, bw)`: `a` (n²), `n`, half-bandwidth `bw`. Result: n (bw + 1) values.

### `BAND_LDLT_SOLVE`

**In plain words:** Solves a symmetric positive definite banded system.

`=FRAME.BAND_LDLT_SOLVE(band, bw, b)`: `band` from BAND_FROM_DENSE, `bw`, `b` (n). Result: x.

### `FRAME3D_GLOBAL_STIFFNESS`

**In plain words:** Tells you how stiff one space frame member is, in the global directions.

- **Call:** `=FRAME.FRAME3D_GLOBAL_STIFFNESS(e, g, area, iy, iz, j, start, end, up)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number | force/length² | Elastic modulus | finite and positive |
  | `g` | number | force/length² | Shear modulus | finite and positive |
  | `area` | number | length² | Area | finite and positive |
  | `iy` | number | length⁴ | Second moment of area about local y | finite and positive |
  | `iz` | number | length⁴ | Second moment of area about local z | finite and positive |
  | `j` | number | length⁴ | Torsion constant | finite and positive |
  | `start` | cell or range (three values) | length | Start coordinates [x, y, z] | finite |
  | `end` | cell or range (three values) | length | End coordinates [x, y, z] | finite, distinct from `start` |
  | `up` | cell or range (three values) | unitless | Direction that sets local z | finite, not along the member |

- **Result:** Row-major 12 by 12 entries as a column (144 values), consistent units.
- **Errors:** an input is not valid or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a wrong call: correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME3D_GLOBAL_STIFFNESS(200,80,3,2,4,1,{0,0,0},{2,0,0},{0,0,1})
```

- **Method:** It rotates the local stiffness table of the member to the global directions.

### `FRAME3D_LOCAL_STIFFNESS`

**In plain words:** Tells you how stiff one space frame member is, in its own directions.

- **Call:** `=FRAME.FRAME3D_LOCAL_STIFFNESS(e, g, area, iy, iz, j, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number | force/length² | Elastic modulus | finite and positive |
  | `g` | number | force/length² | Shear modulus | finite and positive |
  | `area` | number | length² | Area | finite and positive |
  | `iy` | number | length⁴ | Second moment of area about local y | finite and positive |
  | `iz` | number | length⁴ | Second moment of area about local z | finite and positive |
  | `j` | number | length⁴ | Torsion constant | finite and positive |
  | `l` | number | length | Member length | finite and positive |

- **Result:** Row-major 12 by 12 entries as a column (144 values), consistent units.
- **Errors:** an input is not valid or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names.
- **Example:**

```excel
=FRAME.FRAME3D_LOCAL_STIFFNESS(200,80,3,2,4,1,2)
```

- **Method:** It builds the table of axial, torsion and bending stiffness terms of the member.

### `FRAME3D_ROTATION`

**In plain words:** Tells you the three local directions of a space frame member.

- **Call:** `=FRAME.FRAME3D_ROTATION(start, end, up)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `start` | cell or range (three values) | length | Start coordinates [x, y, z] | finite |
  | `end` | cell or range (three values) | length | End coordinates [x, y, z] | finite, distinct from `start` |
  | `up` | cell or range (three values) | unitless | Direction that sets local z | finite, not along the member |

- **Result:** Rows x, y, z of the rotation matrix as a column (9 values).
- **Errors:** an input is not valid or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a wrong call: correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME3D_ROTATION({0,0,0},{3,4,0},{0,0,1})
```

```text
0.600000000000, 0.800000000000, 0.00000000000, 0.00000000000, 0.00000000000, 1.00000000000, 0.800000000000, -0.600000000000, 0.00000000000
```

- **Method:** It takes local x along the member and builds y and z at right angles to it from `up`.

### `FRAME_GLOBAL_GEOMETRIC_STIFFNESS`

**In plain words:** Tells you the extra stiffness that an axial force gives to one beam at any angle, in global axes.

- **Call:** `=FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS(n, start, end)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | force | Axial force | finite, positive in tension |
  | `start` | cell or range (values are read row by row) | length | Start [x, y] | finite, read row by row |
  | `end` | cell or range (values are read row by row) | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** Entries as a column (force/length, force, force times length), consistent units.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS(10,{0,0},{3,4})
```

```text
1.53600000000; -1.15200000000; -0.800000000000; -1.53600000000; 1.15200000000; -0.800000000000; -1.15200000000; 0.864000000000; 0.600000000000; 1.15200000000; -0.864000000000; 0.600000000000; -0.800000000000; 0.600000000000; 6.66666666667; 0.800000000000; -0.600000000000; -1.66666666667; -1.53600000000; 1.15200000000; 0.800000000000; 1.53600000000; -1.15200000000; 0.800000000000; 1.15200000000; -0.864000000000; -0.600000000000; -1.15200000000; 0.864000000000; -0.600000000000; -0.800000000000; 0.600000000000; -1.66666666667; 0.800000000000; -0.600000000000; 6.66666666667
```

- **Method:** It builds the local geometric table and turns it into global axes with the angle of the beam.

### `FRAME_GLOBAL_STIFFNESS`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

- **Call:** `=FRAME.FRAME_GLOBAL_STIFFNESS(e, a, i, start, end)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | kN/m² | Elastic modulus | finite and positive |
  | `a` | number in a cell | m² | Area | finite and positive |
  | `i` | number in a cell | m⁴ | Second moment of area | finite and positive |
  | `start` | number in a cell | m | Start coordinates [x, y] | finite, read row by row |
  | `end` | number in a cell | m | End coordinates [x, y] | finite and distinct from start, read row by row |

- **Result:** Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units.
- **Errors:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_GLOBAL_STIFFNESS(100,2,4,{0,0},{3,4})
```

```text
38.9760000000, 0.768000000000, -76.8000000000, -38.9760000000, -0.768000000000, -76.8000000000, 0.768000000000, 39.4240000000, 57.6000000000, -0.768000000000, -39.4240000000, 57.6000000000, -76.8000000000, 57.6000000000, 320.000000000, 76.8000000000, -57.6000000000, 160.000000000, -38.9760000000, -0.768000000000, 76.8000000000, 38.9760000000, 0.768000000000, 76.8000000000, -0.768000000000, -39.4240000000, -57.6000000000, 0.768000000000, 39.4240000000, -57.6000000000, -76.8000000000, 57.6000000000, 160.000000000, 76.8000000000, -57.6000000000, 320.000000000
```

- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### `FRAME_LOCAL_GEOMETRIC_STIFFNESS`

**In plain words:** Tells you the extra stiffness that an axial force gives to one beam, in the axes of the beam.

- **Call:** `=FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS(n, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | force units | Axial force | finite, positive in tension |
  | `l` | number in a cell | length units | Length | finite and positive |

- **Result:** Row-major stiffness entries as a column (force/length, force, force times length).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS(10,4)
```

```text
0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 3.00000000000, 1.00000000000, 0.00000000000, -3.00000000000, 1.00000000000, 0.00000000000, 1.00000000000, 5.33333333333, 0.00000000000, -1.00000000000, -1.33333333333, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -3.00000000000, -1.00000000000, 0.00000000000, 3.00000000000, -1.00000000000, 0.00000000000, 1.00000000000, -1.33333333333, 0.00000000000, -1.00000000000, 5.33333333333
```

- **Method:** It builds the geometric stiffness table from the axial force and the length.

### `FRAME_LOCAL_STIFFNESS`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

- **Call:** `=FRAME.FRAME_LOCAL_STIFFNESS(e, a, i, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | kN/m² | Elastic modulus | finite and positive |
  | `a` | number in a cell | m² | Area | finite and positive |
  | `i` | number in a cell | m⁴ | Second moment of area | finite and positive |
  | `l` | number in a cell | m | Length | finite and positive |

- **Result:** Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units.
- **Errors:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`). `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_LOCAL_STIFFNESS(100,2,4,2)
```

```text
100.000000000, 0.00000000000, 0.00000000000, -100.000000000, 0.00000000000, 0.00000000000, 0.00000000000, 600.000000000, 600.000000000, 0.00000000000, -600.000000000, 600.000000000, 0.00000000000, 600.000000000, 800.000000000, 0.00000000000, -600.000000000, 400.000000000, -100.000000000, 0.00000000000, 0.00000000000, 100.000000000, 0.00000000000, 0.00000000000, 0.00000000000, -600.000000000, -600.000000000, 0.00000000000, 600.000000000, -600.000000000, 0.00000000000, 600.000000000, 400.000000000, 0.00000000000, -600.000000000, 800.000000000
```

- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### `FRAME_SOLVE`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

- **Call:** `=FRAME.FRAME_SOLVE(frame, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | cell or range (values are read row by row) | consistent units | Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3 | see meaning |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length | Reaction range, n values | none |

- **Result:** One row: disp (length, radians), then react (force, force times length).
- **Errors:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_SOLVE({2,1,1,1,0,0,0,4,0,0,1,100,2,4,0,0,1,1,1,0,0,0,1,0,-10,0},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0})
```

```text
0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.533333333333, -0.200000000000, 0.00000000000, 10.0000000000, 40.0000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `FRAME_SOLVE_P_DELTA`

**In plain words:** Solves a frame again and again, until the axial forces stop changing, to include the extra bending that the axial forces cause.

- **Call:** `=FRAME.FRAME_SOLVE_P_DELTA(frame, max_iter, tol, axial, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | cell or range (values are read row by row) | consistent units | Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags | see meaning |
  | `max_iter` | number in a cell | unitless | Solve limit | integer from 1 to 4294967295 |
  | `tol` | number in a cell | unitless | Relative displacement tolerance | finite and positive |
  | `axial` | cell or range (values are read row by row) | force | One finite initial value per member | ; iteration starts from zero |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians for frames | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length for frames | Reaction range, n values | none |

- **Result:** One row: disp (length, radians for frames), react (force, force times length for frames), axial (force), iterations (unitless integer).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_SOLVE_P_DELTA({2,1,1,1,0,0,0,4,0,0,1,100,2,4,0,0,1,1,1,0,0,0,1,0,-10,0},20,0.001,{0},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0})
```

```text
0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.533333333333, -0.200000000000, 0.00000000000, 10.0000000000, 40.0000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 2.00000000000
```

- **Method:** It repeats the solve with the new axial forces until the relative change of the displacements is below `tol` or `max_iter` is reached.

### `FRAME_SOLVE_PRESCRIBED`

**In plain words:** Solves a frame when some supports move by a given distance.

- **Call:** `=FRAME.FRAME_SOLVE_PRESCRIBED(frame, prescribed, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | cell or range (values are read row by row) | consistent units | Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags | see meaning |
  | `prescribed` | cell or range (values are read row by row) | length, radians for frames | Finite displacement per dof | nonzero only at fixed components |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians for frames | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length for frames | Reaction range, n values | none |

- **Result:** One row: disp (length, radians for frames), react (force, force times length for frames).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_SOLVE_PRESCRIBED({2,1,1,1,0,0,0,4,0,0,1,100,2,4,0,0,1,1,1,0,0,0,1,0,-10,0},{0,0,0,0,0,0},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0})
```

```text
0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.533333333333, -0.200000000000, 0.00000000000, 10.0000000000, 40.0000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It moves the fixed degrees of freedom by the given values and solves for the others.

### `FRAME_SOLVE_WITH_AXIAL`

**In plain words:** Solves a frame when each member has a known axial force that changes its stiffness.

- **Call:** `=FRAME.FRAME_SOLVE_WITH_AXIAL(frame, axial, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | cell or range (values are read row by row) | consistent units | Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3 | see meaning |
  | `axial` | cell or range (values are read row by row) | force | One finite tension-positive axial force per member | none |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length | Reaction range, n values | none |

- **Result:** One row: disp (length, radians), then react (force, force times length).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.FRAME_SOLVE_WITH_AXIAL({2,1,1,1,0,0,0,4,0,0,1,100,2,4,0,0,1,1,1,0,0,0,1,0,-10,0},{5},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0})
```

```text
0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.493842301599, -0.184577648321, 0.00000000000, 10.0000000000, 37.5307884920, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It adds the geometric stiffness of each member to the stiffness of the structure and solves once.

### `LDLT_SOLVE`

**In plain words:** Solves a set of linear equations `A x = b` for `x`. `A` must be symmetric.

- **Call:** `=FRAME.LDLT_SOLVE(a, b)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | cell or range (values are read row by row) | consistent units | Row-major matrix range, at least n² values; lower triangle read; units consistent with Ax=b | see meaning |
  | `b` | cell or range (values are read row by row) | consistent units | Right-hand side range, n values; units consistent with Ax=b | see meaning |

- **Result:** Solution x as a column, units consistent with Ax=b.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.LDLT_SOLVE({4,1,1,3},{1,2})
```

```text
2.00000000000
```

- **Method:** It factors the lower triangle of `A` as `L D L^T` and then solves by substitution.

### `LOCAL_LOAD`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

- **Call:** `=FRAME.LOCAL_LOAD(qx, qy, start, end)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qx` | number in a cell | force/member length | Global X load | finite |
  | `qy` | number in a cell | force/member length | Global Y load | finite |
  | `start` | cell or range (values are read row by row) | length | Start [x, y] | finite, read row by row |
  | `end` | cell or range (values are read row by row) | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** Column [wx, wy] (force/member length).
- **Errors:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.LOCAL_LOAD(0,-10,{0,0},{3,4})
```

```text
-8.00000000000; -6.00000000000
```

- **Method:** It rotates the load by the angle of the member.

### `MEMBER_END_FORCES`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

- **Call:** `=FRAME.MEMBER_END_FORCES(frame, disp, out)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `frame` | cell or range (values are read row by row) | consistent units | Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3 | see meaning |
  | `disp` | cell or range (values are read row by row) | length, radians | Displacement range, n values | none |
  | `out` | cell or range (values are read row by row) | force, force times length | Output range, six values per member | none |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.MEMBER_END_FORCES({2,1,1,1,0,0,0,4,0,0,1,100,2,4,0,0,1,1,1,0,0,0,1,0,-10,0},{0,0,0,0,-0.01,0.001},{0})
```

```text
0.00000000000; 0.900000000000; 1.70000000000; 0.00000000000; -0.900000000000; 1.90000000000
```

- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### `PROJECTED_LOAD`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

- **Call:** `=FRAME.PROJECTED_LOAD(qy, start, end)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qy` | number in a cell | force/horizontal length | Vertical load | finite |
  | `start` | cell or range (values are read row by row) | length | Start [x, y] | finite, read row by row |
  | `end` | cell or range (values are read row by row) | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** Column [wx, wy] (force/member length).
- **Errors:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.PROJECTED_LOAD(-10,{0,0},{3,4})
```

```text
-4.80000000000; -3.60000000000
```

- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### `RELEASED_FIXED_END`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

- **Call:** `=FRAME.RELEASED_FIXED_END(l, fef, release)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | number in a cell | length units | Length | finite and positive |
  | `fef` | cell or range (values are read row by row) | force, force times length | Six finite local entries [N1,V1,M1,N2,V2,M2] | none |
  | `release` | number in a cell | consistent units | Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both | see meaning |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.RELEASED_FIXED_END(4,{0,-20,-13,0,-20,13},1)
```

```text
0.00000000000; -15.1250000000; 0.00000000000; 0.00000000000; -24.8750000000; 19.5000000000
```

- **Method:** It removes the moment of each hinged end by static condensation.

### `RELEASED_LOCAL_STIFFNESS`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

- **Call:** `=FRAME.RELEASED_LOCAL_STIFFNESS(e, a, i, l, release)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `a` | number in a cell | length² | Area | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `l` | number in a cell | length units | Length | finite and positive |
  | `release` | number in a cell | consistent units | Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both | see meaning |

- **Result:** Entries as a column (force/length, force, force times length), consistent units.
- **Errors:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.RELEASED_LOCAL_STIFFNESS(100,2,4,2,1)
```

```text
100.000000000; 0.00000000000; 0.00000000000; -100.000000000; 0.00000000000; 0.00000000000; 0.00000000000; 150.000000000; 0.00000000000; 0.00000000000; -150.000000000; 300.000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -100.000000000; 0.00000000000; 0.00000000000; 100.000000000; 0.00000000000; 0.00000000000; 0.00000000000; -150.000000000; 0.00000000000; 0.00000000000; 150.000000000; -300.000000000; 0.00000000000; 300.000000000; 0.00000000000; 0.00000000000; -300.000000000; 600.000000000
```

- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### `SECTION_DEFLECTION`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

- **Call:** `=FRAME.SECTION_DEFLECTION(d, e, i, w, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | cell or range (values are read row by row) | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `w` | number in a cell | force/length | Transverse load | finite |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [u,v] in local axes (length).
- **Errors:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_DEFLECTION({0,0,0,0,0.001,0.0005},200,4,10,4,2)
```

```text
0.00000000000, 0.00858333333333
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

### `SECTION_DEFLECTION_COUPLE`

**In plain words:** Tells you how far a place along a beam moves, when the beam has a couple.

- **Call:** `=FRAME.SECTION_DEFLECTION_COUPLE(d, e, i, m, a, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | cell or range (values are read row by row) | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `m` | number in a cell | force times length | Counterclockwise couple | finite |
  | `a` | number in a cell | length | Distance from start | finite in [0,l] |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [u,v] in local axes (length).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_DEFLECTION_COUPLE({0,0,0,0,0.001,0.0005},200,4,10,2,4,1)
```

```text
0.00000000000, -0.000718750000000
```

- **Method:** It integrates the beam equation from the end displacements and adds the couple.

### `SECTION_DEFLECTION_LINEAR`

**In plain words:** Tells you how far a place along a beam moves, when the beam has a load that changes in a straight line.

- **Call:** `=FRAME.SECTION_DEFLECTION_LINEAR(d, e, i, load, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | cell or range (values are read row by row) | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `load` | cell or range (values are read row by row) | force/length | Range [w1,w2,a,b]: finite loads | distances (length), 0 <= a < b <= l |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [u,v] in local axes (length).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_DEFLECTION_LINEAR({0,0,0,0,0.001,0.0005},200,4,{10,20,1,3},4,1)
```

```text
0.00000000000, 0.00533593750000
```

- **Method:** It integrates the beam equation from the end displacements and the linear load.

### `SECTION_DEFLECTION_POINT`

**In plain words:** Tells you how far a place along a beam moves, when the beam has a point load.

- **Call:** `=FRAME.SECTION_DEFLECTION_POINT(d, e, i, p, a, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | cell or range (values are read row by row) | length, radians | Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] | none |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `p` | number in a cell | force | Point force | finite |
  | `a` | number in a cell | length | Distance from start | finite in [0,l] |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [u,v] in local axes (length).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_DEFLECTION_POINT({0,0,0,0,0.001,0.0005},200,4,10,2,4,1)
```

```text
0.00000000000, 0.00214583333333
```

- **Method:** It integrates the beam equation from the end displacements and adds the point load.

### `SECTION_FORCES`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

- **Call:** `=FRAME.SECTION_FORCES(q, w, n, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | cell or range (values are read row by row) | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `w` | number in a cell | force/length | Transverse load | finite |
  | `n` | number in a cell | force/length | Axial distributed load | finite |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [N,V,M] (force, force, force times length), N positive in tension.
- **Errors:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_FORCES({0,-20,-13,0,-20,13},10,0,4,2)
```

```text
0.00000000000, 0.00000000000, -7.00000000000
```

- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### `SECTION_FORCES_COUPLE`

**In plain words:** Tells you the axial force, shear force and moment at one place along a beam that has a couple.

- **Call:** `=FRAME.SECTION_FORCES_COUPLE(q, m, a, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | cell or range (values are read row by row) | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `m` | number in a cell | force times length | Counterclockwise couple | finite |
  | `a` | number in a cell | length | Distance from start | finite in [0,l] |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [N,V,M] (force, force, force times length), N positive in tension.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_FORCES_COUPLE({0,-20,-13,0,-20,13},10,2,4,1)
```

```text
0.00000000000, -20.0000000000, -7.00000000000
```

- **Method:** It carries the end forces along the member and adds the jump of the couple.

### `SECTION_FORCES_LINEAR`

**In plain words:** Tells you the axial force, shear force and moment at one place along a beam that has a load that changes in a straight line.

- **Call:** `=FRAME.SECTION_FORCES_LINEAR(q, w1, w2, a, b, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | cell or range (values are read row by row) | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `w1` | number in a cell | force/length | Load at a | finite |
  | `w2` | number in a cell | force/length | Load at b | finite |
  | `a` | number in a cell | length | Distance from start | finite in [0,l] |
  | `b` | number in a cell | length | Load end | finite with a < b <= l |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [N,V,M] (force, force, force times length), N positive in tension.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_FORCES_LINEAR({0,-20,-13,0,-20,13},10,20,1,3,4,2)
```

```text
0.00000000000, -7.50000000000, -21.1666666667
```

- **Method:** It carries the end forces along the member and integrates the linear load.

### `SECTION_FORCES_POINT`

**In plain words:** Tells you the axial force, shear force and moment at one place along a beam that has a point load.

- **Call:** `=FRAME.SECTION_FORCES_POINT(q, p, a, l, x)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | cell or range (values are read row by row) | force, force times length | Six finite local end forces [N1,V1,M1,N2,V2,M2] | none |
  | `p` | number in a cell | force | Point force | finite |
  | `a` | number in a cell | length | Distance from start | finite in [0,l] |
  | `l` | number in a cell | length | Member length | finite and positive |
  | `x` | number in a cell | length | Station from start | finite in [0,l] |

- **Result:** One row [N,V,M] (force, force, force times length), N positive in tension.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SECTION_FORCES_POINT({0,-20,-13,0,-20,13},10,2,4,1)
```

```text
0.00000000000, -20.0000000000, -7.00000000000
```

- **Method:** It carries the end forces along the member and adds the effect of the point load.

### `SPRING_FIXED_END`

**In plain words:** Tells you the fixed-end forces of a beam when its ends are held by rotation springs.

- **Call:** `=FRAME.SPRING_FIXED_END(e, i, l, k1, k2, fef)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `l` | number in a cell | length units | Length | finite and positive |
  | `k1` | number in a cell | force times length | Start rotational stiffness | finite and nonnegative |
  | `k2` | number in a cell | force times length | End rotational stiffness | finite and nonnegative |
  | `fef` | cell or range (values are read row by row) | force, force times length | Six finite local entries [N1,V1,M1,N2,V2,M2] | none |

- **Result:** Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SPRING_FIXED_END(200,4,2,50,60,{0,-20,-13,0,-20,13})
```

```text
0.00000000000; -19.9256788947; -0.761791329204; 0.00000000000; -20.0743211053; 0.910433539781
```

- **Method:** It reduces the fixed-end forces with the spring stiffness at each end.

### `SPRING_LOCAL_STIFFNESS`

**In plain words:** Tells you how stiff one beam is when its ends are held by rotation springs.

- **Call:** `=FRAME.SPRING_LOCAL_STIFFNESS(e, a, i, l, k1, k2)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `a` | number in a cell | length² | Area | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `l` | number in a cell | length units | Length | finite and positive |
  | `k1` | number in a cell | force times length | Start rotational stiffness | finite and nonnegative |
  | `k2` | number in a cell | force times length | End rotational stiffness | finite and nonnegative |

- **Result:** Entries as a column (force/length, force, force times length), consistent units.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.SPRING_LOCAL_STIFFNESS(200,3,4,2,50,60)
```

```text
300.000000000; 0.00000000000; 0.00000000000; -300.000000000; 0.00000000000; 0.00000000000; 0.00000000000; 26.8699380657; 24.5831348261; 0.00000000000; -26.8699380657; 29.1567413054; 0.00000000000; 24.5831348261; 48.0228680324; 0.00000000000; -24.5831348261; 1.14340161982; -300.000000000; 0.00000000000; 0.00000000000; 300.000000000; 0.00000000000; 0.00000000000; 0.00000000000; -26.8699380657; -24.5831348261; 0.00000000000; 26.8699380657; -29.1567413054; 0.00000000000; 29.1567413054; 1.14340161982; 0.00000000000; -29.1567413054; 57.1700809909
```

- **Method:** It builds the beam table with a spring in series at each end.

### `TIMOSHENKO_GLOBAL_STIFFNESS`

**In plain words:** Tells you how stiff one thick beam is, at any angle in the structure.

- **Call:** `=FRAME.TIMOSHENKO_GLOBAL_STIFFNESS(e, g, a, a_shear, i, start, end)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `g` | number in a cell | force/length² | Shear modulus | finite and positive |
  | `a` | number in a cell | length² | Area | finite and positive |
  | `a_shear` | number in a cell | length² | Shear area | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `start` | cell or range (values are read row by row) | length | Start [x, y] | finite, read row by row |
  | `end` | cell or range (values are read row by row) | length | End [x, y] | finite and distinct from start, read row by row |

- **Result:** Entries as a column (force/length, force, force times length), consistent units.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.TIMOSHENKO_GLOBAL_STIFFNESS(200,80,3,2,4,{0,0},{3,4})
```

```text
57.6564705882; 46.7576470588; -45.1764705882; -57.6564705882; -46.7576470588; -45.1764705882; 46.7576470588; 84.9317647059; 33.8823529412; -46.7576470588; -84.9317647059; 33.8823529412; -45.1764705882; 33.8823529412; 301.176470588; 45.1764705882; -33.8823529412; -18.8235294118; -57.6564705882; -46.7576470588; 45.1764705882; 57.6564705882; 46.7576470588; 45.1764705882; -46.7576470588; -84.9317647059; -33.8823529412; 46.7576470588; 84.9317647059; -33.8823529412; -45.1764705882; 33.8823529412; -18.8235294118; 45.1764705882; -33.8823529412; 301.176470588
```

- **Method:** It builds the local Timoshenko table and turns it into global axes.

### `TIMOSHENKO_LOCAL_STIFFNESS`

**In plain words:** Tells you how stiff one thick beam is, in the axes of the beam. It includes the bending that shear causes.

- **Call:** `=FRAME.TIMOSHENKO_LOCAL_STIFFNESS(e, g, a, a_shear, i, l)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | force/length² | Elastic modulus | finite and positive |
  | `g` | number in a cell | force/length² | Shear modulus | finite and positive |
  | `a` | number in a cell | length² | Area | finite and positive |
  | `a_shear` | number in a cell | length² | Shear area | finite and positive |
  | `i` | number in a cell | length⁴ | Second moment of area | finite and positive |
  | `l` | number in a cell | length units | Length | finite and positive |

- **Result:** Entries as a column (force/length, force, force times length), consistent units.
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.TIMOSHENKO_LOCAL_STIFFNESS(200,80,3,2,4,2)
```

```text
300.000000000; 0.00000000000; 0.00000000000; -300.000000000; 0.00000000000; 0.00000000000; 0.00000000000; 75.0000000000; 75.0000000000; 0.00000000000; -75.0000000000; 75.0000000000; 0.00000000000; 75.0000000000; 475.000000000; 0.00000000000; -75.0000000000; -325.000000000; -300.000000000; 0.00000000000; 0.00000000000; 300.000000000; 0.00000000000; 0.00000000000; 0.00000000000; -75.0000000000; -75.0000000000; 0.00000000000; 75.0000000000; -75.0000000000; 0.00000000000; 75.0000000000; -325.000000000; 0.00000000000; -75.0000000000; 475.000000000
```

- **Method:** It builds the Timoshenko beam table from `E`, `G`, the area, the shear area, the inertia and the length.

### `TRUSS_GLOBAL_STIFFNESS`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

- **Call:** `=FRAME.TRUSS_GLOBAL_STIFFNESS(e, a, start, end)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | kN/m² | Elastic modulus | finite and positive |
  | `a` | number in a cell | m² | Area | finite and positive |
  | `start` | number in a cell | m | Start coordinates [x, y] | finite, read row by row |
  | `end` | number in a cell | m | End coordinates [x, y] | finite and distinct from start, read row by row |

- **Result:** Row-major stiffness entries as a column (kN/m), consistent units.
- **Errors:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.TRUSS_GLOBAL_STIFFNESS(100,2,{0,0},{3,4})
```

```text
14.4000000000, 19.2000000000, -14.4000000000, -19.2000000000, 19.2000000000, 25.6000000000, -19.2000000000, -25.6000000000, -14.4000000000, -19.2000000000, 14.4000000000, 19.2000000000, -19.2000000000, -25.6000000000, 19.2000000000, 25.6000000000
```

- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### `TRUSS_SOLVE`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

- **Call:** `=FRAME.TRUSS_SOLVE(truss, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | cell or range (values are read row by row) | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians for frames | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length for frames | Reaction range, n values | none |

- **Result:** One row: disp (length, radians for frames), react (force, force times length for frames).
- **Errors:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.TRUSS_SOLVE({3,3,2,1,0,0,4,0,2,3,0,1,100,2,0,2,100,2,1,2,100,2,0,1,1,0,0,0,0,1,0,1,0,0,0,0,2,0,-10,0},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0})
```

```text
0.00000000000, 0.00000000000, 0.0666666666667, 0.00000000000, 0.0333333333333, -0.152422684947, 0.00000000000, 5.00000000000, 0.00000000000, 5.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `TRUSS_SOLVE_IMPOSED`

**In plain words:** Solves a truss when the bars have an initial strain, for example from a temperature change, or when supports move.

- **Call:** `=FRAME.TRUSS_SOLVE_IMPOSED(truss, strain, prescribed, work, disp, react)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `truss` | cell or range (values are read row by row) | consistent units | Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1 | see meaning |
  | `strain` | cell or range (values are read row by row) | unitless | One finite initial strain per bar | elongation positive |
  | `prescribed` | cell or range (values are read row by row) | length, radians for frames | Finite displacement per dof | nonzero only at fixed components |
  | `work` | cell or range (values are read row by row) | n+1 | Workspace range, at least n | values; consistent units |
  | `disp` | cell or range (values are read row by row) | length, radians for frames | Displacement range, n values | none |
  | `react` | cell or range (values are read row by row) | force, force times length for frames | Reaction range, n values | none |

- **Result:** One row: disp (length, radians for frames), react (force, force times length for frames).
- **Errors:** The inputs are not valid. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.TRUSS_SOLVE_IMPOSED({3,3,2,1,0,0,4,0,2,3,0,1,100,2,0,2,100,2,1,2,100,2,0,1,1,0,0,0,0,1,0,1,0,0,0,0,2,0,-10,0},{0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},{0,0,0,0,0,0},{0,0,0,0,0,0})
```

```text
0.00000000000, 0.00000000000, 0.0666666666667, 0.00000000000, 0.0333333333333, -0.152422684947, 0.00000000000, 5.00000000000, 0.00000000000, 5.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It adds the force of the initial strain of each bar to the loads and solves.

### `WORK_LEN`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

- **Call:** `=FRAME.WORK_LEN(n)`. The add-in uses double precision (`f64`) only.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | consistent units | Unitless count, integer from 0 to 65535; result must fit 32 bits | see meaning |

- **Result:** Workspace value count (unitless integer).
- **Errors:** it does not return an error. A very large `n` makes the number too big for the type. `#NUM!` shows an input that is not valid or a result that is not finite: read the hover text, then correct the input that it names. `#VALUE!` shows a mechanism (the structure is not held enough) or a wrong call: add supports or correct the argument ranges.
- **Example:**

```excel
=FRAME.WORK_LEN(6)
```

```text
42.0000000000
```

- **Method:** It multiplies `n` by `n + 1`.

### `FEF_AXIAL_POINT_U`

**In plain words:** The same as `FEF_AXIAL_POINT`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_AXIAL_POINT_U(p, a, l, sd_p, sd_a, sd_l)`. Give the inputs of `FEF_AXIAL_POINT` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | number in a cell | as for `FEF_AXIAL_POINT` | Value of p, as in FEF_AXIAL_POINT. | as for `FEF_AXIAL_POINT` |
  | `a` | number in a cell | as for `FEF_AXIAL_POINT` | Value of a, as in FEF_AXIAL_POINT. | as for `FEF_AXIAL_POINT` |
  | `l` | number in a cell | as for `FEF_AXIAL_POINT` | Value of l, as in FEF_AXIAL_POINT. | as for `FEF_AXIAL_POINT` |
  | `sd_p` | number in a cell | as for `FEF_AXIAL_POINT` | Standard deviation of p, same unit; an empty cell counts as 0. | as for `FEF_AXIAL_POINT` |
  | `sd_a` | number in a cell | as for `FEF_AXIAL_POINT` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FEF_AXIAL_POINT` |
  | `sd_l` | number in a cell | as for `FEF_AXIAL_POINT` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_AXIAL_POINT` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_AXIAL_POINT`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_AXIAL_POINT`.
- **Example:** Enter `=FRAME.FEF_AXIAL_POINT_U` with the same inputs as `FEF_AXIAL_POINT` and one standard deviation cell for each input.

### `FEF_AXIAL_UNIFORM_U`

**In plain words:** The same as `FEF_AXIAL_UNIFORM`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_AXIAL_UNIFORM_U(n, l, sd_n, sd_l)`. Give the inputs of `FEF_AXIAL_UNIFORM` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | as for `FEF_AXIAL_UNIFORM` | Value of n, as in FEF_AXIAL_UNIFORM. | as for `FEF_AXIAL_UNIFORM` |
  | `l` | number in a cell | as for `FEF_AXIAL_UNIFORM` | Value of l, as in FEF_AXIAL_UNIFORM. | as for `FEF_AXIAL_UNIFORM` |
  | `sd_n` | number in a cell | as for `FEF_AXIAL_UNIFORM` | Standard deviation of n, same unit; an empty cell counts as 0. | as for `FEF_AXIAL_UNIFORM` |
  | `sd_l` | number in a cell | as for `FEF_AXIAL_UNIFORM` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_AXIAL_UNIFORM` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_AXIAL_UNIFORM`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_AXIAL_UNIFORM`.
- **Example:** Enter `=FRAME.FEF_AXIAL_UNIFORM_U` with the same inputs as `FEF_AXIAL_UNIFORM` and one standard deviation cell for each input.

### `FEF_COUPLE_U`

**In plain words:** The same as `FEF_COUPLE`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_COUPLE_U(m, a, l, sd_m, sd_a, sd_l)`. Give the inputs of `FEF_COUPLE` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | number in a cell | as for `FEF_COUPLE` | Value of m, as in FEF_COUPLE. | as for `FEF_COUPLE` |
  | `a` | number in a cell | as for `FEF_COUPLE` | Value of a, as in FEF_COUPLE. | as for `FEF_COUPLE` |
  | `l` | number in a cell | as for `FEF_COUPLE` | Value of l, as in FEF_COUPLE. | as for `FEF_COUPLE` |
  | `sd_m` | number in a cell | as for `FEF_COUPLE` | Standard deviation of m, same unit; an empty cell counts as 0. | as for `FEF_COUPLE` |
  | `sd_a` | number in a cell | as for `FEF_COUPLE` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FEF_COUPLE` |
  | `sd_l` | number in a cell | as for `FEF_COUPLE` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_COUPLE` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_COUPLE`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_COUPLE`.
- **Example:** Enter `=FRAME.FEF_COUPLE_U` with the same inputs as `FEF_COUPLE` and one standard deviation cell for each input.

### `FEF_LINEAR_U`

**In plain words:** The same as `FEF_LINEAR`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_LINEAR_U(w1, w2, a, b, l, sd_w1, sd_w2, sd_a, sd_b, sd_l)`. Give the inputs of `FEF_LINEAR` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | number in a cell | as for `FEF_LINEAR` | Value of w1, as in FEF_LINEAR. | as for `FEF_LINEAR` |
  | `w2` | number in a cell | as for `FEF_LINEAR` | Value of w2, as in FEF_LINEAR. | as for `FEF_LINEAR` |
  | `a` | number in a cell | as for `FEF_LINEAR` | Value of a, as in FEF_LINEAR. | as for `FEF_LINEAR` |
  | `b` | number in a cell | as for `FEF_LINEAR` | Value of b, as in FEF_LINEAR. | as for `FEF_LINEAR` |
  | `l` | number in a cell | as for `FEF_LINEAR` | Value of l, as in FEF_LINEAR. | as for `FEF_LINEAR` |
  | `sd_w1` | number in a cell | as for `FEF_LINEAR` | Standard deviation of w1, same unit; an empty cell counts as 0. | as for `FEF_LINEAR` |
  | `sd_w2` | number in a cell | as for `FEF_LINEAR` | Standard deviation of w2, same unit; an empty cell counts as 0. | as for `FEF_LINEAR` |
  | `sd_a` | number in a cell | as for `FEF_LINEAR` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FEF_LINEAR` |
  | `sd_b` | number in a cell | as for `FEF_LINEAR` | Standard deviation of b, same unit; an empty cell counts as 0. | as for `FEF_LINEAR` |
  | `sd_l` | number in a cell | as for `FEF_LINEAR` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_LINEAR` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_LINEAR`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_LINEAR`.
- **Example:** Enter `=FRAME.FEF_LINEAR_U` with the same inputs as `FEF_LINEAR` and one standard deviation cell for each input.

### `FEF_PARTIAL_UNIFORM_U`

**In plain words:** The same as `FEF_PARTIAL_UNIFORM`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_PARTIAL_UNIFORM_U(w, a, b, l, sd_w, sd_a, sd_b, sd_l)`. Give the inputs of `FEF_PARTIAL_UNIFORM` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Value of w, as in FEF_PARTIAL_UNIFORM. | as for `FEF_PARTIAL_UNIFORM` |
  | `a` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Value of a, as in FEF_PARTIAL_UNIFORM. | as for `FEF_PARTIAL_UNIFORM` |
  | `b` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Value of b, as in FEF_PARTIAL_UNIFORM. | as for `FEF_PARTIAL_UNIFORM` |
  | `l` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Value of l, as in FEF_PARTIAL_UNIFORM. | as for `FEF_PARTIAL_UNIFORM` |
  | `sd_w` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Standard deviation of w, same unit; an empty cell counts as 0. | as for `FEF_PARTIAL_UNIFORM` |
  | `sd_a` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FEF_PARTIAL_UNIFORM` |
  | `sd_b` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Standard deviation of b, same unit; an empty cell counts as 0. | as for `FEF_PARTIAL_UNIFORM` |
  | `sd_l` | number in a cell | as for `FEF_PARTIAL_UNIFORM` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_PARTIAL_UNIFORM` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_PARTIAL_UNIFORM`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_PARTIAL_UNIFORM`.
- **Example:** Enter `=FRAME.FEF_PARTIAL_UNIFORM_U` with the same inputs as `FEF_PARTIAL_UNIFORM` and one standard deviation cell for each input.

### `FEF_POINT_U`

**In plain words:** The same as `FEF_POINT`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_POINT_U(p, a, l, sd_p, sd_a, sd_l)`. Give the inputs of `FEF_POINT` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | number in a cell | as for `FEF_POINT` | Value of p, as in FEF_POINT. | as for `FEF_POINT` |
  | `a` | number in a cell | as for `FEF_POINT` | Value of a, as in FEF_POINT. | as for `FEF_POINT` |
  | `l` | number in a cell | as for `FEF_POINT` | Value of l, as in FEF_POINT. | as for `FEF_POINT` |
  | `sd_p` | number in a cell | as for `FEF_POINT` | Standard deviation of p, same unit; an empty cell counts as 0. | as for `FEF_POINT` |
  | `sd_a` | number in a cell | as for `FEF_POINT` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FEF_POINT` |
  | `sd_l` | number in a cell | as for `FEF_POINT` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_POINT` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_POINT`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_POINT`.
- **Example:** Enter `=FRAME.FEF_POINT_U` with the same inputs as `FEF_POINT` and one standard deviation cell for each input.

### `FEF_THERMAL_U`

**In plain words:** The same as `FEF_THERMAL`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_THERMAL_U(e, a, i, alpha, dt, dt_grad, depth, sd_e, sd_a, sd_i, sd_alpha, sd_dt, sd_dt_grad, sd_depth)`. Give the inputs of `FEF_THERMAL` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `FEF_THERMAL` | Value of e, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `a` | number in a cell | as for `FEF_THERMAL` | Value of a, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `i` | number in a cell | as for `FEF_THERMAL` | Value of i, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `alpha` | number in a cell | as for `FEF_THERMAL` | Value of alpha, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `dt` | number in a cell | as for `FEF_THERMAL` | Value of dt, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `dt_grad` | number in a cell | as for `FEF_THERMAL` | Value of dt_grad, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `depth` | number in a cell | as for `FEF_THERMAL` | Value of depth, as in FEF_THERMAL. | as for `FEF_THERMAL` |
  | `sd_e` | number in a cell | as for `FEF_THERMAL` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |
  | `sd_a` | number in a cell | as for `FEF_THERMAL` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |
  | `sd_i` | number in a cell | as for `FEF_THERMAL` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |
  | `sd_alpha` | number in a cell | as for `FEF_THERMAL` | Standard deviation of alpha, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |
  | `sd_dt` | number in a cell | as for `FEF_THERMAL` | Standard deviation of dt, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |
  | `sd_dt_grad` | number in a cell | as for `FEF_THERMAL` | Standard deviation of dt_grad, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |
  | `sd_depth` | number in a cell | as for `FEF_THERMAL` | Standard deviation of depth, same unit; an empty cell counts as 0. | as for `FEF_THERMAL` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_THERMAL`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_THERMAL`.
- **Example:** Enter `=FRAME.FEF_THERMAL_U` with the same inputs as `FEF_THERMAL` and one standard deviation cell for each input.

### `FEF_UNIFORM_U`

**In plain words:** The same as `FEF_UNIFORM`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FEF_UNIFORM_U(w, l, sd_w, sd_l)`. Give the inputs of `FEF_UNIFORM` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | number in a cell | as for `FEF_UNIFORM` | Value of w, as in FEF_UNIFORM. | as for `FEF_UNIFORM` |
  | `l` | number in a cell | as for `FEF_UNIFORM` | Value of l, as in FEF_UNIFORM. | as for `FEF_UNIFORM` |
  | `sd_w` | number in a cell | as for `FEF_UNIFORM` | Standard deviation of w, same unit; an empty cell counts as 0. | as for `FEF_UNIFORM` |
  | `sd_l` | number in a cell | as for `FEF_UNIFORM` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FEF_UNIFORM` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FEF_UNIFORM`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FEF_UNIFORM`.
- **Example:** Enter `=FRAME.FEF_UNIFORM_U` with the same inputs as `FEF_UNIFORM` and one standard deviation cell for each input.

### `FRAME3D_GLOBAL_STIFFNESS_U`

**In plain words:** The same as `FRAME3D_GLOBAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME3D_GLOBAL_STIFFNESS_U(e, g, area, iy, iz, j, s0, s1, s2, t0, t1, t2, u0, u1, u2, sd_e, sd_g, sd_area, sd_iy, sd_iz, sd_j, sd_s0, sd_s1, sd_s2, sd_t0, sd_t1, sd_t2, sd_u0, sd_u1, sd_u2)`. Give the inputs of `FRAME3D_GLOBAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of e, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `g` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of g, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `area` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of area, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `iy` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of iy, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `iz` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of iz, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `j` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of j, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `s0` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of s0, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `s1` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of s1, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `s2` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of s2, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `t0` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of t0, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `t1` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of t1, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `t2` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of t2, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `u0` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of u0, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `u1` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of u1, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `u2` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Value of u2, as in FRAME3D_GLOBAL_STIFFNESS. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_g` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of g, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_area` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of area, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_iy` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of iy, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_iz` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of iz, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_j` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of j, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_s0` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_s1` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_s2` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of s2, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_t0` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_t1` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_t2` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of t2, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_u0` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of u0, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_u1` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of u1, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |
  | `sd_u2` | number in a cell | as for `FRAME3D_GLOBAL_STIFFNESS` | Standard deviation of u2, same unit; an empty cell counts as 0. | as for `FRAME3D_GLOBAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME3D_GLOBAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME3D_GLOBAL_STIFFNESS`.
- **Example:** Enter `=FRAME.FRAME3D_GLOBAL_STIFFNESS_U` with the same inputs as `FRAME3D_GLOBAL_STIFFNESS` and one standard deviation cell for each input.

### `FRAME_GLOBAL_GEOMETRIC_STIFFNESS_U`

**In plain words:** The same as `FRAME_GLOBAL_GEOMETRIC_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS_U(n, s0, s1, t0, t1, sd_n, sd_s0, sd_s1, sd_t0, sd_t1)`. Give the inputs of `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Value of n, as in FRAME_GLOBAL_GEOMETRIC_STIFFNESS. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `s0` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Value of s0, as in FRAME_GLOBAL_GEOMETRIC_STIFFNESS. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `s1` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Value of s1, as in FRAME_GLOBAL_GEOMETRIC_STIFFNESS. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `t0` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Value of t0, as in FRAME_GLOBAL_GEOMETRIC_STIFFNESS. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `t1` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Value of t1, as in FRAME_GLOBAL_GEOMETRIC_STIFFNESS. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `sd_n` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Standard deviation of n, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `sd_s0` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `sd_s1` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `sd_t0` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |
  | `sd_t1` | number in a cell | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME_GLOBAL_GEOMETRIC_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME_GLOBAL_GEOMETRIC_STIFFNESS`.
- **Example:** Enter `=FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS_U` with the same inputs as `FRAME_GLOBAL_GEOMETRIC_STIFFNESS` and one standard deviation cell for each input.

### `FRAME_GLOBAL_STIFFNESS_U`

**In plain words:** The same as `FRAME_GLOBAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME_GLOBAL_STIFFNESS_U(e, a, i, s0, s1, t0, t1, sd_e, sd_a, sd_i, sd_s0, sd_s1, sd_t0, sd_t1)`. Give the inputs of `FRAME_GLOBAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of e, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `a` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of a, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `i` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of i, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `s0` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of s0, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `s1` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of s1, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `t0` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of t0, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `t1` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Value of t1, as in FRAME_GLOBAL_STIFFNESS. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_i` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_s0` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_s1` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_t0` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |
  | `sd_t1` | number in a cell | as for `FRAME_GLOBAL_STIFFNESS` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `FRAME_GLOBAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME_GLOBAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME_GLOBAL_STIFFNESS`.
- **Example:** Enter `=FRAME.FRAME_GLOBAL_STIFFNESS_U` with the same inputs as `FRAME_GLOBAL_STIFFNESS` and one standard deviation cell for each input.

### `FRAME_LOCAL_GEOMETRIC_STIFFNESS_U`

**In plain words:** The same as `FRAME_LOCAL_GEOMETRIC_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS_U(n, l, sd_n, sd_l)`. Give the inputs of `FRAME_LOCAL_GEOMETRIC_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number in a cell | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` | Value of n, as in FRAME_LOCAL_GEOMETRIC_STIFFNESS. | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` |
  | `l` | number in a cell | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` | Value of l, as in FRAME_LOCAL_GEOMETRIC_STIFFNESS. | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` |
  | `sd_n` | number in a cell | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` | Standard deviation of n, same unit; an empty cell counts as 0. | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` |
  | `sd_l` | number in a cell | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME_LOCAL_GEOMETRIC_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME_LOCAL_GEOMETRIC_STIFFNESS`.
- **Example:** Enter `=FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS_U` with the same inputs as `FRAME_LOCAL_GEOMETRIC_STIFFNESS` and one standard deviation cell for each input.

### `FRAME_LOCAL_STIFFNESS_U`

**In plain words:** The same as `FRAME_LOCAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME_LOCAL_STIFFNESS_U(e, a, i, l, sd_e, sd_a, sd_i, sd_l)`. Give the inputs of `FRAME_LOCAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Value of e, as in FRAME_LOCAL_STIFFNESS. | as for `FRAME_LOCAL_STIFFNESS` |
  | `a` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Value of a, as in FRAME_LOCAL_STIFFNESS. | as for `FRAME_LOCAL_STIFFNESS` |
  | `i` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Value of i, as in FRAME_LOCAL_STIFFNESS. | as for `FRAME_LOCAL_STIFFNESS` |
  | `l` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Value of l, as in FRAME_LOCAL_STIFFNESS. | as for `FRAME_LOCAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `FRAME_LOCAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `FRAME_LOCAL_STIFFNESS` |
  | `sd_i` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `FRAME_LOCAL_STIFFNESS` |
  | `sd_l` | number in a cell | as for `FRAME_LOCAL_STIFFNESS` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FRAME_LOCAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME_LOCAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME_LOCAL_STIFFNESS`.
- **Example:** Enter `=FRAME.FRAME_LOCAL_STIFFNESS_U` with the same inputs as `FRAME_LOCAL_STIFFNESS` and one standard deviation cell for each input.

### `FRAME3D_AMPLIFY_P_DELTA_AF_U`

**In plain words:** The same as `FRAME3D_AMPLIFY_P_DELTA_AF`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME3D_AMPLIFY_P_DELTA_AF_U(first_order, p, p_cr, sd_first_order, sd_p, sd_p_cr)`. Give the inputs of `FRAME3D_AMPLIFY_P_DELTA_AF` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `first_order` | number in a cell | as for `FRAME3D_AMPLIFY_P_DELTA_AF` | Value of first_order, as in FRAME3D_AMPLIFY_P_DELTA_AF. | as for `FRAME3D_AMPLIFY_P_DELTA_AF` |
  | `p` | number in a cell | as for `FRAME3D_AMPLIFY_P_DELTA_AF` | Value of p, as in FRAME3D_AMPLIFY_P_DELTA_AF. | as for `FRAME3D_AMPLIFY_P_DELTA_AF` |
  | `p_cr` | number in a cell | as for `FRAME3D_AMPLIFY_P_DELTA_AF` | Value of p_cr, as in FRAME3D_AMPLIFY_P_DELTA_AF. | as for `FRAME3D_AMPLIFY_P_DELTA_AF` |
  | `sd_first_order` | number in a cell | as for `FRAME3D_AMPLIFY_P_DELTA_AF` | Standard deviation of first_order, same unit; an empty cell counts as 0. | as for `FRAME3D_AMPLIFY_P_DELTA_AF` |
  | `sd_p` | number in a cell | as for `FRAME3D_AMPLIFY_P_DELTA_AF` | Standard deviation of p, same unit; an empty cell counts as 0. | as for `FRAME3D_AMPLIFY_P_DELTA_AF` |
  | `sd_p_cr` | number in a cell | as for `FRAME3D_AMPLIFY_P_DELTA_AF` | Standard deviation of p_cr, same unit; an empty cell counts as 0. | as for `FRAME3D_AMPLIFY_P_DELTA_AF` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME3D_AMPLIFY_P_DELTA_AF`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME3D_AMPLIFY_P_DELTA_AF`.
- **Example:** Enter `=FRAME.FRAME3D_AMPLIFY_P_DELTA_AF_U` with the same inputs as `FRAME3D_AMPLIFY_P_DELTA_AF` and one standard deviation cell for each input.

### `FRAME3D_LOCAL_STIFFNESS_U`

**In plain words:** The same as `FRAME3D_LOCAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.FRAME3D_LOCAL_STIFFNESS_U(e, g, area, iy, iz, j, l, sd_e, sd_g, sd_area, sd_iy, sd_iz, sd_j, sd_l)`. Give the inputs of `FRAME3D_LOCAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of e, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `g` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of g, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `area` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of area, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `iy` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of iy, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `iz` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of iz, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `j` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of j, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `l` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Value of l, as in FRAME3D_LOCAL_STIFFNESS. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_g` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of g, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_area` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of area, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_iy` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of iy, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_iz` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of iz, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_j` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of j, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |
  | `sd_l` | number in a cell | as for `FRAME3D_LOCAL_STIFFNESS` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `FRAME3D_LOCAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `FRAME3D_LOCAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `FRAME3D_LOCAL_STIFFNESS`.
- **Example:** Enter `=FRAME.FRAME3D_LOCAL_STIFFNESS_U` with the same inputs as `FRAME3D_LOCAL_STIFFNESS` and one standard deviation cell for each input.

### `INCLINED_ROTATION_U`

**In plain words:** The same as `INCLINED_ROTATION`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.INCLINED_ROTATION_U(cos, sin, sd_cos, sd_sin)`. Give the inputs of `INCLINED_ROTATION` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cos` | number in a cell | as for `INCLINED_ROTATION` | Value of cos, as in INCLINED_ROTATION. | as for `INCLINED_ROTATION` |
  | `sin` | number in a cell | as for `INCLINED_ROTATION` | Value of sin, as in INCLINED_ROTATION. | as for `INCLINED_ROTATION` |
  | `sd_cos` | number in a cell | as for `INCLINED_ROTATION` | Standard deviation of cos, same unit; an empty cell counts as 0. | as for `INCLINED_ROTATION` |
  | `sd_sin` | number in a cell | as for `INCLINED_ROTATION` | Standard deviation of sin, same unit; an empty cell counts as 0. | as for `INCLINED_ROTATION` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `INCLINED_ROTATION`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `INCLINED_ROTATION`.
- **Example:** Enter `=FRAME.INCLINED_ROTATION_U` with the same inputs as `INCLINED_ROTATION` and one standard deviation cell for each input.

### `LOCAL_LOAD_U`

**In plain words:** The same as `LOCAL_LOAD`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.LOCAL_LOAD_U(qx, qy, s0, s1, t0, t1, sd_qx, sd_qy, sd_s0, sd_s1, sd_t0, sd_t1)`. Give the inputs of `LOCAL_LOAD` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qx` | number in a cell | as for `LOCAL_LOAD` | Value of qx, as in LOCAL_LOAD. | as for `LOCAL_LOAD` |
  | `qy` | number in a cell | as for `LOCAL_LOAD` | Value of qy, as in LOCAL_LOAD. | as for `LOCAL_LOAD` |
  | `s0` | number in a cell | as for `LOCAL_LOAD` | Value of s0, as in LOCAL_LOAD. | as for `LOCAL_LOAD` |
  | `s1` | number in a cell | as for `LOCAL_LOAD` | Value of s1, as in LOCAL_LOAD. | as for `LOCAL_LOAD` |
  | `t0` | number in a cell | as for `LOCAL_LOAD` | Value of t0, as in LOCAL_LOAD. | as for `LOCAL_LOAD` |
  | `t1` | number in a cell | as for `LOCAL_LOAD` | Value of t1, as in LOCAL_LOAD. | as for `LOCAL_LOAD` |
  | `sd_qx` | number in a cell | as for `LOCAL_LOAD` | Standard deviation of qx, same unit; an empty cell counts as 0. | as for `LOCAL_LOAD` |
  | `sd_qy` | number in a cell | as for `LOCAL_LOAD` | Standard deviation of qy, same unit; an empty cell counts as 0. | as for `LOCAL_LOAD` |
  | `sd_s0` | number in a cell | as for `LOCAL_LOAD` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `LOCAL_LOAD` |
  | `sd_s1` | number in a cell | as for `LOCAL_LOAD` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `LOCAL_LOAD` |
  | `sd_t0` | number in a cell | as for `LOCAL_LOAD` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `LOCAL_LOAD` |
  | `sd_t1` | number in a cell | as for `LOCAL_LOAD` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `LOCAL_LOAD` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `LOCAL_LOAD`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `LOCAL_LOAD`.
- **Example:** Enter `=FRAME.LOCAL_LOAD_U` with the same inputs as `LOCAL_LOAD` and one standard deviation cell for each input.

### `PROJECTED_LOAD_U`

**In plain words:** The same as `PROJECTED_LOAD`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.PROJECTED_LOAD_U(qy, s0, s1, t0, t1, sd_qy, sd_s0, sd_s1, sd_t0, sd_t1)`. Give the inputs of `PROJECTED_LOAD` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `qy` | number in a cell | as for `PROJECTED_LOAD` | Value of qy, as in PROJECTED_LOAD. | as for `PROJECTED_LOAD` |
  | `s0` | number in a cell | as for `PROJECTED_LOAD` | Value of s0, as in PROJECTED_LOAD. | as for `PROJECTED_LOAD` |
  | `s1` | number in a cell | as for `PROJECTED_LOAD` | Value of s1, as in PROJECTED_LOAD. | as for `PROJECTED_LOAD` |
  | `t0` | number in a cell | as for `PROJECTED_LOAD` | Value of t0, as in PROJECTED_LOAD. | as for `PROJECTED_LOAD` |
  | `t1` | number in a cell | as for `PROJECTED_LOAD` | Value of t1, as in PROJECTED_LOAD. | as for `PROJECTED_LOAD` |
  | `sd_qy` | number in a cell | as for `PROJECTED_LOAD` | Standard deviation of qy, same unit; an empty cell counts as 0. | as for `PROJECTED_LOAD` |
  | `sd_s0` | number in a cell | as for `PROJECTED_LOAD` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `PROJECTED_LOAD` |
  | `sd_s1` | number in a cell | as for `PROJECTED_LOAD` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `PROJECTED_LOAD` |
  | `sd_t0` | number in a cell | as for `PROJECTED_LOAD` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `PROJECTED_LOAD` |
  | `sd_t1` | number in a cell | as for `PROJECTED_LOAD` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `PROJECTED_LOAD` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `PROJECTED_LOAD`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `PROJECTED_LOAD`.
- **Example:** Enter `=FRAME.PROJECTED_LOAD_U` with the same inputs as `PROJECTED_LOAD` and one standard deviation cell for each input.

### `RELEASED_FIXED_END_U`

**In plain words:** The same as `RELEASED_FIXED_END`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.RELEASED_FIXED_END_U(l, f0, f1, f2, f3, f4, f5, release, sd_l, sd_f0, sd_f1, sd_f2, sd_f3, sd_f4, sd_f5)`. Give the inputs of `RELEASED_FIXED_END` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | number in a cell | as for `RELEASED_FIXED_END` | Value of l, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `f0` | number in a cell | as for `RELEASED_FIXED_END` | Value of f0, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `f1` | number in a cell | as for `RELEASED_FIXED_END` | Value of f1, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `f2` | number in a cell | as for `RELEASED_FIXED_END` | Value of f2, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `f3` | number in a cell | as for `RELEASED_FIXED_END` | Value of f3, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `f4` | number in a cell | as for `RELEASED_FIXED_END` | Value of f4, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `f5` | number in a cell | as for `RELEASED_FIXED_END` | Value of f5, as in RELEASED_FIXED_END. | as for `RELEASED_FIXED_END` |
  | `release` | number in a cell | as for `RELEASED_FIXED_END` | Release code as in the plain function; it has no standard deviation. | as for `RELEASED_FIXED_END` |
  | `sd_l` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |
  | `sd_f0` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of f0, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |
  | `sd_f1` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of f1, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |
  | `sd_f2` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of f2, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |
  | `sd_f3` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of f3, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |
  | `sd_f4` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of f4, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |
  | `sd_f5` | number in a cell | as for `RELEASED_FIXED_END` | Standard deviation of f5, same unit; an empty cell counts as 0. | as for `RELEASED_FIXED_END` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `RELEASED_FIXED_END`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `RELEASED_FIXED_END`.
- **Example:** Enter `=FRAME.RELEASED_FIXED_END_U` with the same inputs as `RELEASED_FIXED_END` and one standard deviation cell for each input.

### `RELEASED_LOCAL_STIFFNESS_U`

**In plain words:** The same as `RELEASED_LOCAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.RELEASED_LOCAL_STIFFNESS_U(e, a, i, l, release, sd_e, sd_a, sd_i, sd_l)`. Give the inputs of `RELEASED_LOCAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Value of e, as in RELEASED_LOCAL_STIFFNESS. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `a` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Value of a, as in RELEASED_LOCAL_STIFFNESS. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `i` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Value of i, as in RELEASED_LOCAL_STIFFNESS. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `l` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Value of l, as in RELEASED_LOCAL_STIFFNESS. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `release` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Release code as in the plain function; it has no standard deviation. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `sd_i` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `RELEASED_LOCAL_STIFFNESS` |
  | `sd_l` | number in a cell | as for `RELEASED_LOCAL_STIFFNESS` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `RELEASED_LOCAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `RELEASED_LOCAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `RELEASED_LOCAL_STIFFNESS`.
- **Example:** Enter `=FRAME.RELEASED_LOCAL_STIFFNESS_U` with the same inputs as `RELEASED_LOCAL_STIFFNESS` and one standard deviation cell for each input.

### `SECTION_DEFLECTION_COUPLE_U`

**In plain words:** The same as `SECTION_DEFLECTION_COUPLE`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_DEFLECTION_COUPLE_U(d0, d1, d2, d3, d4, d5, e, i, m, a, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_m, sd_a, sd_l, sd_x)`. Give the inputs of `SECTION_DEFLECTION_COUPLE` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d0` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of d0, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `d1` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of d1, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `d2` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of d2, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `d3` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of d3, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `d4` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of d4, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `d5` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of d5, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `e` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of e, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `i` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of i, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `m` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of m, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `a` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of a, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `l` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of l, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `x` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Value of x, as in SECTION_DEFLECTION_COUPLE. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_d0` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of d0, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_d1` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of d1, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_d2` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of d2, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_d3` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of d3, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_d4` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of d4, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_d5` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of d5, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_e` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_i` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_m` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of m, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_a` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_l` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |
  | `sd_x` | number in a cell | as for `SECTION_DEFLECTION_COUPLE` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_COUPLE` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_DEFLECTION_COUPLE`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_DEFLECTION_COUPLE`.
- **Example:** Enter `=FRAME.SECTION_DEFLECTION_COUPLE_U` with the same inputs as `SECTION_DEFLECTION_COUPLE` and one standard deviation cell for each input.

### `SECTION_DEFLECTION_LINEAR_U`

**In plain words:** The same as `SECTION_DEFLECTION_LINEAR`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_DEFLECTION_LINEAR_U(d0, d1, d2, d3, d4, d5, e, i, w1, w2, a, b, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_w1, sd_w2, sd_a, sd_b, sd_l, sd_x)`. Give the inputs of `SECTION_DEFLECTION_LINEAR` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d0` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of d0, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `d1` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of d1, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `d2` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of d2, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `d3` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of d3, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `d4` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of d4, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `d5` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of d5, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `e` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of e, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `i` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of i, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `w1` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of w1, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `w2` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of w2, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `a` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of a, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `b` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of b, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `l` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of l, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `x` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Value of x, as in SECTION_DEFLECTION_LINEAR. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_d0` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of d0, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_d1` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of d1, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_d2` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of d2, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_d3` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of d3, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_d4` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of d4, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_d5` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of d5, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_e` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_i` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_w1` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of w1, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_w2` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of w2, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_a` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_b` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of b, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_l` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |
  | `sd_x` | number in a cell | as for `SECTION_DEFLECTION_LINEAR` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_LINEAR` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_DEFLECTION_LINEAR`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_DEFLECTION_LINEAR`.
- **Example:** Enter `=FRAME.SECTION_DEFLECTION_LINEAR_U` with the same inputs as `SECTION_DEFLECTION_LINEAR` and one standard deviation cell for each input.

### `SECTION_DEFLECTION_POINT_U`

**In plain words:** The same as `SECTION_DEFLECTION_POINT`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_DEFLECTION_POINT_U(d0, d1, d2, d3, d4, d5, e, i, p, a, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_p, sd_a, sd_l, sd_x)`. Give the inputs of `SECTION_DEFLECTION_POINT` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d0` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of d0, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `d1` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of d1, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `d2` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of d2, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `d3` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of d3, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `d4` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of d4, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `d5` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of d5, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `e` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of e, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `i` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of i, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `p` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of p, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `a` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of a, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `l` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of l, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `x` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Value of x, as in SECTION_DEFLECTION_POINT. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_d0` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of d0, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_d1` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of d1, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_d2` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of d2, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_d3` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of d3, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_d4` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of d4, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_d5` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of d5, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_e` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_i` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_p` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of p, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_a` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_l` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |
  | `sd_x` | number in a cell | as for `SECTION_DEFLECTION_POINT` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION_POINT` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_DEFLECTION_POINT`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_DEFLECTION_POINT`.
- **Example:** Enter `=FRAME.SECTION_DEFLECTION_POINT_U` with the same inputs as `SECTION_DEFLECTION_POINT` and one standard deviation cell for each input.

### `SECTION_DEFLECTION_U`

**In plain words:** The same as `SECTION_DEFLECTION`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_DEFLECTION_U(d0, d1, d2, d3, d4, d5, e, i, w, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_w, sd_l, sd_x)`. Give the inputs of `SECTION_DEFLECTION` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d0` | number in a cell | as for `SECTION_DEFLECTION` | Value of d0, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `d1` | number in a cell | as for `SECTION_DEFLECTION` | Value of d1, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `d2` | number in a cell | as for `SECTION_DEFLECTION` | Value of d2, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `d3` | number in a cell | as for `SECTION_DEFLECTION` | Value of d3, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `d4` | number in a cell | as for `SECTION_DEFLECTION` | Value of d4, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `d5` | number in a cell | as for `SECTION_DEFLECTION` | Value of d5, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `e` | number in a cell | as for `SECTION_DEFLECTION` | Value of e, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `i` | number in a cell | as for `SECTION_DEFLECTION` | Value of i, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `w` | number in a cell | as for `SECTION_DEFLECTION` | Value of w, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `l` | number in a cell | as for `SECTION_DEFLECTION` | Value of l, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `x` | number in a cell | as for `SECTION_DEFLECTION` | Value of x, as in SECTION_DEFLECTION. | as for `SECTION_DEFLECTION` |
  | `sd_d0` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of d0, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_d1` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of d1, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_d2` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of d2, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_d3` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of d3, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_d4` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of d4, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_d5` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of d5, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_e` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_i` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_w` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of w, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_l` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |
  | `sd_x` | number in a cell | as for `SECTION_DEFLECTION` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_DEFLECTION` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_DEFLECTION`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_DEFLECTION`.
- **Example:** Enter `=FRAME.SECTION_DEFLECTION_U` with the same inputs as `SECTION_DEFLECTION` and one standard deviation cell for each input.

### `SECTION_FORCES_COUPLE_U`

**In plain words:** The same as `SECTION_FORCES_COUPLE`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_FORCES_COUPLE_U(q0, q1, q2, q3, q4, q5, m, a, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_m, sd_a, sd_l, sd_x)`. Give the inputs of `SECTION_FORCES_COUPLE` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q0` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of q0, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `q1` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of q1, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `q2` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of q2, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `q3` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of q3, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `q4` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of q4, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `q5` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of q5, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `m` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of m, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `a` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of a, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `l` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of l, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `x` | number in a cell | as for `SECTION_FORCES_COUPLE` | Value of x, as in SECTION_FORCES_COUPLE. | as for `SECTION_FORCES_COUPLE` |
  | `sd_q0` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of q0, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_q1` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of q1, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_q2` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of q2, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_q3` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of q3, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_q4` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of q4, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_q5` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of q5, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_m` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of m, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_a` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_l` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |
  | `sd_x` | number in a cell | as for `SECTION_FORCES_COUPLE` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_COUPLE` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_FORCES_COUPLE`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_FORCES_COUPLE`.
- **Example:** Enter `=FRAME.SECTION_FORCES_COUPLE_U` with the same inputs as `SECTION_FORCES_COUPLE` and one standard deviation cell for each input.

### `SECTION_FORCES_LINEAR_U`

**In plain words:** The same as `SECTION_FORCES_LINEAR`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_FORCES_LINEAR_U(q0, q1, q2, q3, q4, q5, w1, w2, a, b, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_w1, sd_w2, sd_a, sd_b, sd_l, sd_x)`. Give the inputs of `SECTION_FORCES_LINEAR` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q0` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of q0, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `q1` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of q1, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `q2` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of q2, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `q3` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of q3, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `q4` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of q4, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `q5` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of q5, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `w1` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of w1, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `w2` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of w2, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `a` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of a, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `b` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of b, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `l` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of l, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `x` | number in a cell | as for `SECTION_FORCES_LINEAR` | Value of x, as in SECTION_FORCES_LINEAR. | as for `SECTION_FORCES_LINEAR` |
  | `sd_q0` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of q0, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_q1` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of q1, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_q2` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of q2, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_q3` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of q3, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_q4` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of q4, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_q5` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of q5, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_w1` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of w1, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_w2` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of w2, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_a` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_b` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of b, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_l` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |
  | `sd_x` | number in a cell | as for `SECTION_FORCES_LINEAR` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_LINEAR` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_FORCES_LINEAR`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_FORCES_LINEAR`.
- **Example:** Enter `=FRAME.SECTION_FORCES_LINEAR_U` with the same inputs as `SECTION_FORCES_LINEAR` and one standard deviation cell for each input.

### `SECTION_FORCES_POINT_U`

**In plain words:** The same as `SECTION_FORCES_POINT`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_FORCES_POINT_U(q0, q1, q2, q3, q4, q5, p, a, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_p, sd_a, sd_l, sd_x)`. Give the inputs of `SECTION_FORCES_POINT` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q0` | number in a cell | as for `SECTION_FORCES_POINT` | Value of q0, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `q1` | number in a cell | as for `SECTION_FORCES_POINT` | Value of q1, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `q2` | number in a cell | as for `SECTION_FORCES_POINT` | Value of q2, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `q3` | number in a cell | as for `SECTION_FORCES_POINT` | Value of q3, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `q4` | number in a cell | as for `SECTION_FORCES_POINT` | Value of q4, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `q5` | number in a cell | as for `SECTION_FORCES_POINT` | Value of q5, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `p` | number in a cell | as for `SECTION_FORCES_POINT` | Value of p, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `a` | number in a cell | as for `SECTION_FORCES_POINT` | Value of a, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `l` | number in a cell | as for `SECTION_FORCES_POINT` | Value of l, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `x` | number in a cell | as for `SECTION_FORCES_POINT` | Value of x, as in SECTION_FORCES_POINT. | as for `SECTION_FORCES_POINT` |
  | `sd_q0` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of q0, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_q1` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of q1, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_q2` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of q2, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_q3` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of q3, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_q4` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of q4, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_q5` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of q5, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_p` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of p, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_a` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_l` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |
  | `sd_x` | number in a cell | as for `SECTION_FORCES_POINT` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_FORCES_POINT` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_FORCES_POINT`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_FORCES_POINT`.
- **Example:** Enter `=FRAME.SECTION_FORCES_POINT_U` with the same inputs as `SECTION_FORCES_POINT` and one standard deviation cell for each input.

### `SECTION_FORCES_U`

**In plain words:** The same as `SECTION_FORCES`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SECTION_FORCES_U(q0, q1, q2, q3, q4, q5, w, n, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_w, sd_n, sd_l, sd_x)`. Give the inputs of `SECTION_FORCES` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q0` | number in a cell | as for `SECTION_FORCES` | Value of q0, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `q1` | number in a cell | as for `SECTION_FORCES` | Value of q1, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `q2` | number in a cell | as for `SECTION_FORCES` | Value of q2, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `q3` | number in a cell | as for `SECTION_FORCES` | Value of q3, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `q4` | number in a cell | as for `SECTION_FORCES` | Value of q4, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `q5` | number in a cell | as for `SECTION_FORCES` | Value of q5, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `w` | number in a cell | as for `SECTION_FORCES` | Value of w, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `n` | number in a cell | as for `SECTION_FORCES` | Value of n, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `l` | number in a cell | as for `SECTION_FORCES` | Value of l, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `x` | number in a cell | as for `SECTION_FORCES` | Value of x, as in SECTION_FORCES. | as for `SECTION_FORCES` |
  | `sd_q0` | number in a cell | as for `SECTION_FORCES` | Standard deviation of q0, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_q1` | number in a cell | as for `SECTION_FORCES` | Standard deviation of q1, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_q2` | number in a cell | as for `SECTION_FORCES` | Standard deviation of q2, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_q3` | number in a cell | as for `SECTION_FORCES` | Standard deviation of q3, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_q4` | number in a cell | as for `SECTION_FORCES` | Standard deviation of q4, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_q5` | number in a cell | as for `SECTION_FORCES` | Standard deviation of q5, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_w` | number in a cell | as for `SECTION_FORCES` | Standard deviation of w, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_n` | number in a cell | as for `SECTION_FORCES` | Standard deviation of n, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_l` | number in a cell | as for `SECTION_FORCES` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |
  | `sd_x` | number in a cell | as for `SECTION_FORCES` | Standard deviation of x, same unit; an empty cell counts as 0. | as for `SECTION_FORCES` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SECTION_FORCES`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SECTION_FORCES`.
- **Example:** Enter `=FRAME.SECTION_FORCES_U` with the same inputs as `SECTION_FORCES` and one standard deviation cell for each input.

### `SPRING_FIXED_END_U`

**In plain words:** The same as `SPRING_FIXED_END`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SPRING_FIXED_END_U(e, i, l, k1, k2, f0, f1, f2, f3, f4, f5, sd_e, sd_i, sd_l, sd_k1, sd_k2, sd_f0, sd_f1, sd_f2, sd_f3, sd_f4, sd_f5)`. Give the inputs of `SPRING_FIXED_END` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `SPRING_FIXED_END` | Value of e, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `i` | number in a cell | as for `SPRING_FIXED_END` | Value of i, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `l` | number in a cell | as for `SPRING_FIXED_END` | Value of l, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `k1` | number in a cell | as for `SPRING_FIXED_END` | Value of k1, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `k2` | number in a cell | as for `SPRING_FIXED_END` | Value of k2, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `f0` | number in a cell | as for `SPRING_FIXED_END` | Value of f0, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `f1` | number in a cell | as for `SPRING_FIXED_END` | Value of f1, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `f2` | number in a cell | as for `SPRING_FIXED_END` | Value of f2, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `f3` | number in a cell | as for `SPRING_FIXED_END` | Value of f3, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `f4` | number in a cell | as for `SPRING_FIXED_END` | Value of f4, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `f5` | number in a cell | as for `SPRING_FIXED_END` | Value of f5, as in SPRING_FIXED_END. | as for `SPRING_FIXED_END` |
  | `sd_e` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_i` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_l` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_k1` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of k1, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_k2` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of k2, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_f0` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of f0, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_f1` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of f1, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_f2` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of f2, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_f3` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of f3, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_f4` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of f4, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |
  | `sd_f5` | number in a cell | as for `SPRING_FIXED_END` | Standard deviation of f5, same unit; an empty cell counts as 0. | as for `SPRING_FIXED_END` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SPRING_FIXED_END`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SPRING_FIXED_END`.
- **Example:** Enter `=FRAME.SPRING_FIXED_END_U` with the same inputs as `SPRING_FIXED_END` and one standard deviation cell for each input.

### `SPRING_LOCAL_STIFFNESS_U`

**In plain words:** The same as `SPRING_LOCAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.SPRING_LOCAL_STIFFNESS_U(e, a, i, l, k1, k2, sd_e, sd_a, sd_i, sd_l, sd_k1, sd_k2)`. Give the inputs of `SPRING_LOCAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Value of e, as in SPRING_LOCAL_STIFFNESS. | as for `SPRING_LOCAL_STIFFNESS` |
  | `a` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Value of a, as in SPRING_LOCAL_STIFFNESS. | as for `SPRING_LOCAL_STIFFNESS` |
  | `i` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Value of i, as in SPRING_LOCAL_STIFFNESS. | as for `SPRING_LOCAL_STIFFNESS` |
  | `l` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Value of l, as in SPRING_LOCAL_STIFFNESS. | as for `SPRING_LOCAL_STIFFNESS` |
  | `k1` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Value of k1, as in SPRING_LOCAL_STIFFNESS. | as for `SPRING_LOCAL_STIFFNESS` |
  | `k2` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Value of k2, as in SPRING_LOCAL_STIFFNESS. | as for `SPRING_LOCAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `SPRING_LOCAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `SPRING_LOCAL_STIFFNESS` |
  | `sd_i` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `SPRING_LOCAL_STIFFNESS` |
  | `sd_l` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `SPRING_LOCAL_STIFFNESS` |
  | `sd_k1` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Standard deviation of k1, same unit; an empty cell counts as 0. | as for `SPRING_LOCAL_STIFFNESS` |
  | `sd_k2` | number in a cell | as for `SPRING_LOCAL_STIFFNESS` | Standard deviation of k2, same unit; an empty cell counts as 0. | as for `SPRING_LOCAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `SPRING_LOCAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `SPRING_LOCAL_STIFFNESS`.
- **Example:** Enter `=FRAME.SPRING_LOCAL_STIFFNESS_U` with the same inputs as `SPRING_LOCAL_STIFFNESS` and one standard deviation cell for each input.

### `TIMOSHENKO_GLOBAL_STIFFNESS_U`

**In plain words:** The same as `TIMOSHENKO_GLOBAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.TIMOSHENKO_GLOBAL_STIFFNESS_U(e, g, a, a_shear, i, s0, s1, t0, t1, sd_e, sd_g, sd_a, sd_a_shear, sd_i, sd_s0, sd_s1, sd_t0, sd_t1)`. Give the inputs of `TIMOSHENKO_GLOBAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of e, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `g` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of g, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `a` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of a, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `a_shear` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of a_shear, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `i` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of i, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `s0` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of s0, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `s1` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of s1, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `t0` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of t0, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `t1` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Value of t1, as in TIMOSHENKO_GLOBAL_STIFFNESS. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_g` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of g, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_a_shear` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of a_shear, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_i` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_s0` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_s1` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_t0` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |
  | `sd_t1` | number in a cell | as for `TIMOSHENKO_GLOBAL_STIFFNESS` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_GLOBAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `TIMOSHENKO_GLOBAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `TIMOSHENKO_GLOBAL_STIFFNESS`.
- **Example:** Enter `=FRAME.TIMOSHENKO_GLOBAL_STIFFNESS_U` with the same inputs as `TIMOSHENKO_GLOBAL_STIFFNESS` and one standard deviation cell for each input.

### `TIMOSHENKO_LOCAL_STIFFNESS_U`

**In plain words:** The same as `TIMOSHENKO_LOCAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.TIMOSHENKO_LOCAL_STIFFNESS_U(e, g, a, a_shear, i, l, sd_e, sd_g, sd_a, sd_a_shear, sd_i, sd_l)`. Give the inputs of `TIMOSHENKO_LOCAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Value of e, as in TIMOSHENKO_LOCAL_STIFFNESS. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `g` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Value of g, as in TIMOSHENKO_LOCAL_STIFFNESS. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `a` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Value of a, as in TIMOSHENKO_LOCAL_STIFFNESS. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `a_shear` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Value of a_shear, as in TIMOSHENKO_LOCAL_STIFFNESS. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `i` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Value of i, as in TIMOSHENKO_LOCAL_STIFFNESS. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `l` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Value of l, as in TIMOSHENKO_LOCAL_STIFFNESS. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `sd_g` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Standard deviation of g, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `sd_a_shear` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Standard deviation of a_shear, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `sd_i` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Standard deviation of i, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |
  | `sd_l` | number in a cell | as for `TIMOSHENKO_LOCAL_STIFFNESS` | Standard deviation of l, same unit; an empty cell counts as 0. | as for `TIMOSHENKO_LOCAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `TIMOSHENKO_LOCAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `TIMOSHENKO_LOCAL_STIFFNESS`.
- **Example:** Enter `=FRAME.TIMOSHENKO_LOCAL_STIFFNESS_U` with the same inputs as `TIMOSHENKO_LOCAL_STIFFNESS` and one standard deviation cell for each input.

### `TRUSS_GLOBAL_STIFFNESS_U`

**In plain words:** The same as `TRUSS_GLOBAL_STIFFNESS`, with a standard deviation for each input. It gives value, std_dev and note for each output.

- **Call:** `=FRAME.TRUSS_GLOBAL_STIFFNESS_U(e, a, s0, s1, t0, t1, sd_e, sd_a, sd_s0, sd_s1, sd_t0, sd_t1)`. Give the inputs of `TRUSS_GLOBAL_STIFFNESS` in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Value of e, as in TRUSS_GLOBAL_STIFFNESS. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `a` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Value of a, as in TRUSS_GLOBAL_STIFFNESS. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `s0` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Value of s0, as in TRUSS_GLOBAL_STIFFNESS. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `s1` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Value of s1, as in TRUSS_GLOBAL_STIFFNESS. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `t0` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Value of t0, as in TRUSS_GLOBAL_STIFFNESS. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `t1` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Value of t1, as in TRUSS_GLOBAL_STIFFNESS. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `sd_e` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Standard deviation of e, same unit; an empty cell counts as 0. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `sd_a` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Standard deviation of a, same unit; an empty cell counts as 0. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `sd_s0` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Standard deviation of s0, same unit; an empty cell counts as 0. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `sd_s1` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Standard deviation of s1, same unit; an empty cell counts as 0. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `sd_t0` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Standard deviation of t0, same unit; an empty cell counts as 0. | as for `TRUSS_GLOBAL_STIFFNESS` |
  | `sd_t1` | number in a cell | as for `TRUSS_GLOBAL_STIFFNESS` | Standard deviation of t1, same unit; an empty cell counts as 0. | as for `TRUSS_GLOBAL_STIFFNESS` |

- **Result:** A row for each output: value, std_dev, note. The value has the same bits as the result of `TRUSS_GLOBAL_STIFFNESS`. The note cell is empty, or holds the near_limit warning as text. An output that is not available has #N/A in the first two cells and the reason in the note cell.
- **Errors:** A std_dev that is negative, infinite or not a number gives `#NUM!` with a reason that names std_dev. Other errors are the same as for `TRUSS_GLOBAL_STIFFNESS`.
- **Example:** Enter `=FRAME.TRUSS_GLOBAL_STIFFNESS_U` with the same inputs as `TRUSS_GLOBAL_STIFFNESS` and one standard deviation cell for each input.

## Errors

| Condition | Cell | Hover message |
| --- | --- | --- |
| Invalid input (`InvalidInput`) | `#NUM!` | Input field and reason, such as `l: must be finite and greater than 0`. |
| Non-finite result (`NoValue`) | `#NUM!` | Core field and reason. |
| Mechanism or failed positive pivot (`Unstable`) | `#VALUE!` | Field and reason may be empty; the singular-system example has no additional detail. |
| Wrapper bad call or another `FrameError` kind | `#VALUE!` | Input field and reason. |

Hover over the error indicator to see
the input name and the reason. No current kind maps to the adapter's `#N/A`.
Unexpected JavaScript exceptions propagate. Excel can also report host errors such as blocked spills.

## Number types

- Every argument is a number in double precision (`f64`). The add-in has no single-precision form.
- Counts, indices, flags and release codes are whole numbers that you type as numbers.
- A range of numbers is read row by row. Text and empty cells in a range are errors.
- Array results spill to cells below (columns) or to the right (rows). Keep the spill area empty.

## Accuracy

The add-in calls the same Rust core, through WebAssembly. The tests compare every result of every test record with the native Rust build, bit by bit. The largest difference is zero bits.

## Release notes

- **Unreleased:** Excel has two add-ins, the Office add-in and the XLL. Each has a page that shows how to build it from a checkout. Neither is in a package registry.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-frame/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

## Technical notes

### How it works

The shared runtime page `excel/src/functions.html` loads Office.js and compiled `register.js`.
After `Office.onReady`, registration loads local wasm bytes, sets the engine and error factory,
and associates every uppercase ID. JSDoc in `excel/src/functions.ts` generates
`excel/generated/functions.json`; the manifest sets namespace `FRAME` and resource URLs.

Adapters reshape ranges for the `f64` wrapper; Rust performs calculations through the C library
and WebAssembly module. The wrapper computes no mechanics formulas. See the WebAssembly page
for the ABI and independent Rust validation. Node replay checks agreement with native bits.

### Lint and tests

Install host tools outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Add that prefix's `node_modules/.bin` to `PATH` for standalone commands. The gate adds it;
`RICEMATH_JS_TOOLS` selects another prefix. The private package has no runtime dependency.
Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps:

1. Compare metadata with JSDoc: `node excel/tools/addin.mjs functions-json --check`.
2. Run strict TypeScript checks, including test types when `@types/node` is available.
3. Check lint exception syntax, typescript-eslint on `excel/src` and `excel/tests`, and Prettier on `excel/`.
4. Check manifest XML, namespace, version and resource paths locally.
5. Run every `excel/tests/*.test.ts` under Node over the built wasm module.
6. Build the add-in into `target/excel/dist`.

Tests use `node:test`, without Excel: dispatch, errors, native bits, fixture replay, metadata,
manifest failures, registration, build artifacts, and the example's output and source.
Preceding wasm steps build the module and native replay records. Missing optional tools or
the wasm target print `SKIPPED:`. The gate never installs packages and ends with `GATE GREEN`.
TypeScript must be erasable and Prettier clean. Lint exceptions use only
`// eslint-disable-next-line <rule> -- <reason>` with a named rule and explanation.

Run the documentation tests after building wasm:

```sh
RICEMATH_FRAME_WASM="$PWD/target/wasm/ricemath_frame_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The test `excel/tests/page.test.ts` runs each `excel` block of the function sections through the adapters and compares the result with the `text` block that follows it.

### Quick start source

`excel/examples/example.ts` takes the wasm path as its first argument. Run it with Node 22 and `--experimental-strip-types`. Results have 12 significant digits. Semicolons separate spill rows and commas separate columns.

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel
