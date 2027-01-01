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
