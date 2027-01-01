# Excel XLL

## Install

The XLL supports **64-bit Excel for Windows only**. The add-in is unsigned. Build and sideload it locally.
It computes mechanics; an engineer checks the model, loads and results used for a structure.
It does not check member or connection adequacy.

### Build

From the repository root, with mingw-w64 (`x86_64-w64-mingw32-gcc`), Rust target
`x86_64-pc-windows-gnu`, cargo and python3 installed, build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-frame-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-frame-capi --lib --crate-type staticlib -- --print native-static-libs
```

The cross-build step links `excel-xll/src/xll.c` against that library and the printed
native libraries, producing **`target/xll/ricemath_frame.xll`**. The same flags link
`excel-xll/tests/harness.c` to `target/xll/harness.exe`. There is no signing step,
certificate placeholder or publishing command. Missing cross tools skip XLL steps;
a build with those steps skipped does not prove the Windows boundary works.

### Install and unblock

Do these steps by hand on your computer, in Windows, after you review the local build or download:

1. Copy `ricemath_frame.xll` to a trusted folder you control.
2. The add-in is never signed. For a downloaded file, right-click the copied XLL,
   choose **Properties**, tick **Unblock** if shown, then choose **Apply** and **OK**.
3. In Excel choose **File > Options > Add-ins**. Select **Excel Add-ins** in Manage,
   choose **Go**, then **Browse**, and select the unblocked XLL. Enable its checkbox.
4. Load only one FRAME add-in. Try `=FRAME.WORK_LEN(6)`, which returns 42.

Windows SmartScreen or Excel may warn about an unsigned add-in. Unblock removes the
download mark; it does not sign the file or establish its origin. Follow the local
administrator's policy if Excel still blocks it. This page does not change trust settings.

## Which route

Use the [Office.js add-in](excel.md) on web, Mac and Windows hosts where its required
runtimes exist. The XLL runs in Windows desktop Excel without a web server; its native
calls can be faster on large sheets, although this repository gives no timing guarantee.
Both expose the same names `FRAME.<ID>`: **load only one** to avoid name collisions.
The XLL spills all array results as one row, unlike some Office.js results.

## Functions

Every call uses double precision (f64) and consistent units. Here F is force, L is
length and Θ is temperature difference: e and g are F/L², area is L², inertia is L⁴,
moment is F·L and rotation is radians. kN and m are one possible choice.
Arguments below are in worksheet order; C output buffers and detail pointers are
supplied by the adapter. The C function column links names to [the C API](c-api.md).
Ranges flatten row by row and contain only numeric cells; endpoints have exactly two entries.
All array inputs and outputs have at most 16384 entries. Leave the output spill area clear.

Global X points right, Y up, and counterclockwise rotations and moments are positive.
Local x runs from start to end; local y is x turned +90°.
End forces are `[N1,V1,M1,N2,V2,M2]` (F, F, F·L, F, F, F·L), and end displacements
are `[u1,v1,theta1,u2,v2,theta2]` (L, L, rad, L, L, rad).
Indices are zero-based. Release enum numbers are **0 Neither, 1 Start, 2 End, 3 Both**;
fix flags are **0 free, 1 fixed**. Counts, indices and enum arguments must be integers.

| Excel name | Arguments with units | C function |
| --- | --- | --- |
| `FRAME.BAR_FORCES` | `model_input`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`output`: Output range, one force per bar (force). | `rm_frame_bar_forces` |
| `FRAME.BAR_FORCES_IMPOSED` | `model_input`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`strain`: One finite initial strain per bar (unitless), elongation positive.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`output`: Output range, one force per bar (force). | `rm_frame_bar_forces_imposed` |
| `FRAME.FRAME_CHECK` | `model_input`: Count-led frame range in the solver layout; returns 1 on success, `#NUM!` for invalid input. Does not check stability. | `rm_frame_frame_check` |
| `FRAME.TRUSS_CHECK` | `model_input`: Count-led truss range in the solver layout; returns 1 on success, `#NUM!` for invalid input. Does not check stability. | `rm_frame_truss_check` |
| `FRAME.VERSION` | No arguments; returns the native library version as text. | `rm_frame_version` |
| `FRAME.CHECK_SLICES` | `n`: Unitless degree-of-freedom count, safe nonnegative integer.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians).<br>`react`: Reaction range, n values (force, force times length). | `rm_frame_check_slices` |
| `FRAME.FEF_AXIAL_POINT` | `p`: Point force (force), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive. | `rm_frame_fef_axial_point` |
| `FRAME.FEF_AXIAL_UNIFORM` | `n`: Axial distributed load (force/length), finite.<br>`l`: Member length (length), finite and positive. | `rm_frame_fef_axial_uniform` |
| `FRAME.FEF_COUPLE` | `m`: Couple (force times length), finite.<br>`a`: Distance (length), finite in [0,l].<br>`l`: Length (length units), finite and positive. | `rm_frame_fef_couple` |
| `FRAME.FEF_LINEAR` | `w1`: Load at a (force/length), finite.<br>`w2`: Load at b (force/length), finite.<br>`a`: Load start (length), finite and nonnegative, a < b.<br>`b`: Load end (length), finite with a < b <= l.<br>`l`: Member length (length), finite and positive. | `rm_frame_fef_linear` |
| `FRAME.FEF_PARTIAL_UNIFORM` | `w`: Local transverse load (force/length), finite.<br>`a`: Start distance (length), finite in [0,l].<br>`b`: End distance (length), finite in (a,l].<br>`l`: Length (length units), finite and positive. | `rm_frame_fef_partial_uniform` |
| `FRAME.FEF_POINT` | `p`: Local transverse force (force), finite.<br>`a`: Distance (length), finite in [0,l].<br>`l`: Length (length units), finite and positive. | `rm_frame_fef_point` |
| `FRAME.FEF_THERMAL` | `e`: Elastic modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`alpha`: Thermal expansion coefficient (inverse temperature), finite.<br>`dt`: Uniform temperature change (temperature), finite.<br>`dt_grad`: Top minus bottom temperature change (temperature), finite.<br>`depth`: Section depth (length), finite and positive. | `rm_frame_fef_thermal` |
| `FRAME.FEF_UNIFORM` | `w`: Local transverse load (force/length), finite.<br>`l`: Length (length units), finite and positive. | `rm_frame_fef_uniform` |
| `FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS` | `n`: Axial force (force), finite, positive in tension.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `rm_frame_frame_global_geometric_stiffness` |
| `FRAME.FRAME_GLOBAL_STIFFNESS` | `e`: Elastic modulus (kN/m²), finite and positive.<br>`a`: Area (m²), finite and positive.<br>`i`: Second moment of area (m⁴), finite and positive.<br>`start`: Start coordinates [x, y] (m), finite, read row by row.<br>`end`: End coordinates [x, y] (m), finite and distinct from start, read row by row. | `rm_frame_frame_global_stiffness` |
| `FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS` | `n`: Axial force (force units), finite, positive in tension.<br>`l`: Length (length units), finite and positive. | `rm_frame_frame_local_geometric_stiffness` |
| `FRAME.FRAME_LOCAL_STIFFNESS` | `e`: Elastic modulus (kN/m²), finite and positive.<br>`a`: Area (m²), finite and positive.<br>`i`: Second moment of area (m⁴), finite and positive.<br>`l`: Length (m), finite and positive. | `rm_frame_frame_local_stiffness` |
| `FRAME.FRAME_SOLVE` | `model_input`: Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians).<br>`react`: Reaction range, n values (force, force times length). | `rm_frame_frame_solve` |
| `FRAME.FRAME_SOLVE_P_DELTA` | `model_input`: Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags.<br>`max_iter`: Solve limit (unitless), positive integer representable as size_t.<br>`tol`: Relative displacement tolerance (unitless), finite and positive.<br>`axial`: One finite initial value per member (force); iteration starts from zero.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `rm_frame_frame_solve_p_delta` |
| `FRAME.FRAME_SOLVE_PRESCRIBED` | `model_input`: Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags.<br>`prescribed`: Finite displacement per dof (length, radians for frames), nonzero only at fixed components.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `rm_frame_frame_solve_prescribed` |
| `FRAME.FRAME_SOLVE_WITH_AXIAL` | `model_input`: Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.<br>`axial`: One finite tension-positive axial force per member (force).<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians).<br>`react`: Reaction range, n values (force, force times length). | `rm_frame_frame_solve_with_axial` |
| `FRAME.LDLT_SOLVE` | `a`: Row-major matrix range, at least n² values; lower triangle read; units consistent with Ax=b.<br>`b`: Right-hand side range, n values; units consistent with Ax=b. | `rm_frame_ldlt_solve` |
| `FRAME.LOCAL_LOAD` | `qx`: Global X load (force/member length), finite.<br>`qy`: Global Y load (force/member length), finite.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `rm_frame_local_load` |
| `FRAME.MEMBER_END_FORCES` | `model_input`: Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.<br>`disp`: Displacement range, n values (length, radians).<br>`output`: Output range, six values per member (force, force times length). | `rm_frame_member_end_forces` |
| `FRAME.PROJECTED_LOAD` | `qy`: Vertical load (force/horizontal length), finite.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `rm_frame_projected_load` |
| `FRAME.RELEASED_FIXED_END` | `l`: Length (length units), finite and positive.<br>`fef`: Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`release`: Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both. | `rm_frame_released_fixed_end` |
| `FRAME.RELEASED_LOCAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive.<br>`release`: Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both. | `rm_frame_released_local_stiffness` |
| `FRAME.SECTION_DEFLECTION` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`w`: Transverse load (force/length), finite.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_deflection` |
| `FRAME.SECTION_DEFLECTION_COUPLE` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`m`: Counterclockwise couple (force times length), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_deflection_couple` |
| `FRAME.SECTION_DEFLECTION_LINEAR` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`load`: Range [w1,w2,a,b]: finite loads (force/length), distances (length), 0 <= a < b <= l.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_deflection_linear` |
| `FRAME.SECTION_DEFLECTION_POINT` | `d`: Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).<br>`e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`p`: Point force (force), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_deflection_point` |
| `FRAME.SECTION_FORCES` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`w`: Transverse load (force/length), finite.<br>`n`: Axial distributed load (force/length), finite.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_forces` |
| `FRAME.SECTION_FORCES_COUPLE` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`m`: Counterclockwise couple (force times length), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_forces_couple` |
| `FRAME.SECTION_FORCES_LINEAR` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`w1`: Load at a (force/length), finite.<br>`w2`: Load at b (force/length), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`b`: Load end (length), finite with a < b <= l.<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_forces_linear` |
| `FRAME.SECTION_FORCES_POINT` | `q`: Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).<br>`p`: Point force (force), finite.<br>`a`: Distance from start (length), finite in [0,l].<br>`l`: Member length (length), finite and positive.<br>`x`: Station from start (length), finite in [0,l]. | `rm_frame_section_forces_point` |
| `FRAME.SPRING_FIXED_END` | `e`: Elastic modulus (force/length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive.<br>`k1`: Start rotational stiffness (force times length), finite and nonnegative.<br>`k2`: End rotational stiffness (force times length), finite and nonnegative.<br>`fef`: Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length). | `rm_frame_spring_fixed_end` |
| `FRAME.SPRING_LOCAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive.<br>`k1`: Start rotational stiffness (force times length), finite and nonnegative.<br>`k2`: End rotational stiffness (force times length), finite and nonnegative. | `rm_frame_spring_local_stiffness` |
| `FRAME.TIMOSHENKO_GLOBAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`g`: Shear modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`a_shear`: Shear area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`start`: Start [x, y] (length), finite, read row by row.<br>`end`: End [x, y] (length), finite and distinct from start, read row by row. | `rm_frame_timoshenko_global_stiffness` |
| `FRAME.TIMOSHENKO_LOCAL_STIFFNESS` | `e`: Elastic modulus (force/length²), finite and positive.<br>`g`: Shear modulus (force/length²), finite and positive.<br>`a`: Area (length²), finite and positive.<br>`a_shear`: Shear area (length²), finite and positive.<br>`i`: Second moment of area (length⁴), finite and positive.<br>`l`: Length (length units), finite and positive. | `rm_frame_timoshenko_local_stiffness` |
| `FRAME.TRUSS_GLOBAL_STIFFNESS` | `e`: Elastic modulus (kN/m²), finite and positive.<br>`a`: Area (m²), finite and positive.<br>`start`: Start coordinates [x, y] (m), finite, read row by row.<br>`end`: End coordinates [x, y] (m), finite and distinct from start, read row by row. | `rm_frame_truss_global_stiffness` |
| `FRAME.TRUSS_SOLVE` | `model_input`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `rm_frame_truss_solve` |
| `FRAME.TRUSS_SOLVE_IMPOSED` | `model_input`: Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.<br>`strain`: One finite initial strain per bar (unitless), elongation positive.<br>`prescribed`: Finite displacement per dof (length, radians for frames), nonzero only at fixed components.<br>`work`: Workspace range, at least n(n+1) values; consistent units.<br>`disp`: Displacement range, n values (length, radians for frames).<br>`react`: Reaction range, n values (force, force times length for frames). | `rm_frame_truss_solve_imposed` |
| `FRAME.WORK_LEN` | `n`: Dimensionless, nonnegative integer representable as size_t; n(n+1) must fit size_t. | `rm_frame_work_len` |
| `FRAME.FRAME3D_ROTATION` | `start`, `end`: Points [x, y, z] (length), finite and distinct.<br>`up`: Vector [x, y, z], finite and not along the member.<br>Returns 9 row-major values. | `rm_frame_frame3d_rotation` |
| `FRAME.FRAME3D_LOCAL_STIFFNESS` | `e`, `g`: Moduli (force/length²).<br>`area`: Area (length²).<br>`iy`, `iz`, `j`: Inertias (length⁴).<br>`l`: Length.<br>All finite and positive. Returns 144 row-major values. | `rm_frame_frame3d_local_stiffness` |
| `FRAME.FRAME3D_GLOBAL_STIFFNESS` | `e`, `g`, `area`, `iy`, `iz`, `j`: As FRAME3D_LOCAL_STIFFNESS.<br>`start`, `end`, `up`: As FRAME3D_ROTATION.<br>Returns 144 row-major values. | `rm_frame_frame3d_global_stiffness` |
| `FRAME.FRAME3D_AMPLIFY_P_DELTA_AF` | `first_order`: First-order sway result.<br>`p`, `p_cr`: Forces, finite, 0 <= p < p_cr. | `rm_frame_frame3d_amplify_p_delta_af` |
| `FRAME.FRAME3D_COMBINE` | `factors`: One finite factor per case, at most 64 cases.<br>`cases`: The values of the first case, then of the second, and so on; equal lengths. | `rm_frame_frame3d_combine` |
| `FRAME.INCLINED_ROTATION` | `cos`, `sin`: unitless, cos² + sin² = 1. | `rm_frame_inclined_rotation` |
| `FRAME.INCLINED_RESTRAIN` | `k`: n² stiffness values; `f`: n loads; `node`: index from zero; `cos`, `sin`. Returns k then f. | `rm_frame_inclined_restrain` |
| `FRAME.INCLINED_RESTORE` | `v`: n values; `node`: index from zero; `cos`, `sin`. | `rm_frame_inclined_restore` |
| `FRAME.HALF_BANDWIDTH` | `a`: n² values; `n`: order. | `rm_frame_half_bandwidth` |
| `FRAME.BAND_FROM_DENSE` | `a`: n² values; `n`: order; `bw`: half-bandwidth. | `rm_frame_band_from_dense` |
| `FRAME.BAND_LDLT_SOLVE` | `band`: n (bw + 1) values; `bw`: half-bandwidth; `b`: n values. | `rm_frame_band_ldlt_solve` |
| `FRAME.FRAME_LOCAL_STIFFNESS_U` | `e, a, i, l, sd_e, sd_a, sd_i, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame_local_stiffness` |
| `FRAME.FRAME_LOCAL_GEOMETRIC_STIFFNESS_U` | `n, l, sd_n, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame_local_geometric_stiffness` |
| `FRAME.RELEASED_LOCAL_STIFFNESS_U` | `e, a, i, l, release, sd_e, sd_a, sd_i, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_released_local_stiffness` |
| `FRAME.TIMOSHENKO_LOCAL_STIFFNESS_U` | `e, g, a, a_shear, i, l, sd_e, sd_g, sd_a, sd_a_shear, sd_i, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_timoshenko_local_stiffness` |
| `FRAME.SPRING_LOCAL_STIFFNESS_U` | `e, a, i, l, k1, k2, sd_e, sd_a, sd_i, sd_l, sd_k1, sd_k2`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_spring_local_stiffness` |
| `FRAME.INCLINED_ROTATION_U` | `cos, sin, sd_cos, sd_sin`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_inclined_rotation` |
| `FRAME.FEF_UNIFORM_U` | `w, l, sd_w, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_uniform` |
| `FRAME.FEF_PARTIAL_UNIFORM_U` | `w, a, b, l, sd_w, sd_a, sd_b, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_partial_uniform` |
| `FRAME.FEF_POINT_U` | `p, a, l, sd_p, sd_a, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_point` |
| `FRAME.FEF_COUPLE_U` | `m, a, l, sd_m, sd_a, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_couple` |
| `FRAME.FEF_LINEAR_U` | `w1, w2, a, b, l, sd_w1, sd_w2, sd_a, sd_b, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_linear` |
| `FRAME.FEF_AXIAL_UNIFORM_U` | `n, l, sd_n, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_axial_uniform` |
| `FRAME.FEF_AXIAL_POINT_U` | `p, a, l, sd_p, sd_a, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_axial_point` |
| `FRAME.FEF_THERMAL_U` | `e, a, i, alpha, dt, dt_grad, depth, sd_e, sd_a, sd_i, sd_alpha, sd_dt, sd_dt_grad, sd_depth`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_fef_thermal` |
| `FRAME.FRAME3D_LOCAL_STIFFNESS_U` | `e, g, area, iy, iz, j, l, sd_e, sd_g, sd_area, sd_iy, sd_iz, sd_j, sd_l`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame3d_local_stiffness` |
| `FRAME.FRAME3D_AMPLIFY_P_DELTA_AF_U` | `first_order, p, p_cr, sd_first_order, sd_p, sd_p_cr`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame3d_amplify_p_delta_af` |
| `FRAME.FRAME_GLOBAL_STIFFNESS_U` | `e, a, i, s0, s1, t0, t1, sd_e, sd_a, sd_i, sd_s0, sd_s1, sd_t0, sd_t1`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame_global_stiffness` |
| `FRAME.TRUSS_GLOBAL_STIFFNESS_U` | `e, a, s0, s1, t0, t1, sd_e, sd_a, sd_s0, sd_s1, sd_t0, sd_t1`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_truss_global_stiffness` |
| `FRAME.FRAME_GLOBAL_GEOMETRIC_STIFFNESS_U` | `n, s0, s1, t0, t1, sd_n, sd_s0, sd_s1, sd_t0, sd_t1`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame_global_geometric_stiffness` |
| `FRAME.FRAME3D_GLOBAL_STIFFNESS_U` | `e, g, area, iy, iz, j, s0, s1, s2, t0, t1, t2, u0, u1, u2, sd_e, sd_g, sd_area, sd_iy, sd_iz, sd_j, sd_s0, sd_s1, sd_s2, sd_t0, sd_t1, sd_t2, sd_u0, sd_u1, sd_u2`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_frame3d_global_stiffness` |
| `FRAME.LOCAL_LOAD_U` | `qx, qy, s0, s1, t0, t1, sd_qx, sd_qy, sd_s0, sd_s1, sd_t0, sd_t1`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_local_load` |
| `FRAME.PROJECTED_LOAD_U` | `qy, s0, s1, t0, t1, sd_qy, sd_s0, sd_s1, sd_t0, sd_t1`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_projected_load` |
| `FRAME.TIMOSHENKO_GLOBAL_STIFFNESS_U` | `e, g, a, a_shear, i, s0, s1, t0, t1, sd_e, sd_g, sd_a, sd_a_shear, sd_i, sd_s0, sd_s1, sd_t0, sd_t1`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_timoshenko_global_stiffness` |
| `FRAME.RELEASED_FIXED_END_U` | `l, f0, f1, f2, f3, f4, f5, release, sd_l, sd_f0, sd_f1, sd_f2, sd_f3, sd_f4, sd_f5`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_released_fixed_end` |
| `FRAME.SPRING_FIXED_END_U` | `e, i, l, k1, k2, f0, f1, f2, f3, f4, f5, sd_e, sd_i, sd_l, sd_k1, sd_k2, sd_f0, sd_f1, sd_f2, sd_f3, sd_f4, sd_f5`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_spring_fixed_end` |
| `FRAME.SECTION_FORCES_U` | `q0, q1, q2, q3, q4, q5, w, n, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_w, sd_n, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_forces` |
| `FRAME.SECTION_DEFLECTION_U` | `d0, d1, d2, d3, d4, d5, e, i, w, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_w, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_deflection` |
| `FRAME.SECTION_FORCES_POINT_U` | `q0, q1, q2, q3, q4, q5, p, a, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_p, sd_a, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_forces_point` |
| `FRAME.SECTION_FORCES_COUPLE_U` | `q0, q1, q2, q3, q4, q5, m, a, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_m, sd_a, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_forces_couple` |
| `FRAME.SECTION_FORCES_LINEAR_U` | `q0, q1, q2, q3, q4, q5, w1, w2, a, b, l, x, sd_q0, sd_q1, sd_q2, sd_q3, sd_q4, sd_q5, sd_w1, sd_w2, sd_a, sd_b, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_forces_linear` |
| `FRAME.SECTION_DEFLECTION_POINT_U` | `d0, d1, d2, d3, d4, d5, e, i, p, a, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_p, sd_a, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_deflection_point` |
| `FRAME.SECTION_DEFLECTION_COUPLE_U` | `d0, d1, d2, d3, d4, d5, e, i, m, a, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_m, sd_a, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_deflection_couple` |
| `FRAME.SECTION_DEFLECTION_LINEAR_U` | `d0, d1, d2, d3, d4, d5, e, i, w1, w2, a, b, l, x, sd_d0, sd_d1, sd_d2, sd_d3, sd_d4, sd_d5, sd_e, sd_i, sd_w1, sd_w2, sd_a, sd_b, sd_l, sd_x`: values and standard deviations (empty standard deviation counts as 0); result rows are value, std_dev, note. | `rm_frame_section_deflection_linear` |

The `load` range of SECTION_DEFLECTION_LINEAR is `[w1,w2,a,b]`.
Model ranges contain the exact count-led records shown above, with no padding.
Support records always contain three flags and three spring values, even for trusses;
truss rotational flags, springs and loads must be zero. Translation springs have F/L
units and rotation springs F·L/rad. Prescribed values are L or rad per dof; strain is dimensionless.
A frame has three dofs per node; a truss has two. Springs are nonnegative and cannot
coexist with a fixed flag on the same component.

`work`, `disp`, `react` and `output` are numeric ranges used for their lengths and initial
values; worksheet cells are not overwritten. Work needs at least n(n+1) entries;
disp and react need exactly n entries. Force outputs need one entry per bar or six per member.
Matrices return row-major entries (36 per frame element, 16 per truss element) in one row.
End and section vectors also return one row. Solvers return displacements followed by
reactions; P-Delta then appends axial forces and the iteration count.
LDLT_SOLVE returns the solution vector; WORK_LEN and CHECK_SLICES return scalar counts.
The 16384-entry workspace limit can restrict model size before the result limit does.

## Errors

| Condition | Excel result |
| --- | --- |
| Invalid input, including bad range shape, length, numeric type or enum | `#NUM!` |
| Non-finite computed result | `#NUM!` |
| Unstable model, failed positive pivot or other C error kind | `#VALUE!` |

