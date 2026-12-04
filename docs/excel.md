# Excel Office.js add-in

The private package `excel/` provides worksheet functions in namespace `FRAME`, backed by
`wasm/js/frame.js` and the Rust WebAssembly module. It computes mechanics results only;
it does not check whether a member or connection is adequate.

## Status

All five Office.js parts are present: function dispatch, worksheet adapters, fixture replay,
metadata and runtime build, and this document with its checked example. Nothing is published:
there is no npm package or AppSource listing. The separate native XLL chain follows the
Office.js chain; its C interface is independent of this add-in.

## Functions

Every call uses double precision (`f64`); there is no worksheet `f32` variant. Use one
consistent unit system. In the table, force and length can be kN and m; temperature is a
consistent temperature difference unit. Thus modulus is force/length², area is length²,
inertia is length⁴, moment is force times length, and rotations are radians. Some stiffness
arguments below spell these units as kN and m. All numeric inputs must be
finite; load magnitudes may be positive, zero or negative unless a range says otherwise.

Arguments are listed in worksheet order. Excel ranges and array constants are flattened
row by row. An endpoint contains exactly two values. End-force vectors contain six values
`[N1,V1,M1,N2,V2,M2]`; end-displacement vectors contain six values
`[u1,v1,theta1,u2,v2,theta2]`. Global X points right, Y points up; positive rotation and
moment are counterclockwise. Local x points from start to end; local y is x turned +90°.

