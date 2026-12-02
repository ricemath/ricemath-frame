I read PLAN.md and the current Timoshenko implementation, generator, tests, and spec.
The generator's reported syntax issue is no longer present; the current file compiles structurally.
The spec checker only counts functions in tests/fixtures, so I am tracing its fixture contract.
I will reuse existing oracle helpers to reduce the generator's function count, then run the focused test and gate.
