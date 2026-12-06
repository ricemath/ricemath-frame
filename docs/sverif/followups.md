KEY_TAIL: SVERIF-FIX-1-FEF-COUPLE-CANCELLATION
TITLE: Frame SVERIF fix 1: keep digits of fef_couple near a = l/3
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. fef_couple (src/fixed_end.rs) loses digits where 1 - 3 a/l changes sign. Turn on the ignored tests couple_near_a_third_keeps_digits and couple_near_two_thirds_keeps_digits in tests/sverif.rs and remove the near_moment_zero skip of the replay. Both end-moment zeros (a/l near 1/3 and 2/3) need the correction. Files it may change: src/fixed_end.rs, tests/sverif.rs, spec/fixed_end.yaml. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given m = 23.190393447875977, a = 0.8420470952987671, l = 2.492105007171631 in f64, when fef_couple runs, then entry 2 is within 16 * eps * 0.20970882152305483 of 0.20970882152305483, proved by tests/sverif.rs couple_near_a_third_keeps_digits.
2. Given the fresh fef_couple rows of tests/sverif/generated/fresh_points.tsv with a/l near 1/3 or 2/3, when replayed in f64 and f32, then all pass the route O bound.
3. Given the fixtures of tests/fixtures/, when the fixed-end tests run, then they still pass.
KEY_TAIL: SVERIF-FIX-2-UNCHECKED-STATEMENTS
TITLE: Frame SVERIF fix 2: check the statements that SVERIF-2 could not check
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. Add fresh points and tests in tests/sverif.rs for the SKIPPED statements of the report (the other element, release, load, section, solve functions; D3.16, D3.20 to D3.23; D4 properties), and read the replay tests of each binding present on the base. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh points for every function of the spec files, when tests/sverif.rs replays them in f64 and f32, then each passes or is ignored with a finding.
2. Given a work slice shorter than work_len(n), when a solver runs, then it returns InvalidInput naming work.
3. Given each binding replay test, when read, then every function or error variant it does not cover is listed in the report.
