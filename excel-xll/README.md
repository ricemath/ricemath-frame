# Excel XLL

See the [XLL guide](../docs/excel-xll.md) for installation and model range layouts.
`FRAME.FRAME_CHECK(model_input)` and `FRAME.TRUSS_CHECK(model_input)` validate
count-led model ranges and return 1 on success or `#NUM!` for invalid input.
They do not solve the model or check stability.
`FRAME.VERSION()` returns the native library version as text.
The harness replays model records through the checks and compares the version
with the native C library.
