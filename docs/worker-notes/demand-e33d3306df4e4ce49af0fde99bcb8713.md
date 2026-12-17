# FRAME-COBOL-BINDING-IN-COBOL-DIRECTORY

Continue the COBOL binding. Review failed because `tools/gate.sh` exits 1 and `docs/worker-notes/tmp/res.py` contains conflict-marker text. I will find the real gate error, remove the conflict marker, and keep the COBOL tests and user page intact.

- 2026-12-17 start: read AGENTS.md, res.py, and search conflict markers and gate COBOL steps.
- Node prerequisite tests pass (82). cobc is GnuCOBOL 3.2.0. Cleared conflict-marker text in docs/worker-notes/tmp/res.py. Next: probe COMP-1 BY VALUE and run the COBOL replay.
- Probe: unprototyped CALL promotes COMP-1 to double, so the callee reads 0 and returns 257. Added callproto.h and cobc -fno-gen-c-decl-static-call. Next: run cobol/run_tests.sh.
- 2026-12-17T16:10:00Z launcher: no commit for 61 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md.
- 2026-12-17T16:11:02Z launcher: no commit for 60 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md.
- 2026-12-17T16:12:04Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md.
- 2026-12-17T16:14:05Z launcher: no commit for 60 s; 338 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
- 2026-12-17T16:15:06Z launcher: no commit for 60 s; 399 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
- 2026-12-17T16:16:08Z launcher: no commit for 60 s; 460 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
- 2026-12-17T16:17:09Z launcher: no commit for 60 s; 521 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
- 2026-12-17T16:18:10Z launcher: no commit for 60 s; 583 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
- 2026-12-17T16:19:11Z launcher: no commit for 60 s; 644 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
- 2026-12-17T16:20:13Z launcher: no commit for 60 s; 705 s elapsed. Files changed so far: docs/worker-notes/demand-e33d3306df4e4ce49af0fde99bcb8713.md, docs/worker-notes/tmp/res.py.
