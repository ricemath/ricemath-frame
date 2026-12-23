# Batch benchmarks

These measurements compare a scalar loop, a scalar batch and an AVX2 batch.
They cover every batch function, both float types and three element counts.
Values are nanoseconds per element. Lower values are better.

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Measured on 2026-12-15 with the default Cargo bench profile.
The scalar build reported `scalar`. The SIMD build reported `avx2`.
These results do not measure NEON.

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |
|---|---|---:|---:|---:|---:|
| `fef_uniform_batch` | f32 | 64 | 24.516 | 22.531 | 140.906 |
| `fef_point_batch` | f32 | 64 | 25.282 | 30.379 | 175.591 |
| `fef_couple_batch` | f32 | 64 | 37.119 | 34.115 | 155.353 |
| `fef_uniform_batch` | f64 | 64 | 14.755 | 6.516 | 67.656 |
| `fef_point_batch` | f64 | 64 | 19.699 | 17.377 | 146.362 |
| `fef_couple_batch` | f64 | 64 | 24.969 | 29.525 | 172.382 |
| `fef_uniform_batch` | f32 | 1000 | 24.522 | 16.914 | 100.573 |
| `fef_point_batch` | f32 | 1000 | 32.685 | 24.957 | 138.520 |
| `fef_couple_batch` | f32 | 1000 | 31.422 | 47.253 | 174.468 |
| `fef_uniform_batch` | f64 | 1000 | 15.424 | 9.472 | 67.364 |
| `fef_point_batch` | f64 | 1000 | 23.283 | 23.788 | 149.871 |
| `fef_couple_batch` | f64 | 1000 | 20.420 | 19.261 | 169.556 |
| `fef_uniform_batch` | f32 | 100000 | 22.102 | 19.300 | 113.992 |
| `fef_point_batch` | f32 | 100000 | 27.835 | 28.687 | 156.186 |
| `fef_couple_batch` | f32 | 100000 | 47.417 | 38.146 | 182.061 |
| `fef_uniform_batch` | f64 | 100000 | 16.627 | 7.318 | 72.263 |
| `fef_point_batch` | f64 | 100000 | 24.273 | 19.582 | 175.800 |
| `fef_couple_batch` | f64 | 100000 | 26.207 | 21.287 | 181.978 |

AVX2 was slower in every row. At 100,000 elements it took about 5.4 to
10.1 times the scalar batch time. This run showed no speed gain from SIMD.
The feature stays off by default. Do not assume it makes an application faster.
Times can vary with compiler output, processor load and memory traffic.
The scalar loop times above come from the scalar build.
The SIMD build also prints its scalar loop times for comparison.

To repeat the measurements from the repository root, run these commands in order.
Unset `RICEMATH_FORCE_SCALAR` and `RUSTFLAGS` first.

```sh
unset RICEMATH_FORCE_SCALAR RUSTFLAGS
nice -n 10 cargo bench --offline --locked -j 2 --bench batch -- --test --ignored --nocapture
nice -n 10 cargo bench --offline --locked -j 2 --features simd --bench batch -- --test --ignored --nocapture
```

Each command prints the selected kernel and rows with the scalar loop time
and the batch time. Use the first run for the first two timing columns.
Use the second run for the SIMD column. The SIMD run requires AVX2 or NEON.
It fails if the selected kernel is scalar, so fallback cannot look like a SIMD result.

The program uses the standard Rust test harness. The timing test is ignored
unless you request it. No dependency is added.
Each value is the median of five samples after one warm-up call.
A sample processes at least 1,000,000 elements through repeated calls.
Input and output allocation happen before timing. All three methods write
one result per element. The input loads and lengths vary. Loads are finite,
lengths are positive and load positions are inside each member.
`black_box` keeps the inputs and outputs visible to the timed work.
These timings cover valid lanes. They do not measure error handling.

The kernels keep the scalar operation order. They do not use fused multiply-add.
Each result has the same bits as the scalar function for that element.
The batch tests check this rule. The document checks in `benches/batch.rs`
keep one table row per function, float type and size, with three finite,
positive timings. The gate runs those checks without the timing test.

## Plain scalar calls

These measurements give the time per call of the three most used plain scalar functions at the head
before uncertain numbers are added. They are the base to compare against. A caller who does not use
uncertainty must see no slower call.

Method: `benches/plain_calls.rs`, run with
`cargo test --offline --release --bench plain_calls -- --nocapture --test-threads=1`.
Each function is called 200000 times in a round, with `black_box` on the inputs and the result. The
value is the median of 7 rounds, in nanoseconds per call. Lower values are better.
Processor family: Intel Xeon E5 v4 (Broadwell), x86-64. Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Measured on 2026-12-23. No SIMD feature.

| Function | Type | ns per call |
|---|---|---:|
| `fef_uniform` | f64 | 9.893 |
| `fef_uniform` | f32 | 19.398 |
| `fef_point` | f64 | 22.867 |
| `fef_point` | f32 | 38.620 |
| `frame_local_stiffness` | f64 | 53.561 |
| `frame_local_stiffness` | f32 | 60.824 |
