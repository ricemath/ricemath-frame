# Stack use of the uncertain stiffness forms

A Windows main thread and many WebAssembly modules have a stack of 1 MB. The `_u` and `_propagate`
forms of the functions with 36 or more outputs must run on it in a build without optimization.

## Method

`tests/stack_budget.rs` runs each `_u` form of `element` and `frame3d` with 36 or more outputs once,
in f64 and in f32, in a thread with a stack of `STACK_BUDGET_KB` kilobytes (default 512). A stack
overflow ends the process, so the least stack is found by running the test binary again with a
smaller `STACK_BUDGET_KB`. The run is in the dev profile (no optimization). The gate runs the test
at 512 KB.

## Change

`uncertain::propagate` ran the function once with numbers that carry `N` derivatives. For
`frame3d::global_stiffness_u` (N = 15, M = 144) each 12 by 12 matrix of such numbers has
144 * 128 bytes = 18 KB, and the plain function holds several. It now runs the function `N` times,
and each number carries 1 derivative (16 bytes). Each slope is the same sum as before, so the bits
do not change. The slopes go into one `[[f64; N]; M]` array, then into the gradient.

## Table (dev profile)

| Function | Inputs | Outputs | Stack at 512 KB |
| --- | --- | --- | --- |
| `frame3d::global_stiffness_u` | 15 | 144 | runs; the whole test needs more than 256 KB and less than 384 KB |
| `frame3d::local_stiffness_u` | 7 | 144 | runs |
| `element::frame_local_stiffness_u` | 4 | 36 | runs |
| `element::frame_local_geometric_stiffness_u` | 2 | 36 | runs |
| `element::frame_global_stiffness_u` | 7 | 36 | runs |
| `element::frame_global_geometric_stiffness_u` | 5 | 36 | runs |
| `element::truss_global_stiffness_u` | 6 | 16 | runs |

Before the change `global_stiffness_u` overflowed a stack of 512 KB in the dev profile.
The forms of `release` (36 outputs) and `inclined` (9 outputs) use the same `propagate` and have
fewer outputs and inputs than the rows above. The `_propagate` forms call the same code.
