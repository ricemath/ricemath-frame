# FRAME-KOTLIN-1-PACKAGE-TESTS-AND-PAGE

Fix author post-check: pyright optional-access errors, refurb bloat hints, and function-count over the budget of 50 (measured 73) in tools/gen_kotlin.py.

Plan: read the failing lines, narrow types so None is handled before use, apply the refurb rewrites, and fold small helpers so the counted function total is at most 50. Reuse existing tools helpers where they fit. Then regenerate Kotlin sources with --check and run ruff plus the page and gate checks that this file owns.

Next: open gen_kotlin.py around the reported lines and the bloat counter.
- 2026-12-28T02:12:42Z launcher: no commit for 61 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md, kotlin/README.md, kotlin/gate.sh, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Frame.kt, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Types.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/Replay.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt, tools/gen_kotlin.py.
- 2026-12-28T02:13:43Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: docs/worker-notes/demand-51672bcaf44842bdb1d393ae94f3bae8.md, kotlin/README.md, kotlin/gate.sh, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Frame.kt, kotlin/src/main/kotlin/com/ricemath/frame/kotlin/Types.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/Replay.kt, kotlin/src/test/kotlin/com/ricemath/frame/kotlin/TestMain.kt, tools/gen_kotlin.py.
