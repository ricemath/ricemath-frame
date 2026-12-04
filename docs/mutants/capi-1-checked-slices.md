Previously uncaught: 2; killed by this row: 2; equivalent: 0.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| capi/src/lib.rs `checked_slices` | body replaced with `Ok(0)` | `success_returns_n_not_a_constant` (n = 2 and 7 must write n) and `every_length_combination_matches_the_core` (bad lengths must fail) |
| capi/src/lib.rs `checked_slices` | body replaced with `Ok(1)` | same tests; also every failing length combination must return a non-zero status and write nothing |

## Timeout

| Location | Mutation | Does a limit stop the loop? |
| --- | --- | --- |
| capi/src/lib.rs `copy_text` | `end -= 1` to `end /= 1` | No. The `while !text.is_char_boundary(end)` loop has no other limit; `end /= 1` never changes `end`, so text cut inside a multi-byte character loops for ever. |

The timeout cannot be killed by a test, because a test cannot fail on a hang. The real code is correct: `end -= 1` reaches a boundary, at the latest at 0. The mutant loops only for text longer than the buffer with a multi-byte character across the cut. No code change in this row.
