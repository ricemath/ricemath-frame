# Methods of src/batch/kernel.rs

## batch_kernel

Gives the name of the kernel that the batch functions use: `"scalar"`, `"avx2"` or `"neon"`.

Equation: none. The result is a text (no unit).

Steps: with the feature `simd` and when `crate::simd::available()` is true, the result is `"neon"` on `aarch64` and `"avx2"` otherwise; in every other case it is `"scalar"`. No input, no error, no iteration.

Definition: the name is a label of the code path that was selected; the function returns that label and calculates nothing.