| Excel name | Arguments, units and ranges | Rust function | Result |
| --- | --- | --- | --- |
| `FRAME.BAR_FORCES` | `truss`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`out`: Output range, one force per bar (force). | `bar_forces` | Bar forces as a column (force). |
| `FRAME.BAR_FORCES_IMPOSED` | `truss`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`strain`: One finite initial strain per bar (unitless), elongation positive.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`out`: Output range, one force per bar (force). | `bar_forces_imposed` | Bar forces as a column (force). |
| `FRAME.CHECK_SLICES` | `n`: Unitless degree-of-freedom count, safe nonnegative integer.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians).<br>`react`: Reaction range, n values (force, force times length). | `check_slices` | TRUE when buffer lengths match (unitless). |
| `FRAME.FEF_AXIAL_POINT` | `p`: Point force (force), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive. | `fef_axial_point` | Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). |
| `FRAME.FEF_AXIAL_UNIFORM` | `n`: Axial distributed load (force/length), finite.<br>`l`: Member length (length), finite and positive. | `fef_axial_uniform` | Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). |
| `FRAME.FEF_COUPLE` | `m`: Couple (force times length), finite.<br>`a`: Distance (length), finite in [0,l].<br>`l`: Length (length units), finite and positive. | `fef_couple` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.FEF_LINEAR` | `w1`: Load at a (force/length), finite.<br>`w2`: Load at b (force/length), finite.<br>`a`: Load start (length), finite and nonnegative, a < b.<br>`b`: Load end (length), finite with a < b <= l.<br>`l`: Member length (length), finite and positive. | `fef_linear` | Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). |
| `FRAME.FEF_PARTIAL_UNIFORM` | `w`: Local transverse load (force/length), finite.<br>`a`: Start distance (length), finite in [0,l].<br>`b`: End distance (length), finite in (a,l].<br>`l`: Length (length units), finite and positive. | `fef_partial_uniform` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.FEF_POINT` | `p`: Local transverse force (force), finite.<br>`a`: Distance (length), finite in [0,l].<br>`l`: Length (length units), finite and positive. | `fef_point` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.FEF_THERMAL` | `e`: Elastic modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`alpha`: Thermal expansion coefficient (inverse temperature), finite.<br>`dt`: Uniform temperature change (temperature), finite.<br>`dt_grad`: Top minus bottom temperature change (temperature), finite.<br>`depth`: Section depth (length), finite and positive. | `fef_thermal` | Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). |
| `FRAME.FEF_UNIFORM` | `w`: Local transverse load (force/length), finite.<br>`l`: Length (length units), finite and positive. | `fef_uniform` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | `n`: Axial force (force), finite, positive in tension.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `frame_global_geometric_stiffness` | Entries as a column (force/length, force, force times length), consistent units. |
| `FRAME.FRAME_GLOBAL_STIFFNESS` | `e`: Elastic modulus (kN/m²), finite and positive.<br>`a`: Area (m²), finite and positive.<br>`i`: Second moment of area (m⁴), finite and positive.<br>`start`: Start coordinates [x, y] (m), finite, read row by row.<br>`end`: End coordinates [x, y] (m), finite and distinct from start, read row by row. | `frame_global_stiffness` | Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units. |
| `FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS` | `n`: Axial force (force units), finite, positive in tension.<br>`l`: Length (length units), finite and positive. | `frame_local_geometric_stiffness` | Row-major stiffness entries as a column (force/length, force, force times length). |
| `FRAME.FRAME_LOCAL_STIFFNESS` | `e`: Elastic modulus (kN/m²), finite and positive.<br>`a`: Area (m²), finite and positive.<br>`i`: Second moment of area (m⁴), finite and positive.<br>`l`: Length (m), finite and positive. | `frame_local_stiffness` | Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units. |
| `FRAME.FRAME_SOLVE` | `frame`: Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians).<br>`react`: Reaction range, n values (force, force times length). | `frame_solve` | One row: disp (length, radians), then react (force, force times length). |
| `FRAME.FRAME_SOLVE_P_DELTA` | `frame`: Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags.<br>`max_iter`: Solve limit (unitless), integer from 1 to 4294967295.<br>`tol`: Relative displacement tolerance (unitless), finite and positive.<br>`axial`: One finite initial value per member (force); iteration starts from zero.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `frame_solve_p_delta` | One row: disp (length, radians for frames), react (force, force times length for frames), axial (force), iterations (unitless integer). |
| `FRAME.FRAME_SOLVE_PRESCRIBED` | `frame`: Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags.<br>`prescribed`: Finite displacement per dof (length, radians for frames), nonzero only at fixed components.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `frame_solve_prescribed` | One row: disp (length, radians for frames), react (force, force times length for frames). |
| `FRAME.FRAME_SOLVE_WITH_AXIAL` | `frame`: Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.<br>`axial`: One finite tension-positive axial force per member (force).<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians).<br>`react`: Reaction range, n values (force, force times length). | `frame_solve_with_axial` | One row: disp (length, radians), then react (force, force times length). |
| `FRAME.LDLT_SOLVE` | `a`: Row-major matrix range, at least n² values; lower triangle read; units consistent with Ax=b.<br>`b`: Right-hand side range, n values; units consistent with Ax=b. | `ldlt_solve` | Solution x as a column, units consistent with Ax=b. |
| `FRAME.LOCAL_LOAD` | `qx`: Global X load (force/member length), finite.<br>`qy`: Global Y load (force/member length), finite.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `local_load` | Column [wx, wy] (force/member length). |
| `FRAME.MEMBER_END_FORCES` | `frame`: Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.<br>`disp`: Displacement range, n values (length, radians).<br>`out`: Output range, six values per member (force, force times length). | `member_end_forces` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.PROJECTED_LOAD` | `qy`: Vertical load (force/horizontal length), finite.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `projected_load` | Column [wx, wy] (force/member length). |
| `FRAME.RELEASED_FIXED_END` | `l`: Length (length units), finite and positive.<br>`fef`: Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`release`: Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both. | `released_fixed_end` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.RELEASED_LOCAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive.<br>`release`: Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both. | `released_local_stiffness` | Entries as a column (force/length, force, force times length), consistent units. |
| `FRAME.SECTION_DEFLECTION` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`w`: Transverse load (force/length), finite.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_deflection` | One row [u,v] in local axes (length). |
| `FRAME.SECTION_DEFLECTION_COUPLE` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`m`: Counterclockwise couple (force times length), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_deflection_couple` | One row [u,v] in local axes (length). |
| `FRAME.SECTION_DEFLECTION_LINEAR` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`load`: Range [w1,w2,a,b]: finite loads (force/length), distances (length), 0 <= a < b <= l.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_deflection_linear` | One row [u,v] in local axes (length). |
| `FRAME.SECTION_DEFLECTION_POINT` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`p`: Point force (force), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_deflection_point` | One row [u,v] in local axes (length). |
| `FRAME.SECTION_FORCES` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`w`: Transverse load (force/length), finite.<br>`n`: Axial distributed load (force/length), finite.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_forces` | One row [N,V,M] (force, force, force times length), N positive in tension. |
| `FRAME.SECTION_FORCES_COUPLE` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`m`: Counterclockwise couple (force times length), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_forces_couple` | One row [N,V,M] (force, force, force times length), N positive in tension. |
| `FRAME.SECTION_FORCES_LINEAR` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`w1`: Load at a (force/length), finite.<br>`w2`: Load at b (force/length), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`b`: Load end (length), finite with a < b <= l.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_forces_linear` | One row [N,V,M] (force, force, force times length), N positive in tension. |
| `FRAME.SECTION_FORCES_POINT` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`p`: Point force (force), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `section_forces_point` | One row [N,V,M] (force, force, force times length), N positive in tension. |
| `FRAME.SPRING_FIXED_END` | `e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive.<br>`k1`: Start rotational stiffness (force times length), finite and nonnegative.<br>`k2`: End rotational stiffness (force times length), finite and nonnegative.<br>`fef`: Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length). | `spring_fixed_end` | Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. |
| `FRAME.SPRING_LOCAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive.<br>`k1`: Start rotational stiffness (force times length), finite and nonnegative.<br>`k2`: End rotational stiffness (force times length), finite and nonnegative. | `spring_local_stiffness` | Entries as a column (force/length, force, force times length), consistent units. |
| `FRAME.TIMOSHENKO_GLOBAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`g`: Shear modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`a_shear`: Shear area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `timoshenko_global_stiffness` | Entries as a column (force/length, force, force times length), consistent units. |
| `FRAME.TIMOSHENKO_LOCAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`g`: Shear modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`a_shear`: Shear area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive. | `timoshenko_local_stiffness` | Entries as a column (force/length, force, force times length), consistent units. |
| `FRAME.TRUSS_GLOBAL_STIFFNESS` | `e`: Elastic modulus (kN/m²), finite and positive.<br>`a`: Area (m²), finite and positive.<br>`start`: Start coordinates [x, y] (m), finite, read row by row.<br>`end`: End coordinates [x, y] (m), finite and distinct from start, read row by row. | `truss_global_stiffness` | Row-major stiffness entries as a column (kN/m), consistent units. |
| `FRAME.TRUSS_SOLVE` | `truss`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `truss_solve` | One row: disp (length, radians for frames), react (force, force times length for frames). |
| `FRAME.TRUSS_SOLVE_IMPOSED` | `truss`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`strain`: One finite initial strain per bar (unitless), elongation positive.<br>`prescribed`: Finite displacement per dof (length, radians for frames), nonzero only at fixed components.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `truss_solve_imposed` | One row: disp (length, radians for frames), react (force, force times length for frames). |
| `FRAME.WORK_LEN` | `n`: Unitless count, integer from 0 to 65535; result must fit 32 bits. | `work_len` | Workspace value count (unitless integer). |

The Rust functions are exported at the crate root; their implementation modules and input
rules are in `src/`. Stiffness matrices spill as a single column of row-major entries
(36 frame entries or 16 truss entries), rather than as square worksheet matrices. Fixed-end
forces and bar/member forces spill as columns. Section results spill as one row. Solvers
spill one row containing all displacements followed by all reactions; P-Delta appends axial
forces and the iteration count. Leave the spill area empty.

For a frame, `n = 3 * node_count`; for a truss, `n = 2 * node_count`. Node/member indices
are zero-based integers within the corresponding model count. Flags are 0 or 1; release is
0 Neither, 1 Start, 2 End or 3 Both. Members have distinct valid endpoints, positive modulus,
area and inertia. Springs are finite and nonnegative, and a component cannot be both fixed
and on a spring. Several supports on a node combine. Trusses have no rotational support or
load. Prescribed displacements are nonzero only at fixed components. Count-led model ranges
must contain exactly the flattened records described in the table, with no padding cells.
For example, enter a flattened model as one column if its record widths differ.

The `work`, `disp`, `react` and `out` arguments are worksheet ranges used to check buffer
lengths; calls return fresh arrays and do not write into those input cells. Supply at least
`n(n+1)` work values and exactly `n` displacement and reaction values. Member output has
six values per member; bar output has one per bar. P-Delta accepts one finite initial axial
value per member but starts its iteration from zero. The positive-definite solver reports
a mechanism when its positive-pivot test fails.

## Errors

| Condition | Cell | Hover message |
| --- | --- | --- |
| Invalid input (`InvalidInput`) | `#NUM!` | Input field and reason, such as `l: must be finite and greater than 0`. |
| Non-finite result (`NoValue`) | `#NUM!` | Core field and reason. |
| Mechanism or failed positive pivot (`Unstable`) | `#VALUE!` | Field and reason may be empty; the current singular-system example has no additional detail. |
| Wrapper bad call or another `FrameError` kind | `#VALUE!` | Input field and reason. |

