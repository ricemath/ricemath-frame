Plan: read uncertain scope, C _u ABI, add Measured/overloads in csharp, tests, README, guide.
wrote Uncertain.cs core; next generator tools/gen_csharp_uncertain.py -> FrameUncertain.cs, then tests+README+guide
generator+tests written; building capi, then run csharp tests, write README/guide/CHANGELOG, gate hook for gen --check
- 2026-12-25T02:58:53Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: CHANGELOG.md, csharp/README.md, csharp/src/FrameApi.cs, csharp/src/FrameException.cs, csharp/src/FrameUncertain.cs, csharp/src/RiceMath.Frame.csproj, csharp/src/Uncertain.cs, csharp/tests/Program.cs, docs/guide/numbers-with-an-uncertainty.md, docs/worker-notes/demand-780925dbc5aa45ca8ff792e0dee7afd6.md, tools/gate.sh, tools/gen_csharp_uncertain.py.
csharp tests pass; running full gate, then commit
