Read the repository plan and verification findings before changing implementation.
Check retained findings against existing repairs and add proof where it is missing.
Run focused Rust and verification checks; the factory owns the full gate run.
Record remaining limits honestly without assigning a verification grade.
The retained open items are fresh-point binding comparisons and mechanism errors; historical numerical findings already have passing repair tests. The follow-up status also repeats a Wine limitation superseded by the report.
Added the first regression for all 38 spec functions through Python. The old runner imports the retired package name and silently skips interpreter failures; the replacement will expose binding execution failures.
The new focused test fails as intended before its native prerequisite is built. mw-test selected no runnable cases with the supplied exact filter, so direct focused cargo tests are used for diagnostics while the required native artifacts build.
Python now evaluates all fresh functions successfully. Added a separate raw C-call surface and a Go transport; both share only input packaging with the test and compute no oracle values.
The C and Python fresh-point comparisons pass. Added persistent Go, Perl, Node and Office.js transports, including model-buffer conversion, and removed a potential pipe deadlock in the Rust test writer.
C, Python, Perl, Go, Node and Office.js now pass equal-bit comparisons for all 38 functions. Added NaN/zero and unsupported-frame mechanism comparisons; correcting Octave transport formatting before its full sweep.
Six bindings pass both the fresh bits and new error calls. Octave's interactive pipe still stalls; a 45-second hard bound now prevents a binding test from exceeding one minute. Running direct minimal transport probes and strict lint checks.
Octave now runs a complete EOF-terminated batch rather than interactive exchanges. Added a dedicated late gate step so the fresh comparisons are mandatory after native, wasm and MEX artifacts exist; ordinary early Rust runs explain missing prerequisites.
The complete SVERIF run passes 38 checks; the remaining transport error is Octave's required axial buffer for P-delta. Strict Python lint passes. Fixing that call and one Rust semicolon lint before final validation.
- 2027-01-01T06:42:14Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: CHANGELOG.d/sverif-open-findings.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-2fdccaf349294b11bfc6d0bd3a649eee.md, tests/sverif.rs, tests/sverif/bindings.rs, tools/gate.d/95-sverif-bindings.sh, tools/sverif/cross_go.go, tools/sverif/cross_node.mjs, tools/sverif/cross_octave.m, tools/sverif/cross_perl.pl, tools/sverif/cross_run.py.
