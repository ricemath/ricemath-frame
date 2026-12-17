Task: add the six built x44 functions (inclined + banded) to ada/ and perl/, with tests comparing to Rust bits.
Follow existing layout (Ada: new package + AUnit tests; Perl: FFI over capi, Test2). Then add a line to the x44 doc.
- 2026-12-17T05:21:22Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-b4caf214e3e94a7f9243c3a21d4ddef7.md.
- Wrote Ada Band/Inclined packages and a Rust vector generator. Next: Ada test, Perl binding.
