KEY_TAIL: SVERIF-FIX-R4-1-NATIVE-BINDINGS-CROSS-RUN
TITLE: Frame SVERIF fix R4-1: cross-run the C, Go and Perl bindings on fresh points
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (statements D5.11, D5.12 for the C, Go and Perl bindings). No test of tests/sverif.rs is ignored; this row adds tests. Add tests in tests/sverif.rs, in the form of the Python cross-run tests, that run 10 fresh points of each bound function through the C, Go and Perl bindings and compare the f64 bits and the error variants for NaN and zero inputs with the Rust crate. A binding that cannot run prints SKIPPED with its reason; record each result in the report. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given 10 fresh points per bound function, when the crate and the C binding evaluate them, then the f64 bits are equal, proved by a test in tests/sverif.rs.
2. Given the same points, when the Go and the Perl bindings evaluate them, then the f64 bits are equal to the crate's, proved by tests in tests/sverif.rs.
3. Given NaN and zero inputs, when each of the three bindings is called, then it gives the same error variant as the crate, proved by a test in tests/sverif.rs.
4. Given the report, when it is read, then D5.11 and D5.12 name the result for C, Go and Perl, and the last line is `SVERIF: <grade> <date> <commit>`.

KEY_TAIL: SVERIF-FIX-R4-2-WASM-OCTAVE-EXCEL-CROSS-RUN
TITLE: Frame SVERIF fix R4-2: cross-run the Node, Octave and Excel bindings on fresh points
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (statements D5.11, D5.12 for the Node (WebAssembly), Octave and Excel bindings). No test of tests/sverif.rs is ignored; this row adds tests. Add tests in tests/sverif.rs that run 10 fresh points of each bound function through the Node, Octave and Excel bindings and compare the results with the Rust crate: equal bits where the same code runs, within the route tolerance elsewhere; compare the error variants for NaN and zero inputs. A binding that cannot run prints SKIPPED with its reason. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given 10 fresh points per bound function, when the crate and the Node binding evaluate them, then the f64 bits are equal, proved by a test in tests/sverif.rs.
2. Given the same points, when the Octave and the Excel bindings evaluate them, then the values agree with the crate within the route tolerance, proved by tests in tests/sverif.rs.
3. Given NaN and zero inputs, when each of the three bindings is called, then it gives the same error variant as the crate, proved by a test in tests/sverif.rs.
4. Given the report, when it is read, then D5.11 and D5.12 name the result for Node, Octave and Excel, and the last line is `SVERIF: <grade> <date> <commit>`.

KEY_TAIL: SVERIF-FIX-R4-3-MODEL-ARGS-AND-MECHANISM
TITLE: Frame SVERIF fix R4-3: cross-run the model functions and the mechanism input through a binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (statement D5.11 for the functions with model arguments, statement D5.12 for the mechanism input). No test of tests/sverif.rs is ignored; this row adds tests. Add tests in tests/sverif.rs that build fresh one-member models through the Python binding, compare the solve results with the crate bit for bit, and give a mechanism model to the binding and to the crate. A binding that cannot run prints SKIPPED with its reason. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh one-member frame and truss models, when the crate and the Python binding solve them, then the f64 bits of displacements and reactions are equal, proved by a test in tests/sverif.rs.
2. Given a mechanism model, when the Python binding solves it, then it gives the same error variant as the crate (Unstable), proved by a test in tests/sverif.rs.
3. Given the report, when it is read, then D5.11 and D5.12 name the result for the model functions and the mechanism input, and the last line is `SVERIF: <grade> <date> <commit>`.

STATUS OF EACH OPEN FINDING (closure pass)
- F2, D5.11/D5.12 for the C, Go and Perl bindings (row R4-1): not repaired. It needs new cross-run tests and their fresh points, and the row above still states that work. It cannot be closed in a short offline session; the row stays open.
- F2, D5.11/D5.12 for the Node, Octave and Excel bindings (row R4-2): not repaired. Same reason; the Excel check also needs the Wine XLL harness, which cannot create its runtime directory on a read-only filesystem.
- F2, D5.11/D5.12 for the model functions and the mechanism input (row R4-3): not repaired. The row stays open.
- F2, the other SKIPPED statements of the first run: the follow-up section of docs/sverif/report.md supersedes part of them; the rest need numpy and scipy (route X), which are not on this machine.
- `#[ignore]`: the only ignored test is tests/plain_api_gen.rs:7. It is a generator that writes tests/data/plain_api.txt on purpose, so it stays ignored, and its reason string says so.
