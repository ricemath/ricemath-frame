Plan: add Java uncertain layer (Measured, Uncertain result record, overloads, *Propagate) over the C _propagate functions.
Why: row FRAME-UNCERTAIN-09-JAVA; follows the Go port (go/uncertain*.go) and capi header ricemath_frame_uncertain.h.
Steps: read Native.java/Frame.java/FrameException; write Measured.java, UncertainFrame code, tests, README section, run java/run_tests.sh and tools/gate.sh.
