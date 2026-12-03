Fix the reported replay-test slice index typing error within the existing task scope.
Read the repository plan and provenance before inspecting the affected helper.
Validate Python typing, fixture replay, and the declared project gate; record results here.
The LDLT decoder stores flattened arguments as floats; convert its matrix length to int at the slicing boundary, matching the other decoder.
Reproduced all four Pyright diagnostics before the edit. Initial Python suite: 151 passed, 4 replay status mismatches within one failed test (3.08 s), using existing native artifacts; full gate is rebuilding them.
Pyright now reports zero diagnostics; Ruff checks and formatting pass. Gate stopped at staticcheck because its default cache is read-only; rerun with a writable temporary XDG cache.
Fresh replay data still has four pre-existing prescribed-error mismatches (status 1025 versus 769); inspect argument decoding without changing the expected results or native code.
Confirmed mismatch cause: capi model_export counts pointer lengths as C arguments, while wasm truss_call uses logical argument names; prescribed maps to C argument 4 (1025) versus replay argument 3 (769). Correcting either boundary is outside this attempt scope.
Final: fixed the slice length conversion; Pyright zero diagnostics, Ruff check/format pass, missing-environment failure verified. Replayed 8158 rows; Python suite 151 passed and 1 failed in 4.08 s because four existing error codes disagree. Gate reaches Python then fails; NEEDS_OWNER.json records the protected-boundary scope question.
