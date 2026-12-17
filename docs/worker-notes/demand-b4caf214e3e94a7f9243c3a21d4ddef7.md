Task: add the six built x44 functions (inclined + banded) to ada/ and perl/, with tests comparing to Rust bits.
Follow existing layout (Ada: new package + AUnit tests; Perl: FFI over capi, Test2). Then add a line to the x44 doc.
- 2026-12-17T05:21:22Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-b4caf214e3e94a7f9243c3a21d4ddef7.md.
- Wrote Ada Band/Inclined packages and a Rust vector generator. Next: Ada test, Perl binding.
- 2026-12-17T05:25:05Z launcher: no commit for 61 s; 313 s elapsed. Files changed so far: ada/src/ricemath_frame-band.adb, ada/src/ricemath_frame-band.ads, ada/src/ricemath_frame-inclined.adb, ada/src/ricemath_frame-inclined.ads, ada/tests/fixture_tests.adb, ada/tests/gen_inclined_band_vectors.rs, ada/tests/inclined_band_tests.adb, ada/tests/inclined_band_tests.ads, ada/tests/inclined_band_vectors.tsv, docs/worker-notes/demand-b4caf214e3e94a7f9243c3a21d4ddef7.md, perl/t/inclined_band.tsv.
