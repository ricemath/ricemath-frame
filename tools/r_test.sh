#!/usr/bin/env bash
# Builds and tests the R package of r/ against the C library of capi/ (built by the gate before).
# Needs: R, Rscript, the R package testthat; target/release/libricemath_frame_capi.so;
# target/r/fixture_results.tsv (written here from the Rust example when it is missing).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
root=$PWD
work="$root/target/r"
mkdir -p "$work/lib"
rm -rf "$work/pkg"
cp -R r "$work/pkg"
cargo run --offline --locked -j 2 --quiet -p ricemath-frame-wasm --example fixture_results > "$work/fixture_results.tsv"
export RICEMATH_FRAME_INCLUDE="$root/capi/include"
export RICEMATH_FRAME_LIBDIR="$root/target/release"
export RICEMATH_FRAME_RESULTS="$work/fixture_results.tsv"
export R_LIBS="$work/lib"
R CMD INSTALL --no-docs -l "$work/lib" "$work/pkg"
cd "$work/pkg/tests"
Rscript testthat.R
