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

STATUS OF EACH OPEN FINDING (current closure)

- F1, D2.6/D3.11: repaired by the existing factored couple evaluation. Proof:
  `couple_near_a_third_keeps_digits`, `couple_near_two_thirds_keeps_digits`,
  and `fresh_fef_couple` in `tests/sverif.rs`. No ignored regression remains there.
- F2, D5.11/D5.12, R4-1: repaired. `bindings::c_all_spec_functions_match_fresh_core_bits`,
  `bindings::go_all_spec_functions_match_fresh_core_bits`, and
  `bindings::perl_all_spec_functions_match_fresh_core_bits` in `tests/sverif.rs`
  compare 10 distinct fresh calls for each of all 38 spec functions, including model
  functions. Each test also compares NaN, zero and an unsupported-frame mechanism.
- F2, D5.11/D5.12, R4-2: repaired for the Node WebAssembly, Office.js Excel and
  Octave surfaces by the corresponding `bindings::{node,excel,octave}_all_spec_functions_match_fresh_core_bits`
  tests. Each has the same 380 fresh calls and nine edge calls as R4-1.
  Office.js runs its public custom functions over the actual WebAssembly engine;
  this does not claim to exercise an interactive Excel installation or the XLL.
- F2, D5.11/D5.12, R4-3: repaired by
  `bindings::python_all_spec_functions_match_fresh_core_bits`. All nine model-taking
  functions run on fresh one-member models; displacements, reactions and recovered
  forces match core bits. An unsupported frame returns `UnstableError` in every
  binding and `Error::Unstable` in the core. The previous Python runner's retired
  package import and silent interpreter-failure skip are repaired as well.
- F2, D2.24 and D4.1/D4.2: repaired on the base by
  `ldlt_residual_sweep_on_fresh_spd_matrices` and
  `member_stiffness_rank_is_size_minus_three`. Their stated limits remain: systems
  of 3–6 unknowns and sampled member matrices, not a general conditioning proof.
- F2, D4.20: repaired on the base by
  `std_and_no_std_builds_give_equal_bits_on_fresh_points`; it compares both types
  across actual builds, rather than only repeating a call in one build.
- F2, D7.8: the historical Wine runtime limitation was repaired before this task;
  report Recheck 3 and Recheck 4 record successful XLL runs and `GATE GREEN`.
  This session runs focused checks only. A new whole-gate result is owned by the
  factory and is not asserted here.
- D1.15: cannot close an upstream feature comparison in this repository: AGENTS.md
  forbids reading another frame-analysis library. No upstream code or feature list
  was read or inferred in this repair.
- Remaining historical SKIPPED statements: the original run and follow-ups are
  historical evidence with deliberately narrower coverage than all D1–D7 claims.
  Route X, exhaustive input validation, per-item documentation/citation audits and
  mutation coverage are not newly certified by this binding repair. Decimal
  fresh references do not substitute for numpy/scipy route X; absent source
  locators cannot be invented. These broader limits remain explicit in the report.
- `#[ignore]`: no ignored test exists in `tests/sverif.rs`. The reasoned ignore in
  `tests/plain_api_gen.rs` is a developer generator that writes tracked data,
  not a validation test; enabling it during ordinary tests would change that data.

Proof command: `RICEMATH_SVERIF_BINDINGS=1 cargo test --offline --locked -j 2 --test sverif`.
The dedicated `tools/gate.d/95-sverif-bindings.sh` runs the binding cases after
native, WebAssembly and Octave build artifacts exist. Early Rust-only runs print
an explicit prerequisite skip; the late gate step makes a missing artifact fail.
Every external runner has a 45-second bound, below the one-minute test limit.
