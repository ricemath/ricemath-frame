Previously uncaught: 2; killed by this row: 2; equivalent: 0.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| capi/src/lib.rs `checked_slices` | body replaced with `Ok(0)` | `success_returns_n_not_a_constant` (n = 2 and 7 must write n) and `exact_error_details_match_core_and_success_clears_them`: the core rejects invalid lengths with a packed error code and leaves the output unchanged. |
| capi/src/lib.rs `checked_slices` | body replaced with `Ok(1)` | The same tests kill this replacement because successful calls must return n and failing calls must report the first core length error without writing the output. |

## Timeout

| Location | Mutation | Does a limit stop the loop? |
| --- | --- | --- |
| capi/src/lib.rs `copy_text` | `end -= 1` to `end /= 1` | No. The `while !text.is_char_boundary(end)` loop has no other limit; `end /= 1` never changes `end`, so text cut inside a multi-byte character loops for ever. |

The existing unit test `tests::detail_text_boundaries` exercises a cut inside a multi-byte character; the mutation runner detects the resulting hang by its timeout. The real code terminates: `end -= 1` reaches a character boundary, at the latest at 0. No production code change is needed or made. No code change in this row.

## C caller assertions

`capi/tests/mutants_1_checked_slices.rs` compares both precision exports with
`ricemath_frame::model::check_slices`, including zero lengths, the exact work bound,
extra work capacity, and short and long displacement and reaction lengths.
`exact_error_details_match_core_and_success_clears_them` checks codes 513, 769 and
1025, kind 1 and its exported name, unchanged output, core field and reason text
with all trailing nul bytes, and zeroed unused numeric fields and set bits.
`null_output_precedes_length_errors_with_exact_detail` checks code 1284 and
pointer-error precedence, and `every_kind_has_exact_mask_and_exported_name`
checks each kind with plain, packed, negative and high-bit codes.

The unit test `tests::copied_text_reserves_nul_at_each_utf8_boundary` checks
zero-byte and one-byte buffers, all cuts through two-, three- and four-byte
characters, exact capacity, extra capacity, empty input, and cleared trailing
bytes. `tests::reason_buffer_exact_capacity_keeps_final_nul` checks 127-byte
and 128-byte ASCII inputs in the 128-byte reason buffer, including its final nul.

`maximum_slice_counts_match_core_without_allocating_buffers` checks
`usize::MAX` work, displacement, and reaction counts against zero-sized core
slices with bounded n, including successful extra work capacity, exact error
precedence, unchanged output on failure, and cleared detail on success.

## Verification

With cargo-mutants 27.1.0, both full `capi/src/lib.rs` runs report 60 mutants:
45 caught, 14 unviable, no missed mutants, and the one `copy_text` timeout
listed above. Both `checked_slices` constant-return replacements are caught.
The mutation command exits 3 because of the documented timeout; it does not
indicate a failing test on the unmodified code.

All seven tests in `capi/tests/mutants_1_checked_slices.rs` pass; the focused
suite finishes in 0.08 seconds. `cargo test --offline --locked -j 2 --workspace`
also passes. Production source is unchanged.
