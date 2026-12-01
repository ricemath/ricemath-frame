Create four to six task guides linked by the README, with examples using the public API.
Use only repository specs, rustdoc, plan and validation results for technical claims.
Mirror each Rust example in tests/doc_examples.rs and verify guide/example consistency.
Run focused Rust tests, then the declared project gate; leave source and fixtures untouched.
README reserves four guide paths; inspected their specs and measured accuracy. CodeGraph has zero indexed files, so used direct repository reads. Next: write guide acceptance tests before pages.
- 2026-12-01T17:22:16Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-cfcb570276ec4c65a69ce95367c3ecc0.md, tests/doc_examples.rs.
Added all four pages and mirrored examples. Focused tests compiled every example; page-length check caught two overlong pages. Tightened prose and added report/table consistency checks before the full gate.
All eight documentation tests now pass. Consistency checks handle rustfmt whitespace and trailing commas, verify every guide example and all 21 report maxima; rerunning the gate after correcting the comparison.
Completed four guides and five new Rust tests; all eight documentation tests pass, all local guide links resolve, and tools/gate.sh finished GATE GREEN including no_std and the microcontroller build.
