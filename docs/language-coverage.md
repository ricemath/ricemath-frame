# Language coverage

Each language folder should offer the same functions as the C header. A function that a language
does not have yet is listed in `tools/language_gaps/LANGUAGE.txt`. A function that a language cannot
have, or that has another name there, gets a row in the table below with the reason. The check
`tools/check_language_functions.py` compares the header, the languages and this table.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| ada | frame3d_combine | the name is Ricemath_Frame.Frame3d.Combine |
| ada | frame3d_rotation | the name is Ricemath_Frame.Frame3d.Rotation |
| ada | frame_check | the name is Ricemath_Frame.Model.Check (Frame overload) |
| ada | truss_check | the name is Ricemath_Frame.Model.Check (Truss overload) |
| excel | frame_check | The Office add-in uses the WebAssembly numeric dispatcher, which rejects the reserved model-check operation numbers; frame models are validated by the solver and force-recovery calls. |
| excel | truss_check | The Office add-in uses the WebAssembly numeric dispatcher, which rejects the reserved model-check operation numbers; truss models are validated by the solver and force-recovery calls. |
| go | frame3d_amplify_p_delta_af | the name is AmplifyPDeltaAF3 |
| go | frame3d_amplify_p_delta_af_propagate | the name is AmplifyPDeltaAF3Propagate |
| go | frame3d_amplify_p_delta_af_u | the name is AmplifyPDeltaAF3U |
| go | frame3d_combine | the name is Combine3 |
| go | frame3d_global_stiffness | the name is GlobalStiffness3 |
| go | frame3d_global_stiffness_propagate | the name is GlobalStiffness3Propagate |
| go | frame3d_global_stiffness_u | the name is GlobalStiffness3U |
| go | frame3d_local_stiffness | the name is LocalStiffness3 |
| go | frame3d_local_stiffness_propagate | the name is LocalStiffness3Propagate |
| go | frame3d_local_stiffness_u | the name is LocalStiffness3U |
| go | frame3d_rotation | the name is Rotation3 |
| go | frame_global_geometric_stiffness | the name is GlobalGeometricStiffness |
| go | frame_global_geometric_stiffness_propagate | the name is GlobalGeometricStiffnessPropagate |
| go | frame_global_geometric_stiffness_u | the name is GlobalGeometricStiffnessU |
| go | frame_local_geometric_stiffness | the name is LocalGeometricStiffness |
| go | frame_local_geometric_stiffness_propagate | the name is LocalGeometricStiffnessPropagate |
| go | frame_local_geometric_stiffness_u | the name is LocalGeometricStiffnessU |
| go | frame_solve_p_delta | the name is SolvePDelta |
| go | frame_solve_prescribed | the name is SolvePrescribed |
| go | frame_solve_with_axial | the name is SolveWithAxial |
| wasm | *_ratio | Fixed-size forms use the Ratio suffix. Model forms have no typed exact conversion workspace; see wasm/js/README.md. |
| wasm | *_i64 | Integer inputs share the Ratio form as bigint values; there is no separate I64 suffix. |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
