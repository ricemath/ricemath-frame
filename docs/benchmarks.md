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
| `fef_uniform_batch` | f32 | 64 | 13.075 | 10.601 | 11.488 |
| `fef_point_batch` | f32 | 64 | 13.443 | 16.385 | 24.452 |
| `fef_couple_batch` | f32 | 64 | 19.224 | 19.309 | 15.252 |
| `fef_uniform_batch` | f64 | 64 | 11.174 | 4.083 | 4.306 |
| `fef_point_batch` | f64 | 64 | 12.559 | 12.392 | 12.833 |
| `fef_couple_batch` | f64 | 64 | 14.291 | 12.827 | 13.370 |
| `fef_uniform_batch` | f32 | 1000 | 12.692 | 10.455 | 9.830 |
| `fef_point_batch` | f32 | 1000 | 13.557 | 13.105 | 14.867 |
| `fef_couple_batch` | f32 | 1000 | 23.244 | 20.388 | 14.388 |
| `fef_uniform_batch` | f64 | 1000 | 11.078 | 4.599 | 9.093 |
| `fef_point_batch` | f64 | 1000 | 20.554 | 12.357 | 17.685 |
| `fef_couple_batch` | f64 | 1000 | 13.817 | 14.490 | 17.897 |
| `fef_uniform_batch` | f32 | 100000 | 13.482 | 12.653 | 15.383 |
| `fef_point_batch` | f32 | 100000 | 17.340 | 13.990 | 20.299 |
| `fef_couple_batch` | f32 | 100000 | 20.820 | 44.167 | 15.927 |
| `fef_uniform_batch` | f64 | 100000 | 19.258 | 9.894 | 5.188 |
| `fef_point_batch` | f64 | 100000 | 28.801 | 20.061 | 13.601 |
| `fef_couple_batch` | f64 | 100000 | 28.931 | 22.795 | 13.592 |

Measured on 2026-12-27 on a shared host (Intel Xeon, 2.80 GHz, AVX2, rustc 1.100.0). Values
vary by 20 to 100 percent between runs on this host, so read the table as a rough size only.
The f64 and f32 point-load rows of the SIMD column run the scalar kernel (see below), so they equal
the scalar batch within noise. Only f32 `fef_uniform_batch` and `fef_couple_batch` use AVX2.
The feature stays off by default. Do not assume it makes an application faster.
The scalar loop times above come from the scalar build.
The SIMD build also prints its scalar loop times for comparison.

## What made it slow

Before the repair the AVX2 batch took 3 to 7 times the scalar loop time. Measured on 2026-12-27
at 1000 elements, before: f32 uniform 96.7, point 141.2, couple 123.1; f64 uniform 55.2,
point 144.2, couple 166.3 ns per element.

Cause. The disassembly of the kernel showed `call *reg` and `vzeroupper` around each vector
operation. The wrapper type `V` implemented `Add`, `Mul` and the other operators as ordinary trait
methods. A trait method cannot carry `#[target_feature(enable = "avx2")]`, so the AVX intrinsics
inside it were compiled without AVX, were not inlined, and each one became a call that passes the
vector through memory. Adding `#[inline(always)]` does not change this, as the first attempt
showed. The array packing, the per-lane check and the per-lane result construction were a smaller
cost: replacing them alone (direct loads, one vector compare and one mask test for the whole
group, direct lane writes, scalar function only for a group with an invalid lane or an overflow)
made f64 slower, not faster (134 to 242 ns per element).

Change. `V` has inherent methods `add`, `sub`, `mul`, `div` and `neg`, each with
`#[target_feature(enable = "avx2")]`, so they inline into the kernel. The checks use one vector
compare and a mask; the lanes are loaded from the slices directly. The bits are the same as the
scalar function for every lane, with no fused multiply-add and the same operation order.

After. f32 at 1000 elements: uniform about 9 to 17, couple about 14 to 27 ns per element, against
12 to 13 and 21 to 41 for the scalar loop in the same runs. f64 stayed 1.5 to 2 times slower than
the loop (30 to 57 ns against 19 to 27), and f32 `fef_point_batch` was equal to the loop within
noise (14 to 27 against 15 to 30). By the rule of this repository, a kernel that is not faster
than the loop at 1000 elements loses its AVX2 path: `src/simd/x86_64.rs` now runs AVX2 only for
f32 uniform and couple loads, and the batch functions use the scalar kernel for f64 and for the
f32 point load.

For other libraries with the same table: (1) look for `call` and `vzeroupper` in the disassembly of
the kernel; (2) never wrap intrinsics in trait operator impls, use inherent methods with
`#[target_feature]`; (3) measure each kernel again at 1000 elements and drop the ones that do not
win.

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
