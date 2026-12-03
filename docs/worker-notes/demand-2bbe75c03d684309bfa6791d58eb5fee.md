Fix the reported replay-test slice index typing error within the existing task scope.
Read the repository plan and provenance before inspecting the affected helper.
Validate Python typing, fixture replay, and the declared project gate; record results here.
The LDLT decoder stores flattened arguments as floats; convert its matrix length to int at the slicing boundary, matching the other decoder.
Reproduced all four Pyright diagnostics before the edit. Initial Python suite: 151 passed, 4 replay status mismatches within one failed test (3.08 s), using existing native artifacts; full gate is rebuilding them.
