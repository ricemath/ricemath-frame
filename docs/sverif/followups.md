KEY_TAIL: SVERIF-FIX-R2-1-REMAINING-SKIPPED
TITLE: Frame SVERIF fix R2-1: check the statements still SKIPPED after recheck 1
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. Add tests in tests/sverif.rs and fresh points in tools/sverif/fresh_points.py for D2.24 (LDLT residual sweep), D4.1 and D4.2 (rank of the stiffness matrix) and D4.20 (bit repeatability), and record the result of each; D5.11, D5.12 and D7.8 stay SKIPPED with their reason if the tool is missing. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given random SPD matrices of fresh points, when the LDLT solver runs, then the residual is within the bound of the standard, proved by a test in tests/sverif.rs.
2. Given the member stiffness matrix at 19 lengths, when its rank is computed, then it is 3 less than its size for a plane member, proved by a test in tests/sverif.rs.
3. Given the report, when it is read, then each remaining SKIPPED statement has a reason and the last line is `SVERIF: <grade> <date> <commit>`.

Remaining after R2-1: D4.20 cross-build bit comparison; D5.11, D5.12 binding cross-run on fresh points; D7.8 Wine XLL harness (read-only runtime directory).
