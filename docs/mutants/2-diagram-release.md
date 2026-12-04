Previously uncaught: 30; killed by this row: 25; equivalent: 5.

The locations below use the original production line numbers, which are unchanged.
The unit test is appended to `src/diagram.rs`; integration tests are in
`tests/mutants_2_diagram_release.rs`.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `src/diagram.rs:278:17`, `section_forces_linear` | `<` to `<=` | At `x == b`, the two branches both subtract the same finite `a` from the same finite endpoint, so `t` has identical bits. |
| `src/diagram.rs:380:10`, `section_deflection_point` | `>` to `>=` | The additional evaluation occurs only at zero, where both the moment integral and the point-load contribution are zero, and adding them preserves the already computed endpoint displacement. |
| `src/diagram.rs:423:10`, `section_deflection_couple` | `>` to `>=` | The additional evaluation occurs only at zero, where both the moment integral and the couple contribution are zero, and adding them preserves the already computed endpoint displacement. |
| `src/frame.rs:293:30`, `solve` | `>` to `>=` | Equality only assigns `change` the same nonnegative absolute difference it already holds, including positive zero. |
| `src/frame.rs:296:23`, `solve` | `>` to `>=` | Equality only assigns `norm` the same nonnegative absolute displacement it already holds, including positive zero. |

Unlike the point and couple cases, the linear-load endpoint branch can compute an
infinite slope for a finite load over a subnormal interval; multiplying it by zero
then gives NaN. The start-endpoint test therefore distinguishes that mutant.
The private `past` comparison also differs at signed zero, which its unit test checks.

## Regression coverage

| Original locations | Mutations | Test |
|---|---|---|
| `diagram.rs:291:5` | Return `Ok(())` | `displacement_inputs_precede_invalid_loads` |
| `diagram.rs:303:10` | `>` to `>=` | `past_at_signed_zero_returns_positive_zero` |
| `diagram.rs:380:20,25`, `423:20,25` | `&&` to `||`; `<` to `<=` | `loaded_end_displacements_preserve_bits` |
| `diagram.rs:483:10` | `>` to `>=` | `start_displacement_skips_unneeded_overflowing_slope` |
| `diagram.rs:488:13,18,23,28,33,39,59,67,72` | Ten listed arithmetic mutations, including both changes at column 59 | `partial_linear_load_deflects_after_its_end` |
| `release.rs:225:10`, `226:10,15`, `227:10,15,20`, `228:10,27` | Eight deleted minus signs | `rotated_stiffness_is_symmetric_and_annihilates_translations` |

The post-load references follow exact rational integration of the boundary-value
problem stated in the test, without reproducing the implementation's truncated
power expression. Both floating-point types exercise these references and the
oblique-member invariants. All new tests finish in under 0.01 seconds in the
focused unmutated run.

## Verification scope

The initial unfiltered command finds 798 candidates. It was interrupted because
its measured build/test cost exceeds this session's budget. A filtered run with
cargo-mutants 27.1.0 selects exactly the 30 supplied mutations, using two workers
to obey the repository CPU limit: **25 caught, five missed, zero timeouts, zero
unviable**. A confirmation run on the retained implementation again reports
**25 caught and five missed**, in seven minutes. Its five survivors are exactly the table above.
An unfiltered post-change scan remains required
to establish whether there are additional survivors outside the supplied list.

The project gate exits zero and ends with `GATE GREEN` when run as
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh`; the cache override
avoids a read-only default staticcheck cache. Both standard and no_std Rust tests
pass, and production source outside the appended test module is unchanged.

## Retained review verification

The confirmation gate invocation above exits 0 and ends with `GATE GREEN`,
including all 46 Excel Node tests. The retained Node failure does not reproduce.
Without the cache override, staticcheck stops because its default cache is on a
read-only filesystem; the override changes only the command environment.
The five integration regressions and private signed-zero test pass in 0.00 seconds
in the focused run. No production change was needed for this verification.
