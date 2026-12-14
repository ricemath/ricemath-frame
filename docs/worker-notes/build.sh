#!/bin/sh
# Build the wasm module and the C library for the page examples.
set -e
cd "$(dirname "$0")/../.."
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-frame-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm target/wasm/
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-frame-capi
echo BUILD-DONE
