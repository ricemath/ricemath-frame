# ricemathframe: R package

This folder is an R package for plane trusses and frames. It calls the C library of `capi/`
(header `capi/include/ricemath_frame.h`). It has no other source of numbers: every result comes
from the C library.

## Build and test

You need R, `Rscript` and the R package `testthat` (the gate looks in `$HOME/.local/rlang/bin`
and on `PATH`). From the repository root, after the C library is built
(`cargo build --release --manifest-path capi/Cargo.toml`):

    bash tools/r_test.sh

The script copies `r/` to `target/r/pkg`, installs it, and runs the tests. The folders of the
header and of the library are given to `src/Makevars` through the variables
`RICEMATH_FRAME_INCLUDE` and `RICEMATH_FRAME_LIBDIR`.

## Use

Every function of the header has an R function with the same name, without the `rm_frame_` prefix.
Add `_f32` for the single-precision form. Arguments follow the header; arrays are plain numeric
vectors. A matrix result (6 by 6, 4 by 4, 3 by 3 or 12 by 12) is returned as an R matrix.

    library(ricemathframe)
    frame_local_stiffness(e = 200e9, a = 1e-2, i = 1e-4, l = 4)

A model for the solve functions is a list of numeric matrices, one row per item, indices from
zero: `nodes` (x, y); `bars` (start, end, e, area) for a truss, or `members` (start, end, e,
area, inertia, release) for a frame; `supports` (node, fix1 to fix3, spring1 to spring3);
`loads` (node, f1 to f3); `member_loads` (member, fef1 to fef6). The solve functions return a
list with `disp` and `react`.

## Errors

When the C library rejects the input, the function stops with an R error of class
`ricemath_frame_error`. The condition has `status`, `kind`, `field` and `reason`. The R session
goes on; catch the error with `tryCatch`. `rmf_call_raw()` gives the status without an error.

## Tests

`tests/testthat/test-replay.R` replays every record of the fixture results of the Rust crate
(from the example `fixture_results`) in both precisions and compares the status, the field and the
bits of the result. `tests/testthat/test-api.R` checks the errors and the functions that have no
fixture record.

No code of another package was read or copied. Do not publish this package.
