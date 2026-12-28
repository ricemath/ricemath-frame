# FRAME-PHP-1-PACKAGE-TESTS-AND-PAGE

Plan: read AGENTS.md, PLAN.md, Java/C# package shape, C headers, page checker, and Java replay tests. Then write tools/gen_php.py, php/ package (composer, FFI wrappers, tests, gate, README), and prove the named checks.

Why: the page still says the PHP package is in preparation. This task builds the package, its tests, and the page from the C API.

Next: open AGENTS.md, php/README.md, java package layout, and check_pages.py requirements.
FFI accepts the headers after preprocessor and extern C are removed. fef_uniform(-2, 3) is 0 3 1.5 0 3 -1.5. Truss solve works when pointer fields are casts of owned arrays.
Next: write gen_php.py, the PHP runtime, tests, gate and page.
Runtime and gen_php.py are on disk. Replay blocks must be collapsed before the brace split, and compare() must use the Java argument list. Next: write the page, generate, then the tests and php/gate.sh.
Ruff is clean. The replay translator dropped the call parenthesis; that is fixed and php -l passes. Next: bash php/gate.sh, check_pages, the skip path, and a coverage failure.
- 2026-12-28T02:29:32Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:30:38Z launcher: no commit for 60 s; 157 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:31:41Z launcher: no commit for 60 s; 219 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:32:44Z launcher: no commit for 61 s; 283 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:33:49Z launcher: no commit for 62 s; 348 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:35:00Z launcher: no commit for 60 s; 419 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:36:05Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:37:07Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:38:08Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:39:10Z launcher: no commit for 60 s; 669 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:40:47Z launcher: no commit for 60 s; 766 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:41:49Z launcher: no commit for 60 s; 827 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:42:57Z launcher: no commit for 60 s; 896 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md.
- 2026-12-28T02:45:10Z launcher: no commit for 60 s; 1029 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php.
- 2026-12-28T02:47:27Z launcher: no commit for 75 s; 1165 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T02:48:31Z launcher: no commit for 63 s; 1229 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T02:49:33Z launcher: no commit for 60 s; 1292 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T02:50:34Z launcher: no commit for 60 s; 1353 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T02:51:40Z launcher: no commit for 65 s; 1419 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php, tools/gen_php.py.
- 2026-12-28T02:52:42Z launcher: no commit for 60 s; 1481 s elapsed. Files changed so far: docs/worker-notes/demand-32b4c2ca4bb44d3faf2fac011670da30.md, php/composer.json, php/not-in-this-package.tsv, php/src/FrameException.php, php/src/Library.php, php/src/Models.php, php/src/bootstrap.php, tools/gen_php.py.
