#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/ (the npm package).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm" wasm/js/ricemath_frame_wasm.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wasm/js/ holds ricemath_frame_wasm.wasm, LICENSE-MIT, LICENSE-APACHE and NOTICE"
