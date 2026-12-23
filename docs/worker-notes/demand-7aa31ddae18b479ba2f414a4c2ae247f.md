Plan: add Java uncertain layer (Measured, Uncertain result record, overloads, *Propagate) over the C _propagate functions.
Why: row FRAME-UNCERTAIN-09-JAVA; follows the Go port (go/uncertain*.go) and capi header ricemath_frame_uncertain.h.
Steps: read Native.java/Frame.java/FrameException; write Measured.java, UncertainFrame code, tests, README section, run java/run_tests.sh and tools/gate.sh.
- 2026-12-23T21:32:13Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-7aa31ddae18b479ba2f414a4c2ae247f.md.
