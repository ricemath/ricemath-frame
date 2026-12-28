# FRAME-KOTLIN-1-PACKAGE-TESTS-AND-PAGE

Plan: read AGENTS.md, the Java package, the page checker and an existing language gate, then generate a thin Kotlin wrapper from the Java sources, tests (coverage, replay, errors, page) and kotlin/README.md. The generator and kotlin/gate.sh must run alone in a new clone. No other language folder changes.

Why: kotlin/README.md still says the package is in preparation. This task makes the package, its tests and its page.
- Read the Java API, the C headers (243 names, not stored in tests), check_pages, and ReferenceTest. The C library release build is done. Next: write tools/gen_kotlin.py, kotlin/gate.sh, the page, and tests.
- 2026-12-28T01:41:25Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:42:26Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:43:28Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:44:28Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:45:32Z launcher: no commit for 61 s; 338 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:46:35Z launcher: no commit for 61 s; 401 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:47:40Z launcher: no commit for 60 s; 466 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:48:48Z launcher: no commit for 60 s; 534 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:49:50Z launcher: no commit for 60 s; 596 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:50:53Z launcher: no commit for 60 s; 659 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:51:57Z launcher: no commit for 60 s; 723 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:52:59Z launcher: no commit for 60 s; 785 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:55:02Z launcher: no commit for 60 s; 908 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:56:03Z launcher: no commit for 60 s; 969 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T01:57:06Z launcher: no commit for 60 s; 1032 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md.
- 2026-12-28T02:00:50Z launcher: no commit for 60 s; 1256 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md, kotlin/README.md, kotlin/gate.sh, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt, tools/gen_kotlin.py.
- 2026-12-28T02:01:51Z launcher: no commit for 60 s; 1317 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md, kotlin/README.md, kotlin/gate.sh, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt, tools/gen_kotlin.py.
- Cleared the remaining ruff findings in tools/gen_kotlin.py (return count, line length, boolean keywords). Next: ruff check, then python3 -I tools/gen_kotlin.py.
- Generator writes the wrappers. Replay now keeps each Java block in its own Kotlin block so names can repeat. Measured stores the Java value so a negative standard deviation fails. Next: compile and run the four tests.
- Coverage, replay (107 rows, bit match), errors and page passed. check_pages and ruff are clean. Example output is on the page. Next: bash kotlin/gate.sh and the no-kotlinc skip.
- bash kotlin/gate.sh exited 0 with no SKIPPED line (coverage, 107 replay rows, errors, page, example diff). PATH without kotlinc printed SKIPPED and exited 0. check_pages and check_lints were already green. Headers have no bulk or batch name left uncovered. Done.
- 2026-12-28T02:04:57Z launcher: no commit for 61 s; 1503 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md, kotlin/README.md, kotlin/gate.sh, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Frame.kt, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Types.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/Replay.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt, tools/gen_kotlin.py.
- 2026-12-28T02:08:40Z launcher: no commit for 61 s; 1726 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md, kotlin/README.md, kotlin/gate.sh, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Frame.kt, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Types.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/Replay.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt, tools/gen_kotlin.py.
