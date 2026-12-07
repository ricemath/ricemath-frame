KEY_TAIL: SVERIF-FIX-R3-1-BINDING-CROSS-RUN
TITLE: Frame SVERIF fix R3-1: cross-run the bindings and the builds on fresh points
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (statements D4.20 cross-build, D5.11, D5.12). No test of tests/sverif.rs is ignored. Add fresh points for the binding cross-run in tools/sverif/fresh_points.py and a test in tests/sverif.rs that compares the Rust crate with each binding that the environment can run, and the std build with the no_std build; record the result of each statement in the report. A binding that cannot run stays SKIPPED with its reason. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given 10 fresh points per function, when the Rust crate and each runnable binding evaluate them, then the values agree to the bit for f64 where the same code runs and within the route tolerance elsewhere, proved by a test in tests/sverif.rs.
2. Given a NaN, a zero and a mechanism as input, when each runnable binding is called, then it gives the same error variant as the Rust crate, proved by a test in tests/sverif.rs.
3. Given the std and the no_std build, when the same fresh points run, then the bits of the results are equal, proved by a test in tests/sverif.rs.
4. Given the report, when it is read, then each statement still SKIPPED has a reason and the last line is `SVERIF: <grade> <date> <commit>`.

Recheck 3 (R3-1): the Python binding is compared with the crate on 10 fresh points of each of 5 functions, and on NaN and zero inputs. The binding runs only when `target/release/libricemath_frame_capi.so` exists; otherwise the test prints SKIPPED with the reason. Open: the other bindings (Go, Perl, Node, Octave, Excel, C), the functions with model arguments, and the mechanism input for a binding. The fresh-point generator was not changed: its existing rows serve as the fresh points.
