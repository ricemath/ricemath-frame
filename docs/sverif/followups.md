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

Historical coverage limits, by statement (these are not newly passing claims):

| Statements | Disposition and reason |
|---|---|
| D1.1–D1.8, D1.12, D1.13 | Repaired for the 38 original spec functions by the compiled fresh dispatchers and both-type replays. The later 3-D, band, inclined and measured-number APIs are outside this historical 38-function campaign. |
| D1.9, D1.10 | `python3 -I tools/check_specs.py` checks the current implemented specs and coverage. |
| D1.11 | Historical source inspection is retained; this test-only repair adds no core or binding implementation stubs. |
| D1.14, D6.8 | The original scope document predates implemented extensions; it is historical rather than a current API exclusion claim. PLAN.md and README.md are outside the task's listed edit files, so their scope wording is not rewritten here. |
| D1.16 | The historical one-dependency sentence is superseded by the explicit shared-number-crate exception in AGENTS.md. The focused no_std build tests the current permitted dependency set. |
| D2.2, D2.4, D2.6, D2.7, D2.10–D2.13, D2.15, D2.18, D2.19, D2.22–D2.24 | Fresh decimal and property routes pass, as recorded above; the specific numpy/scipy fresh-point route remains unclaimed. Existing fixture route X is not a new fresh-point route X campaign. |
| D2.25 | Both precisions meet independent fresh-point bounds; this is not a new measurement of the published accuracy table. |
| D3.1–D3.15, D3.17–D3.19 | Existing sampled edge tests are retained. Exhaustive per-parameter/error-precedence enumeration is not established by sampled tests or by the new nine binding edge calls. |
| D3.16, D3.20–D3.23 | Repaired on the base with work-boundary, iteration-edge, free-prescription, spring-limit and loaded-double-release tests named in the report. |
| D4.3–D4.19 | Existing equilibrium, symmetry, transformation, derivative and mechanics-property tests pass; their sampled domains are stated in the report. |
| D5.1–D5.10, D5.13, D5.14 | Historical binding/source audits remain limited to the listed surfaces. The new tests establish fresh result/error agreement, not complete header, thread, null-pointer or API documentation audits. The pure Go surface is checked here; a separate cgo replay remains the existing Go gate's responsibility. |
| D6.1–D6.5, D6.9 | Per-item units, ranges, examples and source-text locators require their specific documentation/source audit; compiler and bibliography checks alone do not certify prose accuracy. No source text or locator was invented. |
| D6.6, D6.7 | No mechanics formula, design-check content or private environment path was added by this repair; the historical repository-wide inspection is not rerun as a source audit. |
| D7.1, D7.2 | `python3 -I tools/check_fixtures.py` verifies generator and fixture hashes; the reference files and generators were not changed. |
| D7.3, D7.4 | The binding runner computes no reference values and compares exact bits; independent oracle replays retain their original bounds. No wider tolerance was introduced. |
| D7.5 | No verification ignore remains. Prerequisite skips are explicit and the dedicated late binding gate forbids them. |
| D7.6 | Every original spec function has fresh rows, enforced by `every_spec_function_has_fresh_points`; the historical stronger per-function error inventory remains separate. |
| D7.7 | Cannot certify mutation coverage without a mutation campaign and its outcomes; no such result is invented or replaced by ordinary test success. |
| D7.9 | The focused suite completes in seconds and each new binding process has a 45-second limit; full-gate timing remains the factory's measurement. |

The silent-skip repair has its own regression:
`bindings::python_runner_failure_is_not_reported_as_a_passing_comparison` launches
an existing Python comparison with a deliberately missing native library. The
comparison must fail. Restoring the old silent return makes this regression fail,
so a missing import cannot be mistaken for a successful numerical comparison.

Retained author post-check findings (2027-01-01): repaired.

- The checkout-local Python modules are loaded with `importlib.import_module`,
  preserving the canonical package name and import failures. The callable surface
  is never `None`; transport scalars are checked before numeric conversion, and
  the decoded Octave argument list is narrowed before dispatch.
  `pyright tools/sverif/cross_run.py` reports 0 errors and 0 warnings (the
  unrepaired runner reported 11 errors).
- Environment copying uses `os.environ.copy()`.
  `refurb tools/sverif/cross_run.py` exits 0 with no findings; the unrepaired
  runner reported FURB123. `ruff check --config tools/lint/ruff.toml
  tools/sverif/cross_run.py` reports `All checks passed!`. No lint exception or
  check configuration was added.
- The retained `octave-workspace` runtime dump was moved to ignored
  `target/sverif/octave-workspace`. Octave crash dumps are disabled in the launch
  expression before loading the adapter, as well as inside the adapter.
  The Octave comparison passes and leaves no `octave-workspace` at the root.
- Focused proof: `RICEMATH_SVERIF_BINDINGS=1 nice -n 10 cargo test --offline
  --locked -j 2 --test sverif`: 40 passed, 0 failed, 0 ignored, in 3.61 seconds.
  This includes every seven-surface fresh comparison and the regression proving
  that a broken Python import fails the comparison. The full gate remains the
  factory's check; this focused result does not assert a new gate result or grade.
