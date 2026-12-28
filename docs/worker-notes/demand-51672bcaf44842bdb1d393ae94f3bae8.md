# FRAME-KOTLIN-1-PACKAGE-TESTS-AND-PAGE

Fix author post-check: pyright optional-access errors, refurb bloat hints, and function-count over the budget of 50 (measured 73) in tools/gen_kotlin.py.

Plan: read the failing lines, narrow types so None is handled before use, apply the refurb rewrites, and fold small helpers so the counted function total is at most 50. Reuse existing tools helpers where they fit. Then regenerate Kotlin sources with --check and run ruff plus the page and gate checks that this file owns.

Next: open gen_kotlin.py around the reported lines and the bloat counter.