The runtime uses `CustomFunctions.Error`; hover over the cell's error indicator to see the
message. The message is `${input}: ${reason}` from the wrapper's error detail. The runtime
also has a `#N/A` error-code adapter, but no current `FrameError` kind maps to it. Unexpected
JavaScript exceptions propagate rather than being converted by the mechanics adapter.
Excel itself can report host errors such as a blocked spill range.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and the compiled
`register.js`. After `Office.onReady`, registration fetches the local wasm bytes, calls
`load`, sets the engine and the Excel error factory, then associates every uppercase ID
with its TypeScript adapter. `excel/generated/functions.json` is generated from the JSDoc
in `excel/src/functions.ts`; the manifest supplies namespace `FRAME` and the runtime,
script and metadata URLs.

The TypeScript adapters reshape ranges and use the `f64` wrapper. The WebAssembly module
calls the Rust core through the C library; it contains the Rust calculations. The JavaScript
wrapper computes no mechanics formulas. See [the wasm document](wasm.md) for its ABI,
precision rules and independent Rust validation routes. The Node replay checks agreement
with native Rust bits; it is not an independent numerical oracle.

## Build and sideload

Owner steps (not run by the gate): use an Excel host supporting CustomFunctionsRuntime 1.1
and SharedRuntime 1.1, install the Rust `wasm32-unknown-unknown` target and the host JavaScript
tools below, then build from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-frame-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm target/wasm/
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted certificate,
keeping its directory layout. The page is
`https://localhost:3000/excel/src/functions.html`; the metadata is
`https://localhost:3000/excel/generated/functions.json`. The manifest URLs are placeholders
for owner sideloading, not deployed endpoints. The build copies the manifest, page,
metadata, compiled adapters, JavaScript wrapper and wasm module; it does not start a server.
If the wasm file is missing it reports a skipped module copy, so check the module exists
before sideloading.

