# SVERIF follow-ups after independent recheck 5

Date: 2027-01-01. Assessed task base:
`b121320c32008fccbf22118f8cb9aa5b809f94ae`.
The current report's final grade is C, the lowest open finding grade.
This file supersedes the previous repair requests; it does not change the DOD.

F1 and the named R4-1/R4-2/R4-3 binding repairs are closed with independently
executed tests. The seven mandatory binding comparisons run all 38 historical
functions on ten fresh calls each, including models, plus nine edge calls.
Both couple cancellation regressions pass. The actual std/no_std digest comparison
also passes. These rows need no duplicate repair request.

| Open finding | Grade | What remains and observable closure |
|---|---|---|
| F2-EDGES | C | Complete the exact variant/name/first-error assertions for the partial D3 rows listed in the report, rather than accepting any error in a no-panic sweep. Add the independent eigenvalue check specified by D4.1 and enforce per-function error coverage for D7.6. Given every listed case, when focused Rust tests under `tests/sverif/` run in both precisions, then each exact contract and the requested matrix property is asserted. Keep each test below one minute. |
| F2-ROUTES | B | Establish the fresh numpy/scipy routes and model topology coverage listed in partial D2 rows; extend LDLT evidence through n = 12 and measure the requested accuracy-table comparison. NumPy/SciPy are installed; Decimal regeneration is not route X. Given independently calculated fresh references, when Rust replays them, then the original spec bounds hold without changed fixtures or wider tolerances. |
| F2-BINDINGS | B | Cover the literal D5 claims beyond the now-passing seven-surface campaign: current API/header inventory, native no_std symbols, fresh cgo calls, full error metadata/variant limits and output/work contracts. The Go check currently reports no cgo tests. Given each unproved surface, when focused C/Rust/Node checks run, then result, error and buffer contracts agree; report Excel's observable merged categories honestly. |
| F2-DOC | B | Reconcile obsolete scope/Error/dependency assertions and audit individual docs, ranges, precision rules and examples against the current permitted contract. Given the current exports/specs, when the documentation audit runs, then every claim has matching evidence. Passing structural checkers or a total doctest count alone must not certify unexamined prose. |
| F2-SOURCE | B | Retained limit: D1.15 requires an upstream-library inventory that repository rules prohibit reading. D6.5 retains missing locators/read-none citations; the named book is not admissible under the current rules. Do not read prohibited sources or invent locators. A future citation closure needs admissible public source material, provenance and direct evidence. Keep the original prohibited-source request identified as a limit. |
| F2-TESTS | B | Complete the broader expected-value/tolerance/error inventory and mutation evidence requested by D7, and measure the relevant test durations. Existing mutation reports have finite scope and explicit interruption/equivalence/timeout limits; they are not absent. Given a bounded campaign and its actual outcomes, when assessed, then every survival/timeout is explained and the stated bar is supported. |

D7.8 and acceptance criterion 3 remain factory validation: `tools/gate.sh` must
exit 0 with final line `GATE GREEN`. The whole gate was explicitly prohibited
in this session. No historical gate result is promoted to a result for this head.
The focused late step `bash tools/gate.d/95-sverif-bindings.sh` did run and pass
eight tests without skips; it is not a whole-gate substitute.

Independent recheck evidence: mandatory sverif std 42/42, no_std 41/41 (including
the two report-integrity tests), 18 focused mechanics suites, 137 doctests,
42 C tests, seven-surface binding comparisons, Go pure package tests, WebAssembly
8,158-row fixture replay, byte-identical 9,290-row oracle regeneration, and
spec/fixture/bibliography/doc/lint checks. The report records commands and limits.