The adapter maps C error kinds to cells; it does not attach the C error-detail text.
Excel may independently report host errors such as a blocked spill.

## The declarations

`excel-xll/src/xll_abi.h` contains our own interoperability declarations written from
facts in the public Microsoft Excel C API reference, as recorded in [PROVENANCE.md](../PROVENANCE.md).
No Microsoft SDK file is in the tree or fetched by the build. No SDK text or sample
code was copied. These declarations use the repository's **MIT OR Apache-2.0** licence;
they are not an SDK redistribution. Ordinary mingw Windows headers supply platform types.
Compile-time size checks pin Win64 XLOPER12 to 32 bytes and its type tag offset to 24.
The harness checks callback registration, names, signatures, help, coercion and freeing.

## Example

`excel-xll/tests/docs.c` invokes exported UDFs from element, fixed-end load and model
modules using test numbers in kN and m. It prints selected one-based output entries
and a zero-length error. Numeric values use 12 significant digits (`%.12g`).
The harness checks this text block against its output:

<!-- expected output of the XLL harness example -->
```text
FRAME.FRAME_LOCAL_STIFFNESS(20,2,3,5)[1] = 8
FRAME.FEF_UNIFORM(2,5)[2] = -5
FRAME.WORK_LEN(6) = 42
FRAME.FEF_UNIFORM(2,0) = #NUM!
```

## Technical notes

### Lint and tests

The gate uses C11, `-O2`, `-Wall -Wextra -Wpedantic -Werror`, plus:

```text
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion
-Wvla -fanalyzer -Icapi/include -Iexcel-xll/src
```

It runs clang-tidy with `excel-xll/.clang-tidy` and a Windows target, and cppcheck
with `--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11 -D_WIN64`. Missing lint tools print SKIPPED.
Exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The harness includes `replay.c` and `docs.c` in the existing translation unit, so the
same lint and compilation steps cover them. It replays fixture records through loaded
exports, compares native result bits and error kinds, checks all 52 registrations,
and checks every function table row and the example below. The document path is
relative to the repository root, which is the gate's working folder.
The gate generates native replay records, then runs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-frame-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_frame.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated wine prefix is `target/xll/wine`; the DLL overrides disable Mono and
HTML engine loading. Wine is a harness host, not evidence of an interactive Excel test.
A differing example prints the first differing document line and fails the harness.
The successful full gate ends with `GATE GREEN`.