In Excel, use Insert > Add-ins > Upload My Add-in and select
`target/excel/dist/excel/manifest.xml` on a host that offers that upload action. After the
runtime loads, enter `=FRAME.FEF_UNIFORM(10,4)` and leave six rows free for its result.
The owner checks HTTPS, certificate trust and the actual Excel host separately. The online
`office-addin-manifest validate target/excel/dist/excel/manifest.xml` command is also an
owner check, requiring the owner's validation tooling and network; it is not a gate step.

## Lint and tests

The owner can install host tools outside the repository with this prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Put that prefix's `node_modules/.bin` on `PATH` for standalone commands. The gate adds it
automatically; `RICEMATH_JS_TOOLS` can select a different host prefix. The private package
has no runtime dependency. The gate never runs `npm install`.

Run `nice -n 10 tools/gate.sh` from the repository root. The Excel steps are:

1. Compare `functions.json` with JSDoc (`node excel/tools/addin.mjs functions-json --check`).
2. Run strict TypeScript checks, including test types when `@types/node` is available.
3. Check the named-rule lint exception syntax, run typescript-eslint strict checks on
   `excel/src` and `excel/tests`, and check all of `excel/` with Prettier.
4. Check manifest XML, namespace, version and resource paths locally.
5. Run every `excel/tests/*.test.ts` with Node's test runner over the built wasm module.
6. Build the add-in into `target/excel/dist`.

Tests use `node:test`, with no Excel host. They check dispatch and error mapping, native
result bits and fixture replay, generated metadata and manifest failures, runtime
registration, build artifacts, and the output and source below. Missing optional tools or
the wasm target produce `SKIPPED:` messages. The preceding wasm gate steps build the module
and native replay records. A complete gate ends with `GATE GREEN`.

The only permitted lint exception form is
`// eslint-disable-next-line <rule> -- <reason>` (name the rule and explain the reason).
New TypeScript must be erasable and Prettier clean; no runtime package is needed for it.

To run just the documentation tests after building wasm:

```sh
RICEMATH_FRAME_WASM="$PWD/target/wasm/ricemath_frame_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

`excel/examples/example.ts` takes the wasm module path as its first argument. Run it with
Node 22's `--experimental-strip-types` option. These formulas use Excel's English argument
and array separators. Each result shows 12 significant digits; semicolons separate spill
rows and commas separate columns. This is a text rendering of spilled cells, not an Excel
array literal. The `#NUM!` example includes its hover message; the singular-system example shows
`#VALUE!` without extra detail.
All material and section values here are test numbers.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (rows separated by ;, columns by ,)
=FRAME.FEF_UNIFORM(10,4) | 0.00000000000; -20.0000000000; -13.3333333333; 0.00000000000; -20.0000000000; 13.3333333333
=FRAME.LOCAL_LOAD(0,-10,{0,0},{3,4}) | -8.00000000000; -6.00000000000
=FRAME.FEF_THERMAL(200,3,4,0.01,2,0,2) | 12.0000000000; 0.00000000000; 0.00000000000; -12.0000000000; 0.00000000000; 0.00000000000
=FRAME.SECTION_FORCES({0,-20,-13,0,-20,13},10,0,4,2) | 0.00000000000, 0.00000000000, -7.00000000000
=FRAME.LDLT_SOLVE({4,1;1,3},{1;2}) | 0.0909090909091; 0.636363636364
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
cell("=FRAME.LDLT_SOLVE({4,1;1,3},{1;2})", (): number[][] =>
  ldlt_solve(
    [
      [4, 1],
      [1, 3],
    ],
    [[1], [2]],
  ),
);
cell("=FRAME.FEF_UNIFORM(10,-4)", (): number[][] => fef_uniform(10, -4));
cell("=FRAME.LDLT_SOLVE({0},{1})", (): number[][] => ldlt_solve([[0]], [[1]]));
```
